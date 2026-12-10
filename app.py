"""AI Studio desktop window and local workspace bridge."""
import json
import os
import platform
import sqlite3
import subprocess
import sys
import threading
from contextlib import closing, contextmanager
from dataclasses import asdict
from datetime import datetime
from pathlib import Path
from uuid import uuid4

# Force software RHI and disable Chromium GPU swapchains on Windows so GPU game
# overlays (e.g. NVIDIA Share / ShadowPlay) never hook the frameless window and
# DXGI multi-buffer compositing never flickers or turns transparent.
os.environ.setdefault("QSG_RHI_BACKEND", "software")
os.environ.setdefault("QT_QUICK_BACKEND", "software")
os.environ.setdefault(
    "QTWEBENGINE_CHROMIUM_FLAGS",
    "--disable-gpu --disable-gpu-compositing --disable-software-rasterizer --disable-features=CalculateNativeWinOcclusion --log-level=3",
)

from PySide6.QtCore import QObject, Signal, Slot, Qt, QUrl
from PySide6.QtGui import QColor
from PySide6.QtQuick import QQuickWindow, QSGRendererInterface
from PySide6.QtWidgets import QApplication, QFileDialog, QVBoxLayout, QWidget
from PySide6.QtWebChannel import QWebChannel
from PySide6.QtWebEngineWidgets import QWebEngineView
from PySide6.QtWebEngineCore import QWebEnginePage, QWebEngineSettings
from account_status import cli_version, status_text
from engine import Agent, HIDE_WINDOW, PROVIDERS, arguments, executable, orchestrate, provider_env
from model_catalog import list_models, CLAUDE_ALIASES
from settings import load_agents, save_agents

ROOT = Path(__file__).resolve().parent
PAGE = QUrl.fromLocalFile(str(ROOT / "workspace.html"))


class LocalPage(QWebEnginePage):
    def acceptNavigationRequest(self, url, kind, main):
        return url == PAGE


class WorkspaceWindow(QWidget):
    def __init__(self):
        super().__init__()
        self.setAttribute(Qt.WidgetAttribute.WA_OpaquePaintEvent, True)
        self.setStyleSheet("background-color: #0c0c0f;")
        layout = QVBoxLayout(self)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.setSpacing(0)
        self.view = QWebEngineView(self)
        self.view.setStyleSheet("background-color: #0c0c0f;")
        layout.addWidget(self.view)
        self.bridge = None

    def page(self):
        return self.view.page()

    def closeEvent(self, event):
        if self.bridge and self.bridge.busy:
            event.ignore()
            self.hide()
            self.bridge.changed.connect(self.finish_after_run)
            return
        super().closeEvent(event)

    @Slot(str)
    def finish_after_run(self, _message):
        if not self.bridge.busy:
            self.bridge.changed.disconnect(self.finish_after_run)
            self.close()
            QApplication.instance().quit()


class Bridge(QObject):
    changed = Signal(str)
    _relay = Signal(str)

    def __init__(self, window, directory):
        super().__init__(window)
        self.window = window
        self._relay.connect(self._emit_on_main, Qt.ConnectionType.QueuedConnection)
        directory.mkdir(parents=True, exist_ok=True)
        self.database = directory / "workspace.sqlite3"
        self.busy = None
        self.agents = load_agents()
        self.attachments = []
        with self.db() as db:
            db.executescript("""
            CREATE TABLE IF NOT EXISTS project(path TEXT PRIMARY KEY);
            CREATE TABLE IF NOT EXISTS chat(id TEXT PRIMARY KEY, title TEXT, project TEXT, created TEXT);
            CREATE TABLE IF NOT EXISTS event(id INTEGER PRIMARY KEY, chat TEXT, kind TEXT, body TEXT, stamp TEXT);
            """)
            row = db.execute("SELECT id FROM chat ORDER BY rowid DESC LIMIT 1").fetchone()
        self.chat = row[0] if row else self.new_chat("")

    @Slot(str)
    def _emit_on_main(self, message):
        self.changed.emit(message)

    def notify(self, message):
        self._relay.emit(message)

    @contextmanager
    def db(self):
        with closing(sqlite3.connect(self.database, timeout=15)) as connection, connection:
            yield connection

    def new_chat(self, project):
        key = uuid4().hex
        with self.db() as db:
            db.execute("INSERT INTO chat VALUES(?,?,?,?)", (key, "Yeni sohbet", project, datetime.now().isoformat()))
        self.attachments = []
        return key

    def record(self, chat, kind, value):
        with self.db() as db:
            db.execute(
                "INSERT INTO event(chat,kind,body,stamp) VALUES(?,?,?,?)",
                (chat, kind, json.dumps(value, ensure_ascii=False), datetime.now().isoformat(timespec="seconds")),
            )
        self.notify("state")

    def snapshot(self):
        with self.db() as db:
            chats = db.execute("SELECT id,title,project FROM chat ORDER BY rowid DESC").fetchall()
            events = db.execute("SELECT kind,body,stamp FROM event WHERE chat=? ORDER BY id", (self.chat,)).fetchall()
            projects = [row[0] for row in db.execute("SELECT path FROM project ORDER BY path")]
        return dict(
            chat=self.chat,
            chats=chats,
            events=[[k, json.loads(b), t] for k, b, t in events],
            projects=projects,
            agents={k: asdict(v) for k, v in self.agents.items()},
            providers=list(PROVIDERS),
            busy=self.busy,
            files=[x[0] for x in self.attachments],
            system=platform.system() + " " + platform.machine(),
        )

    def send(self, text):
        if self.busy or not text.strip():
            raise ValueError("Mesaj boş veya bir görev çalışıyor.")
        state = self.snapshot()
        chat = self.chat
        project = next(p for i, _, p in state["chats"] if i == chat)
        question = text
        if project:
            question += "\nSeçili proje klasörü: " + project
        for name, content in self.attachments:
            question += f"\nEklenmiş metin dosyası {name}:\n{content}\n"
        agents = self.agents.copy()
        executable(agents["main"].provider)
        history = [
            {"role": k, "content": v.get("context", v["text"])}
            for k, v, _ in state["events"]
            if k in ("user", "assistant")
        ]
        if not history:
            with self.db() as db:
                db.execute("UPDATE chat SET title=? WHERE id=?", (text.strip()[:60], chat))
        self.busy = chat
        self.attachments = []
        self.record(chat, "user", {"text": text, "context": question, "files": state["files"]})

        def run():
            try:
                answer = orchestrate(
                    question,
                    agents,
                    history,
                    lambda msg: self.record(chat, "log", msg),
                    on_task=lambda e: self.record(chat, "task", {**asdict(e), "role": agents[e.agent_id].role}),
                )
                self.record(chat, "assistant", {"text": answer, "model": agents["main"].model or agents["main"].provider})
            except Exception as exc:
                self.record(chat, "error", str(exc))
            finally:
                self.busy = None
                self.notify("state")

        threading.Thread(target=run, daemon=True).start()

    @Slot(str, str, result=str)
    def request(self, action, payload):
        try:
            arg = json.loads(payload)
            result = self.handle(action, arg)
            return json.dumps({"value": result}, ensure_ascii=False)
        except Exception as exc:
            return json.dumps({"error": str(exc)}, ensure_ascii=False)

    def handle(self, action, a):
        if action == "state":
            return self.snapshot()
        if action == "send":
            self.send(a)
            return
        if action == "chat":
            if self.attachments:
                raise ValueError("Önce ekleri gönder veya kaldır.")
            if a in [row[0] for row in self.snapshot()["chats"]]:
                self.chat = a
            self.notify("state")
            return
        if action in ("new", "project", "folder"):
            if self.attachments:
                raise ValueError("Önce ekleri gönder veya kaldır.")
            if action == "folder":
                a = QFileDialog.getExistingDirectory(self.window, "Proje klasörünü seç")
                if not a:
                    return
                with self.db() as db:
                    db.execute("INSERT OR IGNORE INTO project VALUES(?)", (a,))
            with self.db() as db:
                recent = db.execute("SELECT id FROM chat WHERE project=? ORDER BY rowid DESC LIMIT 1", (a,)).fetchone()
            self.chat = recent[0] if recent and action != "new" else self.new_chat(a)
            self.notify("state")
            return
        if action == "unlist":
            with self.db() as db:
                db.execute("DELETE FROM project WHERE path=?", (a,))
                db.execute("UPDATE chat SET project='' WHERE project=?", (a,))
            self.notify("state")
            return
        if action == "attach":
            paths, _ = QFileDialog.getOpenFileNames(
                self.window, "Metin dosyası ekle", a or "", "Metin ve kaynak dosyaları (*.*)"
            )
            if not paths:
                return
            additions = []
            for path in paths:
                file = Path(path)
                if file.stat().st_size > 64000:
                    raise ValueError("Dosya başına sınır 64 KB.")
                content = file.read_text(encoding="utf-8-sig")
                if "\x00" in content:
                    raise ValueError("UTF-8 metin dosyası seç.")
                additions.append((file.name, content))
            if sum(len(c) for _, c in self.attachments + additions) > 100000:
                raise ValueError("Eklerin toplam sınırı 100.000 karakter.")
            self.attachments.extend(additions)
            self.notify("state")
            return
        if action == "detach":
            self.attachments.pop(a)
            self.notify("state")
            return
        if action in ("save", "delete"):
            updated = self.agents.copy()
            if action == "delete":
                if a == "main":
                    raise ValueError("Ana yönetici gerekli.")
                del updated[a]
            else:
                key = a["id"] or uuid4().hex
                agent = Agent(a["provider"], a["model"].strip(), a["role"].strip(), key == "main" or a["enabled"])
                if not agent.role:
                    raise ValueError("Rol adı gir.")
                arguments(agent)
                updated[key] = agent
            save_agents(updated)
            self.agents = updated
            self.notify("state")
            return
        if action in ("models", "quota", "diff"):
            token, provider = a
            known_projects = set(self.snapshot()["projects"]) if action == "diff" else set()

            def fetch():
                try:
                    if action == "models":
                        value = CLAUDE_ALIASES if provider == "Claude Code" else list_models(provider)
                    elif action == "quota":
                        value = cli_version(provider) + "\n" + status_text(provider)
                    else:
                        if not provider or provider not in known_projects:
                            raise ValueError("Önce bir proje klasörü seç.")
                        git_env = {**os.environ, "GIT_TERMINAL_PROMPT": "0"}
                        try:
                            out = subprocess.run(
                                ["git", "-C", provider, "status", "--short"],
                                stdin=subprocess.DEVNULL,
                                capture_output=True,
                                encoding="utf-8",
                                errors="replace",
                                timeout=15,
                                creationflags=HIDE_WINDOW,
                                env=git_env,
                            )
                        except FileNotFoundError as exc:
                            raise RuntimeError("Git aracı PATH üzerinde bulunamadı.") from exc
                        if out.returncode:
                            raise ValueError(out.stderr.strip() or "Seçili klasör bir Git deposu değil.")
                        diff = subprocess.run(
                            ["git", "-C", provider, "diff", "--no-ext-diff", "HEAD"],
                            stdin=subprocess.DEVNULL,
                            capture_output=True,
                            encoding="utf-8",
                            errors="replace",
                            timeout=20,
                            creationflags=HIDE_WINDOW,
                            env=git_env,
                        )
                        value = (out.stdout + diff.stdout + diff.stderr)[:100000] or "Çalışma ağacı temiz."
                    message = {"token": token, "value": value}
                except Exception as exc:
                    message = {"token": token, "error": str(exc)}
                self.notify(json.dumps(message, ensure_ascii=False))

            threading.Thread(target=fetch, daemon=True).start()
            return
        if action == "login":
            if a not in PROVIDERS:
                raise ValueError("Geçersiz sağlayıcı.")
            subprocess.Popen(
                [executable(a), *{"Claude Code": ["auth", "login"], "Codex": ["login"], "Antigravity": []}[a]],
                env=provider_env(a),
                creationflags=subprocess.CREATE_NEW_CONSOLE,
            )
            return
        if action == "copy":
            QApplication.clipboard().setText(a)
            return
        if action == "window":
            handle = self.window.windowHandle()
            if a == "min":
                self.window.showMinimized()
            elif a == "max":
                if self.window.isMaximized():
                    self.window.showNormal()
                else:
                    self.window.showMaximized()
            elif a == "close":
                self.window.close()
            elif a == "move" and handle:
                handle.startSystemMove()
            elif a == "resize" and handle:
                handle.startSystemResize(Qt.Edge.RightEdge | Qt.Edge.BottomEdge)
            return


def create_window(directory=None):
    QQuickWindow.setGraphicsApi(QSGRendererInterface.GraphicsApi.Software)
    window = WorkspaceWindow()
    page = LocalPage(window.view)
    page.setBackgroundColor(QColor("#0c0c0f"))
    window.view.setPage(page)
    window.setWindowFlags(Qt.WindowType.Window | Qt.WindowType.FramelessWindowHint)
    window.setWindowTitle("AI Studio")
    window.resize(1380, 860)
    window.setMinimumSize(600, 440)
    window.view.settings().setAttribute(QWebEngineSettings.WebAttribute.LocalContentCanAccessRemoteUrls, False)
    channel = QWebChannel(page)
    bridge = Bridge(window, directory or Path(os.environ.get("LOCALAPPDATA", Path.home())) / "AI Studio")
    channel.registerObject("studio", bridge)
    page.setWebChannel(channel)
    window.bridge = bridge
    window.view.load(PAGE)
    return window


if __name__ == "__main__":
    QQuickWindow.setGraphicsApi(QSGRendererInterface.GraphicsApi.Software)
    app = QApplication(sys.argv)
    view = create_window()
    view.show()
    sys.exit(app.exec())
