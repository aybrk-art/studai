"use strict";
const $ = (s) => document.querySelector(s);
const esc = (v) =>
  String(v ?? "").replace(
    /[&<>"']/g,
    (c) =>
      ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[
        c
      ],
  );
const ico = (n) => '<i aria-hidden="true">' + esc(n) + "</i>";
const button = (cmd, text, icon = "", val = "", cls = "") =>
  '<button class="' +
  cls +
  '" data-c="' +
  cmd +
  '" data-v="' +
  esc(val) +
  '">' +
  (icon ? ico(icon) : "") +
  '<span class="ellipsis">' +
  esc(text) +
  "</span></button>";
let api,
  S,
  serial = 0,
  noticeTimer,
  formId,
  renderTicket = 0;
const waits = new Map(),
  dialog = $("dialog");
function tell(msg) {
  const target = dialog.open ? $("#dialogError") : $("#notice");
  target.textContent = msg;
  clearTimeout(noticeTimer);
  noticeTimer = setTimeout(() => (target.textContent = ""), 6000);
}
async function rpc(name, data = null) {
  const raw = await api.request(name, JSON.stringify(data));
  const r = JSON.parse(raw);
  if (r.error) throw Error(r.error);
  return r.value;
}
async function job(name, arg) {
  const token = String(++serial);
  return new Promise((resolve, reject) => {
    waits.set(token, { resolve, reject });
    rpc(name, [token, arg]).catch((e) => {
      waits.delete(token);
      reject(e);
    });
  });
}
const nav = [
  ["chat", "Sohbet", "forum"],
  ["agents", "Ajan yönetimi", "smart_toy"],
  ["providers", "Model sağlayıcıları", "hub"],
  ["workflow", "Görev akışı", "account_tree"],
  ["attach", "Proje dosyaları", "folder_copy"],
  ["diff", "Git değişiklikleri", "difference"],
];
function modal(title, body) {
  $("dialog h2").textContent = title;
  $("#dialogBody").innerHTML = body + '<p id="dialogError" role="alert"></p>';
  if (!dialog.open) dialog.showModal();
}
function project() {
  return S.chats.find((c) => c[0] === S.chat)?.[2] || "";
}
function basename(p) {
  return p.split(/[\\/]/).filter(Boolean).pop() || "Proje seç";
}
function theme() {
  document.documentElement.classList.toggle("light");
  localStorage.theme = document.documentElement.classList.contains("light")
    ? "light"
    : "dark";
}
document.documentElement.classList.toggle(
  "light",
  localStorage.theme === "light",
);
function visible(side, show) {
  $("#" + side).classList.toggle("hidden", !show);
  $('.grip[data-side="' + side + '"]').classList.toggle("hidden", !show);
}
for (const side of ["left", "right"]) {
  const toggle = () => {
    const show = $("#" + side).classList.contains("hidden");
    visible(side, show);
    if (show && !matchMedia("(prefers-reduced-motion: reduce)").matches) {
      $("#" + side).animate(
        [
          {
            opacity: 0,
            transform: "translateX(" + (side === "left" ? "-8px" : "8px") + ")",
          },
          { opacity: 1, transform: "none" },
        ],
        { duration: 150, easing: "ease-out" },
      );
    }
    localStorage[side + "Open"] = show;
    if (show && innerWidth <= 780)
      visible(side === "left" ? "right" : "left", false);
  };
  $("#" + side + "Toggle").onclick = toggle;
  visible(side, innerWidth > 780 && localStorage[side + "Open"] !== "false");
  if (localStorage[side + "Width"])
    document.documentElement.style.setProperty(
      "--" + side,
      localStorage[side + "Width"] + "px",
    );
  const grip = $('.grip[data-side="' + side + '"]');
  grip.onpointerdown = (e) => {
    grip.setPointerCapture(e.pointerId);
    grip.onpointermove = (ev) => {
      const other = $(
        "#" + (side === "left" ? "right" : "left"),
      ).getBoundingClientRect().width;
      const w = Math.max(
        160,
        Math.min(
          490,
          innerWidth - other - 310,
          side === "left" ? ev.clientX : innerWidth - ev.clientX,
        ),
      );
      document.documentElement.style.setProperty("--" + side, w + "px");
      localStorage[side + "Width"] = w;
    };
    grip.onpointerup = () => (grip.onpointermove = null);
  };
}
matchMedia("(max-width:780px)").addEventListener("change", (e) => {
  for (const s of ["left", "right"])
    visible(s, !e.matches && localStorage[s + "Open"] !== "false");
});
function prose(text) {
  const inline = (s) =>
    esc(s)
      .replace(/\*\*([^*\n]+)\*\*/g, "<strong>$1</strong>")
      .replace(/`([^`\n]+)`/g, "<code>$1</code>");
  return String(text)
    .split(/(```[^\n]*\n[\s\S]*?(?:```|$))/g)
    .map((block) => {
      if (!block.startsWith("```")) return inline(block);
      const line = block.indexOf("\n"),
        title = block.slice(3, line).trim() || "Kod";
      return (
        '<div class="codeblock"><div>' +
        ico("code") +
        esc(title) +
        '<button class="copy" title="Kodu kopyala">' +
        ico("content_copy") +
        "</button></div><pre>" +
        esc(block.slice(line + 1).replace(/```$/, "")) +
        "</pre></div>"
      );
    })
    .join("");
}
let feedSignature = "";
async function render() {
  const t = ++renderTicket;
  const next = await rpc("state");
  if (t !== renderTicket) return;
  const feed = $("#feed"),
    follow =
      !S ||
      S.chat !== next.chat ||
      feed.scrollHeight - feed.clientHeight - feed.scrollTop < 60;
  S = next;
  const p = project(),
    main = S.agents.main,
    active = S.busy === S.chat,
    tasks = S.events.filter((x) => x[0] === "task"),
    logs = S.events.filter((x) => x[0] === "log");
  $("#topProject").innerHTML = ico("folder_open") + esc(basename(p));
  $("#manager").innerHTML =
    '<b class="dot"></b> Yönetici <span>' +
    esc(main.model || main.provider) +
    "</span>" +
    ico("expand_more");
  $("#projectChip").innerHTML =
    ico("database") + "<span>" + esc(basename(p)) + "</span>";
  $("#runState").textContent = active ? "Çalışıyor" : "Hazır";
  $("nav").innerHTML = nav
    .map(([k, v, i]) => button(k, v, i, "", k === "chat" ? "active" : ""))
    .join("");
  $("#projects").innerHTML =
    S.projects
      .map((x) =>
        button("project", basename(x), "folder", x, x === p ? "active" : ""),
      )
      .join("") || button("folder", "Klasör ekle", "create_new_folder");
  $("#chats").innerHTML = S.chats
    .map(([id, title]) =>
      button(
        "history",
        title,
        "chat_bubble",
        id,
        id === S.chat ? "active" : "",
      ),
    )
    .join("");
  const messages = [];
  let trace = null;
  for (const event of S.events) {
    if (event[0] === "user") {
      trace = new Map();
      messages.push(event, ["trace", trace, event[2]]);
    } else if (event[0] === "task" && trace) {
      trace.set(event[1].agent_id, event[1]);
    } else if (["assistant", "error"].includes(event[0])) messages.push(event);
  }
  const taskText = {
    queued: "Sırada",
    running: "Çalışıyor",
    completed: "Tamamlandı",
    failed: "Hata",
  };
  function traceBlock(entries) {
    if (!entries.size) return "";
    return (
      '<details class="trace" open><summary>' +
      ico("account_tree") +
      " " +
      entries.size +
      " ajan görevi</summary>" +
      Array.from(
        entries.values(),
        (v) =>
          '<div class="traceRow">' +
          ico(
            v.status === "completed"
              ? "check_circle"
              : v.status === "failed"
                ? "error"
                : "schedule",
          ) +
          "<b>" +
          esc(v.role) +
          "</b><span>" +
          esc(v.instruction) +
          "</span><small>" +
          esc(taskText[v.status]) +
          "</small></div>",
      ).join("") +
      "</details>"
    );
  }
  const signature = JSON.stringify([S.chat, messages, tasks.length, main]);
  if (signature !== feedSignature) {
    feedSignature = signature;
    feed.innerHTML =
      messages
        .map(([k, v, ts]) =>
          k === "trace"
            ? traceBlock(v)
            : '<article class="msg ' +
              k +
              '"><div class="row">' +
              ico(
                k === "assistant" ? "hub" : k === "user" ? "person" : "error",
              ) +
              "<b>" +
              esc(k === "user" ? "Sen" : k === "error" ? "Hata" : "Yönetici") +
              '</b><span class="tag">' +
              esc(v.model || "") +
              "</span><time>" +
              esc(ts.slice(11)) +
              '</time></div><div class="prose">' +
              prose(v.text ?? v) +
              "</div>" +
              (v.files || [])
                .map(
                  (f) => "<small>" + ico("attach_file") + esc(f) + "</small>",
                )
                .join("") +
              "</article>",
        )
        .join("") ||
      '<div class="empty">' +
        ico("hub") +
        "<h1>Çalışma alanı</h1><p>" +
        esc(main.role) +
        " ile bir sohbet başlat veya görev için bir proje seç.</p>" +
        button("agents", "Ajanları düzenle", "smart_toy", "", "chip") +
        button("folder", "Proje ekle", "folder_open", "", "chip") +
        "</div>";
    if (follow) feed.scrollTop = feed.scrollHeight;
  }
  $("#files").innerHTML = S.files
    .map((f, i) => button("detach", f + " ×", "attach_file", i))
    .join("");
  $("#send").disabled = Boolean(S.busy);
  const status = {
    running: "Çalışıyor",
    queued: "Sırada",
    completed: "Tamamlandı",
    failed: "Hata",
  };
  function card(id, a) {
    const task = tasks.filter((x) => x[1].agent_id === id).at(-1)?.[1];
    let label =
      id === "main"
        ? active
          ? "Çalışıyor"
          : "Hazır"
        : task
          ? status[task.status]
          : a.enabled
            ? "Hazır"
            : "Kapalı";
    return (
      '<div class="card ' +
      (label === "Çalışıyor" ? "running" : "") +
      '"><button data-c="edit" data-v="' +
      esc(id) +
      '"><b class="dot" style="background:' +
      (id === "main" ? "#8b5cf6" : a.enabled ? "var(--blue)" : "var(--muted)") +
      '"></b><b class="ellipsis">' +
      esc(a.role) +
      '</b><span class="tag">' +
      label +
      "</span></button><small>" +
      esc(a.provider + " · " + (a.model || "Varsayılan model")) +
      "</small></div>"
    );
  }
  const open = $("#activity details")?.open ?? true;
  $("#activity").innerHTML =
    card("main", main) +
    "<h4>Ajanlar" +
    button("add", "Ekle", "add") +
    "</h4>" +
    Object.entries(S.agents)
      .filter(([id]) => id !== "main")
      .map(([id, a]) => card(id, a))
      .join("") +
    "<details " +
    (open ? "open" : "") +
    "><summary>" +
    ico("terminal") +
    " Görev günlüğü</summary><pre>" +
    esc(
      logs
        .slice(-12)
        .map((x) => x[2].slice(11) + "  " + x[1])
        .join("\n") || "Henüz görev yok.",
    ) +
    "</pre>" +
    button("workflow", "Tüm aktiviteler", "arrow_forward") +
    "</details>";
  $("#foot").textContent =
    (S.busy ? "●  Görev çalışıyor" : "●  Hazır") +
    "     ·     " +
    Object.values(S.agents).filter((a) => a.enabled).length +
    " etkin ajan";
  $("#system").textContent = S.system;
  if (dialog.open && dialog.dataset.live === "workflow") flow();
}
function flow() {
  const list = S.events.filter((x) => x[0] === "task" || x[0] === "log");
  modal(
    "Görev akışı",
    list
      .map(
        ([kind, v, t]) =>
          '<div class="card"><small>' +
          esc(t.slice(11)) +
          "</small><b>" +
          esc(kind === "task" ? v.role + " · " + v.status : v) +
          "</b>" +
          (kind === "task"
            ? '<div class="prose">' +
              esc(v.instruction) +
              "\n" +
              esc(v.detail) +
              "</div>"
            : "") +
          "</div>",
      )
      .join("") || "Bu sohbette henüz görev kaydı yok.",
  );
  dialog.dataset.live = "workflow";
}
async function edit(id) {
  formId = id;
  const a = S.agents[id] || {
    role: "",
    provider: "Codex",
    model: "",
    enabled: true,
  };
  modal(
    id ? "Ajanı düzenle" : "Ajan ekle",
    '<label for="role">Rol</label><input id="role"><label for="provider">Sağlayıcı</label><select id="provider">' +
      S.providers.map((p) => "<option>" + esc(p) + "</option>").join("") +
      '</select><label for="model">Model</label><input id="model" list="catalog" placeholder="CLI varsayılanı"><datalist id="catalog"></datalist><select aria-label="Katalogdan model seç" id="pick"></select><small id="hint"></small>' +
      (id !== "main"
        ? '<label><input id="enabled" type="checkbox"> Görev alabilir</label>'
        : "") +
      '<div class="actions">' +
      button("save", "Kaydet", "check", "", "primary") +
      (id && id !== "main" ? button("delete", "Sil", "delete", id) : "") +
      button("refreshModels", "Listeyi yenile", "refresh") +
      "</div>",
  );
  $("#role").value = a.role;
  $("#provider").value = a.provider;
  $("#model").value = a.model;
  if ($("#enabled")) $("#enabled").checked = a.enabled;
  $("#provider").onchange = () => {
    $("#model").value = "";
    models();
  };
  $("#pick").onchange = (e) => ($("#model").value = e.target.value);
  models();
}
async function models() {
  const picker = $("#pick"),
    p = $("#provider").value;
  picker.disabled = true;
  picker.innerHTML = "<option>Modeller yükleniyor…</option>";
  try {
    const list = await job("models", p);
    if (picker !== $("#pick") || p !== $("#provider").value) return;
    const options = list
      .map((m) => '<option value="' + esc(m) + '">' + esc(m) + "</option>")
      .join("");
    $("#catalog").innerHTML = options;
    picker.innerHTML = '<option value="">Katalogdan seç…</option>' + options;
    picker.disabled = false;
    $("#hint").textContent =
      p === "Claude Code"
        ? "Claude model takma adları"
        : list.length + " model";
  } catch (e) {
    if (picker === $("#pick")) {
      picker.innerHTML = "<option>Liste alınamadı</option>";
      tell(e.message);
    }
  }
}
async function quotas() {
  modal(
    "Model sağlayıcıları",
    S.providers
      .map(
        (p, i) =>
          '<section class="card"><div class="row"><b>' +
          esc(p) +
          "</b>" +
          button("login", "Giriş aç", "login", p) +
          '</div><pre id="q' +
          i +
          '">Sorgulanıyor…</pre></section>',
      )
      .join("") + button("providers", "Yenile", "refresh"),
  );
  await Promise.all(
    S.providers.map(async (p, i) => {
      const node = $("#q" + i);
      try {
        node.textContent = await job("quota", p);
      } catch (e) {
        node.textContent = e.message;
      }
    }),
  );
}
async function act(cmd, val = "") {
  dialog.dataset.live = "";
  switch (cmd) {
    case "chat":
      dialog.close();
      break;
    case "new":
    case "folder":
    case "project":
    case "history":
      await rpc(
        cmd === "history" ? "chat" : cmd,
        cmd === "new" ? project() : val,
      );
      dialog.close();
      break;
    case "unlist":
      await rpc("unlist", val);
      await render();
      return act("projects");
    case "projects":
      modal(
        "Çalışma alanları",
        S.projects
          .map(
            (p) =>
              '<div class="row">' +
              button("project", p, "folder", p, "listbtn") +
              button("unlist", "Listeden kaldır", "remove", p) +
              "</div>",
          )
          .join("") + button("folder", "Klasör ekle", "add"),
      );
      break;
    case "agents":
      modal(
        "Ajan yönetimi",
        Object.entries(S.agents)
          .map(([id, a]) =>
            button(
              "edit",
              a.role + " · " + a.provider + " · " + (a.model || "Varsayılan"),
              "smart_toy",
              id,
              "listbtn",
            ),
          )
          .join("") + button("add", "Yeni ajan", "add"),
      );
      break;
    case "add":
    case "edit":
      await edit(val);
      break;
    case "save":
      await rpc("save", {
        id: formId,
        role: $("#role").value,
        provider: $("#provider").value,
        model: $("#model").value,
        enabled: $("#enabled")?.checked ?? true,
      });
      dialog.close();
      break;
    case "delete":
      await rpc("delete", val);
      dialog.close();
      break;
    case "refreshModels":
      await models();
      break;
    case "providers":
      await quotas();
      break;
    case "login":
      await rpc("login", val);
      break;
    case "workflow":
      flow();
      break;
    case "attach":
      await rpc("attach", project());
      break;
    case "detach":
      await rpc("detach", Number(val));
      break;
    case "diff":
      modal("Git değişiklikleri", "<pre id='diff'>Sorgulanıyor…</pre>");
      {
        const node = $("#diff");
        try {
          node.textContent = await job("diff", project());
        } catch (e) {
          node.textContent = e.message;
        }
      }
      break;
    case "settings":
      modal("Görünüm", button("theme", "Açık / koyu tema", "contrast"));
      break;
    case "theme":
      theme();
      break;
    case "send":
      {
        const v = $("#prompt").value;
        if (v.trim()) {
          await rpc("send", v);
          $("#prompt").value = "";
        }
      }
      break;
    case "search":
      modal(
        "Çalışma alanında ara",
        '<input id="query" placeholder="Sohbet, ajan veya proje"><div id="matches"></div>',
      );
      {
        const update = () => {
          const q = $("#query").value.toLocaleLowerCase("tr");
          const rows = [
            ...S.chats.map(([k, t]) => ["history", t, "chat", k]),
            ...Object.entries(S.agents).map(([k, a]) => [
              "edit",
              a.role,
              "smart_toy",
              k,
            ]),
            ...S.projects.map((p) => ["project", p, "folder", p]),
          ];
          $("#matches").innerHTML = rows
            .filter((r) => r[1].toLocaleLowerCase("tr").includes(q))
            .map((r) => button(...r, "listbtn"))
            .join("");
        };
        $("#query").oninput = update;
        update();
        $("#query").focus();
      }
      break;
  }
}
function action(c, v) {
  act(c, v).catch((e) => tell(e.message));
}
document.addEventListener("click", (e) => {
  const copy = e.target.closest(".copy");
  if (copy) {
    rpc("copy", copy.closest(".codeblock").querySelector("pre").textContent);
    return;
  }
  const b = e.target.closest("[data-c]");
  if (b) action(b.dataset.c, b.dataset.v);
});
for (const [id, c, v] of [
  ["manager", "edit", "main"],
  ["projectChip", "projects"],
  ["topProject", "projects"],
  ["newChat", "new"],
  ["addProject", "folder"],
  ["search", "search"],
  ["theme", "theme"],
  ["team", "agents"],
  ["settings", "settings"],
  ["send", "send"],
  ["attach", "attach"],
])
  $("#" + id).onclick = () => action(c, v);
$("#dismiss").onclick = () => dialog.close();
document
  .querySelectorAll("[data-win]")
  .forEach((b) => (b.onclick = () => rpc("window", b.dataset.win)));
$("header").onmousedown = (e) => {
  if (!e.target.closest("button")) rpc("window", "move");
};
$("#size").onmousedown = () => rpc("window", "resize");
document.onkeydown = (e) => {
  if (!e.ctrlKey) return;
  const cmd = { k: "search", n: "new", Enter: "send" }[e.key];
  if (cmd && (!dialog.open || cmd === "search")) {
    e.preventDefault();
    action(cmd);
  }
};
new QWebChannel(qt.webChannelTransport, (channel) => {
  api = channel.objects.studio;
  api.changed.connect((msg) => {
    if (msg === "state") {
      render().catch((e) => tell(e.message));
      return;
    }
    const r = JSON.parse(msg),
      wait = waits.get(r.token);
    if (wait) {
      waits.delete(r.token);
      if (r.error) wait.reject(Error(r.error));
      else wait.resolve(r.value);
    }
  });
  render();
});
