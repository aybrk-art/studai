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

from PySide6.QtCore import QObject, Signal, Slot, Qt, QUrl
from PySide6.QtWidgets import QApplication, QFileDialog
from PySide6.QtWebChannel import QWebChannel
from PySide6.QtWebEngineWidgets import QWebEngineView
from PySide6.QtWebEngineCore import QWebEnginePage, QWebEngineSettings
from account_status import cli_version, status_text
from engine import Agent, PROVIDERS, arguments, executable, orchestrate, provider_env
from model_catalog import list_models, CLAUDE_ALIASES
from settings import load_agents, save_agents

ROOT = Path(__file__).resolve().parent
PAGE = QUrl.fromLocalFile(str(ROOT / "workspace.html"))


class LocalPage(QWebEnginePage):
    def acceptNavigationRequest(self, url, kind, main):
        return url == PAGE


class WorkspaceWindow(QWebEngineView):
    def closeEvent(self, event):
        if self.bridge.busy:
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

    def __init__(self, window, directory):
        super().__init__(window)
        self.window = window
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
            db.execute("INSERT INTO event(chat,kind,body,stamp) VALUES(?,?,?,?)",
                       (chat, kind, json.dumps(value, ensure_ascii=False), datetime.now().isoformat(timespec="seconds")))
        self.changed.emit("state")

    def snapshot(self):
        with self.db() as db:
            chats = db.execute("SELECT id,title,project FROM chat ORDER BY rowid DESC").fetchall()
            events = db.execute("SELECT kind,body,stamp FROM event WHERE chat=? ORDER BY id", (self.chat,)).fetchall()
            projects = [row[0] for row in db.execute("SELECT path FROM project ORDER BY path")]
        return dict(chat=self.chat, chats=chats, events=[[k,json.loads(b),t] for k,b,t in events],
                    projects=projects, agents={k:asdict(v) for k,v in self.agents.items()}, providers=list(PROVIDERS),
                    busy=self.busy, files=[x[0] for x in self.attachments], system=platform.system()+" "+platform.machine())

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
        history = [{"role":k,"content":v.get("context",v["text"])} for k,v,_ in state["events"] if k in ("user","assistant")]
        if not history:
            with self.db() as db:
                db.execute("UPDATE chat SET title=? WHERE id=?", (text.strip()[:60], chat))
        self.busy = chat
        self.record(chat, "user", {"text":text,"context":question,"files":state["files"]})
        self.attachments = []

        def run():
            try:
                answer = orchestrate(question, agents, history, lambda msg:self.record(chat,"log",msg),
                                     on_task=lambda e:self.record(chat,"task",{**asdict(e),"role":agents[e.agent_id].role}))
                self.record(chat,"assistant",{"text":answer,"model":agents["main"].model or agents["main"].provider})
            except Exception as exc:
                self.record(chat,"error",str(exc))
            finally:
                self.busy = None
                self.changed.emit("state")
        threading.Thread(target=run).start()

    @Slot(str, str, result=str)
    def request(self, action, payload):
        try:
            arg = json.loads(payload)
            result = self.handle(action, arg)
            return json.dumps({"value":result}, ensure_ascii=False)
        except Exception as exc:
            return json.dumps({"error":str(exc)}, ensure_ascii=False)

    def handle(self, action, a):
        if action == "state":
            return self.snapshot()
        if action == "send":
            self.send(a)
        elif action == "chat":
            if self.attachments:
                raise ValueError("Önce ekleri gönder veya kaldır.")
            if a in [row[0] for row in self.snapshot()["chats"]]:
                self.chat = a
        elif action in ("new","project","folder"):
            if self.attachments:
                raise ValueError("Önce ekleri gönder veya kaldır.")
            if action == "folder":
                a = QFileDialog.getExistingDirectory(self.window, "Proje klasörünü seç")
                if not a:
                    return
                with self.db() as db:
                    db.execute("INSERT OR IGNORE INTO project VALUES(?)",(a,))
            with self.db() as db:
                recent = db.execute("SELECT id FROM chat WHERE project=? ORDER BY rowid DESC LIMIT 1", (a,)).fetchone()
            self.chat = recent[0] if recent and action != "new" else self.new_chat(a)
        elif action == "unlist":
            with self.db() as db:
                db.execute("DELETE FROM project WHERE path=?", (a,))
        elif action == "attach":
            paths, _ = QFileDialog.getOpenFileNames(self.window,"Metin dosyası ekle",a or "", "Metin ve kaynak dosyaları (*.*)")
            additions = []
            for path in paths:
                file = Path(path)
                if file.stat().st_size > 64000:
                    raise ValueError("Dosya başına sınır 64 KB.")
                content = file.read_text(encoding="utf-8-sig")
                if "\x00" in content:
                    raise ValueError("UTF-8 metin dosyası seç.")
                additions.append((file.name,content))
            if sum(len(c) for _,c in self.attachments+additions)>100000:
                raise ValueError("Eklerin toplam sınırı 100.000 karakter.")
            self.attachments.extend(additions)
        elif action == "detach":
            self.attachments.pop(a)
        elif action in ("save","delete"):
            updated = self.agents.copy()
            if action == "delete":
                if a == "main":
                    raise ValueError("Ana yönetici gerekli.")
                del updated[a]
            else:
                key = a["id"] or uuid4().hex
                agent = Agent(a["provider"],a["model"].strip(),a["role"].strip(),key=="main" or a["enabled"])
                if not agent.role:
                    raise ValueError("Rol adı gir.")
                arguments(agent)
                updated[key] = agent
            save_agents(updated)
            self.agents = updated
        elif action in ("models","quota","diff"):
            token, provider = a
            def fetch():
                try:
                    if action == "models":
                        value = CLAUDE_ALIASES if provider=="Claude Code" else list_models(provider)
                    elif action == "quota":
                        value = cli_version(provider)+"\n"+status_text(provider)
                    else:
                        if provider not in self.snapshot()["projects"]:
                            raise ValueError("Önce proje seç.")
                        out = subprocess.run(["git","-C",provider,"status","--short"],capture_output=True,encoding="utf-8",errors="replace",timeout=15)
                        if out.returncode:
                            raise ValueError(out.stderr.strip())
                        diff = subprocess.run(["git","-C",provider,"diff","--no-ext-diff","HEAD"],capture_output=True,encoding="utf-8",errors="replace",timeout=30)
                        value = (out.stdout+diff.stdout+diff.stderr)[:100000] or "Çalışma ağacı temiz."
                    message = {"token":token,"value":value}
                except Exception as exc:
                    message = {"token":token,"error":str(exc)}
                self.changed.emit(json.dumps(message))
            threading.Thread(target=fetch).start()
        elif action == "login":
            subprocess.Popen([executable(a),*{"Claude Code":["auth","login"],"Codex":["login"],"Antigravity": []}[a]],
                             env=provider_env(a),creationflags=subprocess.CREATE_NEW_CONSOLE)
        elif action == "copy":
            QApplication.clipboard().setText(a)
        elif action == "window":
            if a=="min": self.window.showMinimized()
            elif a=="max":
                if self.window.isMaximized(): self.window.showNormal()
                else: self.window.showMaximized()
            elif a=="close": self.window.close()
            elif a=="move": self.window.windowHandle().startSystemMove()
            elif a=="resize": self.window.windowHandle().startSystemResize(Qt.Edge.RightEdge | Qt.Edge.BottomEdge)
        self.changed.emit("state")


def create_window(directory=None):
    view = WorkspaceWindow()
    view.setPage(LocalPage(view))
    view.setWindowFlags(Qt.WindowType.Window | Qt.WindowType.FramelessWindowHint)
    view.setWindowTitle("AI Studio")
    view.resize(1380,860)
    view.setMinimumSize(600,440)
    view.settings().setAttribute(QWebEngineSettings.WebAttribute.LocalContentCanAccessRemoteUrls,False)
    channel = QWebChannel(view.page())
    bridge = Bridge(view, directory or Path(os.environ.get("LOCALAPPDATA",Path.home()))/"AI Studio")
    channel.registerObject("studio",bridge)
    view.page().setWebChannel(channel)
    view.bridge = bridge
    view.load(PAGE)
    return view


if __name__ == "__main__":
    app = QApplication(sys.argv)
    view = create_window()
    view.show()
    sys.exit(app.exec())
