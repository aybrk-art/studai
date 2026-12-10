"""Windows desktop entry point."""
import os
import queue
import subprocess
import threading
import tkinter as tk
from tkinter import messagebox, ttk
from uuid import uuid4

from account_status import cli_version, status_text
from engine import MANAGER_PROVIDERS, PROVIDERS, Agent, arguments, executable, orchestrate, provider_env
from model_catalog import CLAUDE_ALIASES, list_models
from settings import default_agents, load_agents, save_agents

BG = "#10131b"
PANEL = "#181d29"
FIELD = "#222a39"
FG = "#e5e9f3"
MUTED = "#a0aabd"
ACCENT = "#8ca9ff"
TASK_STATUS = {
    "queued": "Sırada", "running": "Çalışıyor",
    "completed": "Tamamlandı", "failed": "Başarısız",
}
LOGIN_ARGS = {"Claude Code": ("auth", "login"), "Codex": ("login",), "Antigravity": ()}


class App(tk.Tk):
    def __init__(self):
        super().__init__()
        self.title("AI Orchestrator · 0.3.1")
        self.geometry("1160x740")
        self.minsize(870, 620)
        self.configure(bg=BG)
        self.events = queue.Queue()
        self.history = []
        self.tasks = {}
        self.catalogs = {"Claude Code": CLAUDE_ALIASES}
        self.busy = False
        self.turn = 0

        try:
            self.agents = load_agents()
            notice = "Resmi CLI oturumunu açtıktan sonra sohbet başlat."
        except (OSError, ValueError) as exc:
            self.agents = default_agents()
            notice = f"Ayarlar okunamadı. {exc}"

        self.configure_styles()
        self.build_sidebar()
        self.build_workspace()
        self.status.set(notice)
        self.refresh_agents("main")
        self.after(75, self.poll)

    def configure_styles(self):
        style = ttk.Style(self)
        style.theme_use("clam")
        style.configure(".", background=PANEL, foreground=FG, fieldbackground=FIELD)
        style.configure("TButton", padding=7, borderwidth=0)
        style.configure("Primary.TButton", background=ACCENT, foreground=BG)
        style.map("TButton", background=[("active", "#34435d")], foreground=[("disabled", MUTED)])
        style.map("Primary.TButton", background=[("active", "#a4bbff"), ("disabled", FIELD)])
        style.map("TCombobox", fieldbackground=[("readonly", FIELD)], foreground=[("readonly", FG)])
        style.configure("Treeview", background=FIELD, fieldbackground=FIELD, foreground=FG, rowheight=28)
        style.configure("Treeview.Heading", background=PANEL, foreground=MUTED)
        style.map("Treeview", background=[("selected", "#35466c")], foreground=[("selected", FG)])
        style.configure("TNotebook", background=BG, borderwidth=0)
        style.configure("TNotebook.Tab", padding=(14, 8), background=PANEL, foreground=MUTED)
        style.map("TNotebook.Tab", background=[("selected", FIELD)], foreground=[("selected", FG)])

    def label(self, parent, text, size=11, color=FG, bg=PANEL):
        return tk.Label(parent, text=text, font=("Segoe UI", size), fg=color, bg=bg, justify="left")

    def table(self, parent, columns):
        frame = tk.Frame(parent, bg=PANEL)
        tree = ttk.Treeview(frame, columns=[column[0] for column in columns], show="headings", selectmode="browse")
        for key, title, width in columns:
            tree.heading(key, text=title)
            tree.column(key, width=width, minwidth=45)
        scroll = ttk.Scrollbar(frame, orient="vertical", command=tree.yview)
        tree.configure(yscrollcommand=scroll.set)
        tree.pack(side="left", fill="both", expand=True)
        scroll.pack(side="right", fill="y")
        return frame, tree

    def text_panel(self, parent, height=0, editable=False):
        frame = tk.Frame(parent, bg=PANEL)
        text = tk.Text(
            frame, height=height, wrap="word", bg=PANEL, fg=FG, insertbackground=FG,
            relief="flat", padx=14, pady=10, font=("Segoe UI", 11),
            state="normal" if editable else "disabled",
        )
        scrollbar = ttk.Scrollbar(frame, orient="vertical", command=text.yview)
        text.configure(yscrollcommand=scrollbar.set)
        text.pack(side="left", fill="both", expand=True)
        scrollbar.pack(side="right", fill="y")
        return frame, text

    def build_sidebar(self):
        sidebar = tk.Frame(self, bg=PANEL, padx=16, pady=20, width=326)
        sidebar.pack(side="left", fill="y")
        sidebar.pack_propagate(False)
        self.label(sidebar, "AI Orchestrator", 19, ACCENT).pack(anchor="w")
        self.label(sidebar, "Ajanlar", 11, MUTED).pack(anchor="w", pady=(20, 8))
        frame, self.agent_table = self.table(sidebar, (
            ("role", "Rol", 117), ("provider", "Sağlayıcı", 96), ("state", "Durum", 62),
        ))
        frame.pack(fill="both", expand=True)
        self.agent_table.bind("<Double-1>", lambda _: self.edit_selected())
        self.agent_table.bind("<Return>", lambda _: self.edit_selected())
        self.agent_table.bind("<<TreeviewSelect>>", self.agent_selection_changed)
        self.selected_model = tk.StringVar()
        tk.Label(sidebar, textvariable=self.selected_model, bg=PANEL, fg=MUTED, anchor="w").pack(fill="x", pady=(5, 0))

        actions = tk.Frame(sidebar, bg=PANEL)
        actions.pack(fill="x", pady=10)
        ttk.Button(actions, text="Ekle", command=self.edit_agent).pack(side="left")
        ttk.Button(actions, text="Düzenle", command=self.edit_selected).pack(side="left", padx=4)
        self.remove_agent_button = ttk.Button(actions, text="Sil", command=self.remove_selected, state="disabled")
        self.remove_agent_button.pack(side="left")
        ttk.Button(sidebar, text="Resmi CLI bağlantıları", command=self.connections).pack(fill="x")
        self.label(sidebar, "v0.3.1 · Sohbet ve danışma görevleri", 9, MUTED).pack(anchor="w", pady=(12, 0))

    def build_workspace(self):
        body = tk.Frame(self, bg=BG, padx=20, pady=18)
        body.pack(side="left", fill="both", expand=True)
        self.label(body, "Çalışma alanı", 21, bg=BG).pack(anchor="w", pady=(0, 12))
        tabs = ttk.Notebook(body)
        tabs.pack(fill="both", expand=True)

        conversation = tk.Frame(tabs, bg=BG)
        tabs.add(conversation, text="Sohbet")
        frame, self.chat = self.text_panel(conversation)
        frame.pack(fill="both", expand=True)
        self.chat.tag_configure("heading", foreground=ACCENT, font=("Segoe UI", 11, "bold"))
        frame, self.prompt = self.text_panel(conversation, height=4, editable=True)
        frame.pack(fill="x", pady=(10, 0))
        self.prompt.bind("<Control-Return>", self.send)
        buttons = tk.Frame(conversation, bg=BG)
        buttons.pack(fill="x", pady=(8, 0))
        self.send_button = ttk.Button(buttons, text="Gönder  ·  Ctrl+Enter", command=self.send, style="Primary.TButton")
        self.send_button.pack(side="right")
        ttk.Button(buttons, text="Yeni sohbet", command=self.reset).pack(side="left")

        activity = tk.PanedWindow(tabs, orient="vertical", bg=BG, sashwidth=7, borderwidth=0)
        tabs.add(activity, text="Ajan görevleri")
        frame, self.task_table = self.table(activity, (
            ("turn", "Tur", 45), ("role", "Ajan rolü", 160), ("provider", "Sağlayıcı / model", 220),
            ("status", "Durum", 115),
        ))
        self.task_table.configure(height=5)
        self.task_table.bind("<<TreeviewSelect>>", self.show_task)
        activity.add(frame, minsize=110)
        frame, self.task_detail = self.text_panel(activity, height=10)
        activity.add(frame, minsize=100)
        self.replace_text(self.task_detail, "Görev başlayınca bu listeden talimatı ve yanıtı inceleyebilirsin.")

        self.status = tk.StringVar()
        status = tk.Label(body, textvariable=self.status, bg=BG, fg=MUTED, anchor="w", font=("Segoe UI", 10))
        status.pack(fill="x", pady=(9, 0))

    def refresh_agents(self, selected):
        for row in self.agent_table.get_children():
            self.agent_table.delete(row)
        keys = ["main", *(key for key in self.agents if key != "main")]
        for key in keys:
            agent = self.agents[key]
            if key == "main":
                state = "Ana"
            else:
                state = "Etkin" if agent.enabled else "Kapalı"
            self.agent_table.insert("", "end", iid=key, values=(agent.role, agent.provider, state))
        if selected in self.agents:
            self.agent_table.selection_set(selected)
            self.agent_table.see(selected)

    def edit_selected(self):
        selection = self.agent_table.selection()
        if selection:
            self.edit_agent(selection[0])

    def agent_selection_changed(self, event):
        selection = self.agent_table.selection()
        state = "normal" if selection and selection[0] != "main" else "disabled"
        self.remove_agent_button.configure(state=state)
        self.selected_model.set((self.agents[selection[0]].model or "CLI varsayılan modeli") if selection else "")

    def remove_selected(self):
        selection = self.agent_table.selection()
        if not selection or selection[0] == "main":
            return
        key = selection[0]
        updated = self.agents.copy()
        del updated[key]
        self.apply_agents(updated, "main")

    def apply_agents(self, updated, selection):
        try:
            save_agents(updated)
        except OSError as exc:
            messagebox.showerror("Ayarlar kaydedilemedi", str(exc), parent=self)
            return False
        self.agents = updated
        self.refresh_agents(selection)
        self.status.set("Ajan ayarları kaydedildi.")
        return True

    def edit_agent(self, key=None):
        agent = self.agents.get(key, Agent("Codex"))
        agent_id = key or uuid4().hex
        dialog = tk.Toplevel(self, bg=PANEL, padx=18, pady=16)
        dialog.title("Ajanı düzenle" if key else "Ajan ekle")
        dialog.transient(self)
        dialog.resizable(False, False)
        dialog.grab_set()
        role = tk.StringVar(value=agent.role)
        provider = tk.StringVar(value=agent.provider)
        model = tk.StringVar(value=agent.model)
        enabled = tk.BooleanVar(value=agent.enabled)
        note = tk.StringVar()
        choices = MANAGER_PROVIDERS if key == "main" else tuple(PROVIDERS)
        self.label(dialog, "Rol").grid(row=0, column=0, sticky="w")
        role_field = ttk.Entry(dialog, textvariable=role, width=39)
        role_field.grid(row=0, column=1, sticky="ew", pady=5)
        self.label(dialog, "Sağlayıcı").grid(row=1, column=0, sticky="w")
        provider_field = ttk.Combobox(dialog, textvariable=provider, values=choices, state="readonly")
        provider_field.grid(row=1, column=1, sticky="ew", pady=5)
        self.label(dialog, "Model").grid(row=2, column=0, sticky="w")
        model_field = ttk.Combobox(dialog, textvariable=model)
        model_field.grid(row=2, column=1, sticky="ew", pady=5)
        if key != "main":
            ttk.Checkbutton(dialog, text="Görev alabilir", variable=enabled).grid(row=3, column=1, sticky="w")
        hint = tk.Label(dialog, textvariable=note, bg=PANEL, fg=MUTED, justify="left", wraplength=390)
        hint.grid(row=4, column=0, columnspan=2, sticky="w", pady=8)

        def show_models():
            model_field.configure(values=("", *self.catalogs.get(provider.get(), ())))

        def provider_changed(_):
            model.set("")
            update_provider()
            load_catalog_if_needed()

        def load_catalog_if_needed():
            selected = provider.get()
            if selected in {"Codex", "Antigravity"} and selected not in self.catalogs:
                refresh_models()

        def update_provider():
            selected = provider.get()
            show_models()
            if selected == "Claude Code":
                refresh.grid_remove()
                note.set("Boş bırakılırsa CLI varsayılanı kullanılır. Listede Claude model takma adları bulunur.")
            else:
                refresh.grid(row=5, column=0, sticky="w", padx=(0, 8))
                refresh.configure(state="normal")
                note.set("Boş bırakılırsa CLI varsayılanı kullanılır. Model kimliğini elle de yazabilirsin.")

        def refresh_models():
            selected = provider.get()
            refresh.configure(state="disabled")
            note.set(f"{selected} model listesi alınıyor…")

            def complete(models, error):
                if not dialog.winfo_exists() or provider.get() != selected:
                    return
                refresh.configure(state="normal")
                if error:
                    note.set(f"Model listesi alınamadı. {error}")
                    return
                self.catalogs[selected] = models
                show_models()
                note.set(f"{len(models)} model bulundu.")

            self.background(lambda: list_models(selected), complete)

        def commit(event=None):
            name = role.get().strip()
            selected = provider.get()
            candidate = Agent(selected, model.get().strip(), name, key == "main" or enabled.get())
            try:
                if not name:
                    raise ValueError("Bir rol adı gir.")
                if selected not in choices:
                    raise ValueError("Bu rol için listede sunulan bir sağlayıcı seç.")
                arguments(candidate)
            except ValueError as exc:
                note.set(str(exc))
                return
            if self.apply_agents({**self.agents, agent_id: candidate}, agent_id):
                dialog.destroy()

        refresh = ttk.Button(dialog, text="Model listesini getir", command=refresh_models)
        ttk.Button(dialog, text="Kaydet", command=commit, style="Primary.TButton").grid(row=5, column=1, sticky="e")
        provider_field.bind("<<ComboboxSelected>>", provider_changed)
        dialog.bind("<Escape>", lambda _: dialog.destroy())
        dialog.bind("<Return>", commit)
        update_provider()
        load_catalog_if_needed()
        role_field.focus_set()

    def connections(self):
        dialog = tk.Toplevel(self, bg=PANEL, padx=18, pady=16)
        dialog.title("Resmi CLI bağlantıları ve kota")
        dialog.transient(self)
        dialog.columnconfigure(1, weight=1)
        self.label(dialog, "Giriş sağlayıcının kendi terminalinde tamamlanır.", 11, MUTED).grid(
            row=0, column=0, columnspan=3, sticky="w", pady=(0, 8),
        )

        for index, provider in enumerate(PROVIDERS, start=1):
            self.label(dialog, provider).grid(row=index, column=0, sticky="w", padx=(0, 12), pady=3)
            try:
                command = executable(provider)
            except RuntimeError as exc:
                self.label(dialog, str(exc), 9, MUTED).grid(row=index, column=1, sticky="w")
                continue
            state = self.label(dialog, "CLI bulundu · Hesap sorgulanıyor…", 9, MUTED)
            state.grid(row=index, column=1, sticky="w")

            def login(path=command, name=provider):
                if os.name != "nt":
                    messagebox.showinfo("Terminal", "Çalıştır: " + " ".join((PROVIDERS[name], *LOGIN_ARGS[name])), parent=dialog)
                    return
                try:
                    subprocess.Popen([path, *LOGIN_ARGS[name]], creationflags=subprocess.CREATE_NEW_CONSOLE, env=provider_env(name))
                except OSError as exc:
                    messagebox.showerror("CLI başlatılamadı", str(exc), parent=dialog)

            ttk.Button(dialog, text="Girişi aç", command=login).grid(row=index, column=2, sticky="e", padx=(12, 0))
            refresh = ttk.Button(dialog, text="Yenile")
            refresh.configure(command=lambda p=provider, s=state, button=refresh: self.check_status(dialog, p, s, button))
            refresh.grid(row=index, column=3, sticky="e", padx=(8, 0))
            self.check_status(dialog, provider, state, refresh)

    def check_status(self, dialog, provider, state, refresh):
        refresh.configure(state="disabled")
        state.configure(text="Hesap ve kota sorgulanıyor…", wraplength=420)

        def complete(detail, error):
            if dialog.winfo_exists():
                state.configure(text=f"Sorgu başarısız · {error}" if error else detail)
                refresh.configure(state="normal")

        def inspect_connection():
            version = cli_version(provider)
            kind = " · Bağımsız CLI" if provider == "Codex" and os.name == "nt" else ""
            try:
                status = status_text(provider)
            except (RuntimeError, OSError, ValueError, subprocess.TimeoutExpired) as exc:
                status = f"Hesap sorgusu başarısız · {exc}"
            return f"{version}{kind}\n{status}"

        self.background(inspect_connection, complete)

    def background(self, work, complete):
        def run():
            try:
                result = work()
            except Exception as exc:
                self.events.put(("callback", (complete, None, str(exc))))
            else:
                self.events.put(("callback", (complete, result, None)))

        # Finish subprocess cleanup even when the user closes the window mid-call.
        threading.Thread(target=run).start()

    def append_chat(self, heading, body):
        self.chat.configure(state="normal")
        self.chat.insert("end", heading + "\n", "heading")
        self.chat.insert("end", body + "\n\n")
        self.chat.see("end")
        self.chat.configure(state="disabled")

    @staticmethod
    def replace_text(widget, value):
        widget.configure(state="normal")
        widget.delete("1.0", "end")
        widget.insert("1.0", value)
        widget.configure(state="disabled")

    def send(self, event=None):
        if self.busy:
            return "break"
        question = self.prompt.get("1.0", "end-1c").strip()
        if not question:
            return "break"
        snapshot = self.agents.copy()
        main = snapshot["main"]
        try:
            if main.provider not in MANAGER_PROVIDERS:
                raise ValueError("Listeden bir ana yönetici sağlayıcısı seç.")
            arguments(main)
            executable(main.provider)
        except (ValueError, RuntimeError) as exc:
            self.status.set(str(exc))
            return "break"

        history = self.history.copy()
        self.turn += 1
        turn = self.turn
        self.append_chat("Sen", question)
        self.prompt.delete("1.0", "end")
        self.busy = True
        self.send_button.configure(state="disabled")

        def work():
            return orchestrate(
                question, snapshot, history,
                lambda status: self.events.put(("status", status)),
                on_task=lambda task: self.events.put(("task", (turn, snapshot[task.agent_id], task))),
            )

        def complete(answer, error):
            if error:
                self.append_chat("Hata", error)
                self.status.set("Sohbet turu başarısız.")
            else:
                self.history.extend((
                    {"role": "user", "content": question}, {"role": "assistant", "content": answer},
                ))
                self.append_chat(main.role, answer)
                self.status.set("Sohbet turu tamamlandı.")
            self.busy = False
            self.send_button.configure(state="normal")

        self.background(work, complete)
        return "break"

    def reset(self):
        if self.busy:
            return
        self.history.clear()
        self.tasks.clear()
        self.turn = 0
        for row in self.task_table.get_children():
            self.task_table.delete(row)
        self.replace_text(self.chat, "")
        self.replace_text(self.task_detail, "")
        self.status.set("Yeni sohbet başladı.")

    def update_task(self, turn, agent, task):
        key = f"{turn}:{task.agent_id}"
        self.tasks[key] = task
        values = (turn, agent.role, f"{agent.provider} / {agent.model or 'varsayılan'}", TASK_STATUS[task.status])
        if self.task_table.exists(key):
            self.task_table.item(key, values=values)
        else:
            self.task_table.insert("", "end", iid=key, values=values)
        if not self.task_table.selection():
            self.task_table.selection_set(key)
            self.task_table.see(key)
        if key in self.task_table.selection():
            self.show_task()

    def show_task(self, event=None):
        selection = self.task_table.selection()
        if not selection:
            return
        task = self.tasks[selection[0]]
        text = "Görev\n" + task.instruction
        if task.detail:
            heading = "Hata" if task.status == "failed" else "Ajan yanıtı"
            text += "\n\n" + heading + "\n" + task.detail
        self.replace_text(self.task_detail, text)

    def poll(self):
        for _ in range(100):
            try:
                kind, payload = self.events.get_nowait()
            except queue.Empty:
                break
            if kind == "status":
                self.status.set(payload)
            elif kind == "task":
                self.update_task(*payload)
            elif kind == "callback":
                callback, value, error = payload
                callback(value, error)
        self.after(75, self.poll)


if __name__ == "__main__":
    App().mainloop()
