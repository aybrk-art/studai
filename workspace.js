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
const ico = (n, cls = "") =>
  '<i aria-hidden="true"' +
  (cls ? ' class="' + esc(cls) + '"' : "") +
  ">" +
  esc(n) +
  "</i>";
const button = (cmd, text, icon = "", val = "", cls = "", extra = "") =>
  '<button type="button" class="' +
  cls +
  '" data-c="' +
  cmd +
  '" data-v="' +
  esc(val) +
  '">' +
  (icon ? ico(icon) : "") +
  '<span class="ellipsis">' +
  esc(text) +
  "</span>" +
  extra +
  "</button>";

const I18N = {
  tr: {
    searchPlaceholder: "Çalışma alanında ara…",
    searchTitle: "Çalışma alanında ara",
    searchInput: "Sohbet, ajan veya proje ara…",
    noMatches: "Eşleşen sonuç yok.",
    newChat: "Yeni sohbet",
    navChat: "Sohbet",
    navAgents: "Ajan yönetimi",
    navProviders: "Model sağlayıcıları",
    navWorkflow: "Görev akışı",
    navFiles: "Proje dosyaları",
    navDiff: "Git değişiklikleri",
    workspaces: "Çalışma alanları",
    history: "Sohbet geçmişi",
    settings: "Görünüm",
    leftPanel: "Gezinme paneli",
    rightPanel: "Ajan paneli",
    toggleTheme: "Temayı değiştir",
    minWin: "Küçült",
    maxWin: "Büyüt veya geri yükle",
    closeWin: "Kapat",
    addFolder: "Klasör ekle",
    addProjectTitle: "Proje klasörü ekle",
    selectProject: "Proje seç",
    orchestrator: "Yönetici",
    running: "Çalışıyor",
    enabledCount: "{n} etkin",
    enabledAgents: "{n} etkin ajan",
    taskRunning: "Görev çalışıyor",
    promptPlaceholder: "Yöneticiye mesaj yaz…",
    attach: "Dosya ekle",
    agents: "Ajanlar",
    sendTitle: "Gönder · Ctrl+Enter",
    liveActivity: "Canlı ajan aktivitesi",
    activeIdle: "{active} aktif · {idle} hazır",
    add: "Ekle",
    execLogs: "Görev günlüğü",
    noTasksYet: "Henüz görev yok.",
    allActivity: "Tüm aktiviteler",
    noFlowYet: "Bu sohbette henüz görev kaydı yok.",
    emptyTitle: "Çalışma alanı",
    emptyDesc:
      "{role} ile bir sohbet başlat, ajan modellerini yapılandır veya görev için bir proje seç.",
    editAgents: "Ajanları düzenle",
    addProject: "Proje ekle",
    error: "Hata",
    code: "Kod",
    copy: "Kopyala",
    copyTitle: "Kodu kopyala",
    delegatedMulti: "{p} sağlayıcıda {n} alt görev delege edildi",
    delegatedSingle: "{n} ajan görevi delege edildi",
    queued: "Sırada",
    completed: "Tamamlandı",
    failed: "Hata",
    coordinating: "Koordine ediyor",
    ready: "Hazır",
    offline: "Bağlı değil",
    disabled: "Kapalı",
    cliDefault: "CLI varsayılanı",
    cliDefaultAuto: "CLI varsayılanı (otomatik)",
    auto: "Otomatik",
    permWrite: "Yazma",
    permMcp: "MCP",
    permNet: "Ağ",
    editAgent: "Ajanı düzenle",
    addAgent: "Ajan ekle",
    roleLabel: "Rol",
    rolePlaceholder: "Örn. Kod inceleme, Modelleme, Roblox, Animasyon…",
    expertiseLabel: "Uzmanlık etiketleri",
    expertisePlaceholder: "Örn. blender, 3d, roblox, luau, react, css",
    instructionsLabel: "Özel rol talimatı (isteğe bağlı)",
    instructionsPlaceholder:
      "Örn. Headless Blender Python kullan, kaydedilen .blend dosyasını doğrula…",
    providerLabel: "Sağlayıcı",
    modelLabel: "Model",
    effortLabel: "Düşünme seviyesi",
    effortAuto: "Otomatik (CLI varsayılanı)",
    effortLow: "Düşük",
    effortMedium: "Orta",
    effortHigh: "Yüksek",
    turnEffortTitle: "Bu mesaj için düşünme seviyesini değiştir",
    turnEffortPrefix: "Düşünme",
    catalog: "Katalog",
    catalogCount: "Katalog ({n})",
    loading: "Yükleniyor…",
    loadingModels: "Modeller yükleniyor…",
    modelsCount: "{n} model",
    claudeAliases: "Claude model takma adları",
    catalogFailed: "Liste alınamadı",
    catalogEmptyErr:
      "Katalog listesi alınamadı. Model kimliğini doğrudan yazabilir veya listeyi yenileyebilirsin.",
    catalogCustom:
      "Katalogda eşleşme yok · Özel model kimliği kullanılacak: ",
    resetDefault: "Varsayılana sıfırla",
    canReceiveTasks: "Görev alabilir",
    canWriteFiles: "Proje dosyalarını oluşturabilir / düzenleyebilir",
    canWriteHint:
      "Yalnızca seçili çalışma alanı klasöründe dosya yazma ve yerel araç (Blender, Rojo, Python vb.) izni.",
    canUseMcp: "MCP araçlarını kullanabilir",
    canUseMcpHint:
      "Sağlayıcı CLI'ında kayıtlı MCP sunucularına (ör. Roblox Studio, Blender MCP, Figma) erişim.",
    canUseNet: "İnternet / ağ erişimi",
    canUseNetHint:
      "Paket kurulumu (npm, wally, pip) ve web dokümantasyonu erişimi.",
    save: "Kaydet",
    refreshList: "Listeyi yenile",
    delete: "Sil",
    openLogin: "Giriş aç",
    querying: "Sorgulanıyor…",
    refresh: "Yenile",
    remove: "Kaldır",
    noProjects: "Henüz eklenmiş bir proje klasörü yok.",
    projectMemory: "Proje hafızası",
    memoryBtn: "Hafıza",
    memoryActive: "Hafıza ✓",
    memoryHint:
      "Bu kurallar ve mimari notlar, bu projede açılan her yeni sohbette ana yönetici ve tüm uzmanlarla otomatik paylaşılır.",
    memoryPlaceholder:
      "Örn. Roblox projesinde Rojo + Luau kullanıyoruz; dist/ klasörüne dokunma; Blender 4.x Python API kullan…",
    clearMemory: "Temizle",
    newAgent: "Yeni ajan",
    toggleThemeBtn: "Açık / koyu tema değiştir",
    langLabel: "Arayüz dili",
    langTr: "Türkçe",
    langEn: "English",
    resizeTitle: "Pencereyi boyutlandır",
  },
  en: {
    searchPlaceholder: "Search workspace…",
    searchTitle: "Search workspace",
    searchInput: "Search chats, agents, or projects…",
    noMatches: "No matching results.",
    newChat: "New conversation",
    navChat: "Workspace chat",
    navAgents: "Agent management",
    navProviders: "Model providers",
    navWorkflow: "Workflow graph",
    navFiles: "Project files",
    navDiff: "Git diff & review",
    workspaces: "Workspaces",
    history: "Conversation history",
    settings: "Appearance",
    leftPanel: "Toggle navigation sidebar",
    rightPanel: "Toggle live agent activity",
    toggleTheme: "Toggle light / dark theme",
    minWin: "Minimize",
    maxWin: "Maximize or restore",
    closeWin: "Close",
    addFolder: "Add folder",
    addProjectTitle: "Add project folder",
    selectProject: "Select project",
    orchestrator: "Orchestrator",
    running: "Running",
    enabledCount: "{n} active",
    enabledAgents: "{n} active agents",
    taskRunning: "Task running",
    promptPlaceholder: "Message Orchestrator…",
    attach: "Attach",
    agents: "Agents",
    sendTitle: "Send · Ctrl+Enter",
    liveActivity: "Live agent activity",
    activeIdle: "{active} active · {idle} idle",
    add: "Add",
    execLogs: "Execution logs",
    noTasksYet: "No tasks yet.",
    allActivity: "All activity",
    noFlowYet: "No task records in this conversation yet.",
    emptyTitle: "Workspace",
    emptyDesc:
      "Start a conversation with {role}, configure specialist models, or select a project folder.",
    editAgents: "Manage agents",
    addProject: "Add project",
    error: "Error",
    code: "Code",
    copy: "Copy",
    copyTitle: "Copy code",
    delegatedMulti: "Delegated {n} subtasks across {p} providers",
    delegatedSingle: "Delegated {n} agent tasks",
    queued: "Queued",
    completed: "Completed",
    failed: "Failed",
    coordinating: "Coordinating",
    ready: "Idle",
    offline: "Offline",
    disabled: "Disabled",
    cliDefault: "CLI default",
    cliDefaultAuto: "CLI default (automatic)",
    auto: "Auto",
    permWrite: "Write",
    permMcp: "MCP",
    permNet: "Net",
    editAgent: "Edit agent",
    addAgent: "Add agent",
    roleLabel: "Role",
    rolePlaceholder: "e.g. Code Reviewer, 3D Modeling, Roblox, Animation…",
    expertiseLabel: "Expertise tags",
    expertisePlaceholder: "e.g. blender, 3d, roblox, luau, react, css",
    instructionsLabel: "Custom role instructions (optional)",
    instructionsPlaceholder:
      "e.g. Use headless Blender Python scripts and verify saved .blend files…",
    providerLabel: "Provider",
    modelLabel: "Model",
    effortLabel: "Reasoning effort",
    effortAuto: "Auto (CLI default)",
    effortLow: "Low",
    effortMedium: "Medium",
    effortHigh: "High",
    turnEffortTitle: "Cycle reasoning effort for this message",
    turnEffortPrefix: "Effort",
    catalog: "Catalog",
    catalogCount: "Catalog ({n})",
    loading: "Loading…",
    loadingModels: "Loading models…",
    modelsCount: "{n} models",
    claudeAliases: "Claude model aliases",
    catalogFailed: "Failed to load list",
    catalogEmptyErr:
      "Could not fetch model catalog. You can type a custom model ID directly or refresh.",
    catalogCustom: "No match in catalog · Custom model ID will be used: ",
    resetDefault: "Reset to default",
    canReceiveTasks: "Can receive tasks",
    canWriteFiles: "Can create / edit project files",
    canWriteHint:
      "Allows file edits and local CLI tools (Blender, Rojo, Python, etc.) strictly inside the selected workspace.",
    canUseMcp: "Can use MCP tools",
    canUseMcpHint:
      "Allows using MCP servers configured in the provider CLI (e.g. Roblox Studio, Blender MCP, Figma).",
    canUseNet: "Internet / network access",
    canUseNetHint:
      "Allows package installation (npm, wally, pip) and web documentation access.",
    save: "Save",
    refreshList: "Refresh list",
    delete: "Delete",
    openLogin: "Open login",
    querying: "Checking…",
    refresh: "Refresh",
    remove: "Remove",
    noProjects: "No project folders added yet.",
    projectMemory: "Project memory",
    memoryBtn: "Memory",
    memoryActive: "Memory ✓",
    memoryHint:
      "These rules and architectural notes are automatically shared with the orchestrator and all specialists in every new chat for this project.",
    memoryPlaceholder:
      "e.g. Use Rojo + Luau for Roblox; never touch dist/; use Blender 4.x Python API…",
    clearMemory: "Clear",
    newAgent: "New agent",
    toggleThemeBtn: "Toggle light / dark theme",
    langLabel: "Interface language",
    langTr: "Türkçe",
    langEn: "English",
    resizeTitle: "Resize window",
  },
};

let lang = localStorage.lang === "tr" ? "tr" : "en";

function t(key, vars = null) {
  let str = (I18N[lang] && I18N[lang][key]) || I18N.tr[key] || key;
  if (vars) {
    for (const [k, v] of Object.entries(vars)) {
      str = str.replaceAll("{" + k + "}", String(v));
    }
  }
  return str;
}

function applyStaticLang() {
  document.documentElement.lang = lang;
  const setText = (sel, text) => {
    const el = $(sel);
    if (el) el.textContent = text;
  };
  const setTitle = (sel, title) => {
    const el = $(sel);
    if (el) el.title = title;
  };
  const searchLabel = $(".searchLabel");
  if (searchLabel)
    searchLabel.innerHTML = ico("search") + " " + esc(t("searchPlaceholder"));
  setTitle("#leftToggle", t("leftPanel"));
  setTitle("#rightToggle", t("rightPanel"));
  setTitle("#theme", t("toggleTheme"));
  setTitle('[data-win="min"]', t("minWin"));
  setTitle('[data-win="max"]', t("maxWin"));
  setTitle('[data-win="close"]', t("closeWin"));
  const newChatLead = $("#newChat .btnLead");
  if (newChatLead) newChatLead.innerHTML = ico("add") + " " + esc(t("newChat"));
  setText("#left section:not(.history) h4 span", t("workspaces"));
  setTitle("#addProject", t("addProjectTitle"));
  setText("#left section.history h4 span", t("history"));
  setText("#settingsLabel", t("settings"));
  setText("#langToggle", lang.toUpperCase());
  const prompt = $("#prompt");
  if (prompt) prompt.placeholder = t("promptPlaceholder");
  const attachBtn = $("#attach");
  if (attachBtn)
    attachBtn.innerHTML = ico("attach_file") + " " + esc(t("attach"));
  const teamBtn = $("#team");
  if (teamBtn) teamBtn.innerHTML = ico("alternate_email") + " " + esc(t("agents"));
  syncEffortButton();
  setTitle("#send", t("sendTitle"));
  setText(".activityTitle b", t("liveActivity"));
  setTitle("#size", t("resizeTitle"));
}

function setLang(nextLang) {
  lang = nextLang === "en" ? "en" : "tr";
  localStorage.lang = lang;
  applyStaticLang();
  feedSignature = "";
  if (S) render();
  if (isModalOpen() && dialog.dataset.live === "settings") act("settings");
}

let api,
  S,
  serial = 0,
  noticeTimer,
  formId,
  turnEffort = "",
  renderTicket = 0,
  appliedTicket = 0,
  catalogList = [],
  catalogOpen = false,
  catalogFilter = false,
  catalogLoading = false,
  catalogFocus = -1;

const waits = new Map(),
  overlay = $("#modalOverlay"),
  dialog = $("#dialog");

const EFFORT_CYCLE = ["", "low", "medium", "high"];

function effortName(level) {
  if (level === "low") return t("effortLow");
  if (level === "medium") return t("effortMedium");
  if (level === "high") return t("effortHigh");
  return t("auto");
}

function effortTag(a) {
  return a && a.effort ? " · " + effortName(a.effort) : "";
}

function syncEffortButton() {
  const btn = $("#effortBtn");
  if (!btn) return;
  btn.innerHTML =
    ico("psychology") +
    " " +
    esc(t("turnEffortPrefix") + ": " + effortName(turnEffort));
  btn.title = t("turnEffortTitle");
  btn.classList.toggle("activeEffort", Boolean(turnEffort));
}

function isModalOpen() {
  return !overlay.classList.contains("hidden");
}

function closeModal() {
  setCatalogOpen(false);
  dialog.dataset.live = "";
  overlay.classList.add("hidden");
}

function tell(msg) {
  const target = isModalOpen() ? $("#dialogError") : $("#notice");
  if (!target) return;
  target.textContent = msg;
  clearTimeout(noticeTimer);
  noticeTimer = setTimeout(() => {
    if (target) target.textContent = "";
  }, 6000);
}

async function rpc(name, data = null) {
  const payload = JSON.stringify(data);
  const raw = window.__TAURI__
    ? await window.__TAURI__.core.invoke("studio_request", {
        action: name,
        payload,
      })
    : await api.request(name, payload);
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

function navItems() {
  return [
    ["chat", t("navChat"), "forum"],
    ["agents", t("navAgents"), "smart_toy"],
    ["providers", t("navProviders"), "hub"],
    ["workflow", t("navWorkflow"), "account_tree"],
    ["attach", t("navFiles"), "folder_copy"],
    ["diff", t("navDiff"), "difference"],
  ];
}

function modal(title, body) {
  setCatalogOpen(false);
  $("#dialog h2").textContent = title;
  $("#dialogBody").innerHTML = body + '<p id="dialogError" role="alert"></p>';
  if (!isModalOpen()) {
    overlay.classList.remove("hidden");
    dialog.focus();
  }
}

function project() {
  return S.chats.find((c) => c[0] === S.chat)?.[2] || "";
}

function permTags(a) {
  const tags = [];
  if (a.can_write) tags.push(t("permWrite"));
  if (a.allow_mcp) tags.push(t("permMcp"));
  if (a.allow_network) tags.push(t("permNet"));
  return tags.length ? " · " + tags.join("+") : "";
}

function basename(p) {
  return p.split(/[\\/]/).filter(Boolean).pop() || t("selectProject");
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
applyStaticLang();

function visible(side, show) {
  $("#" + side).classList.toggle("hidden", !show);
  $('.grip[data-side="' + side + '"]').classList.toggle("hidden", !show);
  $("#" + side + "Toggle").classList.toggle("panelOpen", show);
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
        180,
        Math.min(
          480,
          innerWidth - other - 320,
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
        title = block.slice(3, line).trim() || t("code");
      return (
        '<div class="codeblock"><div>' +
        ico("code") +
        "<span>" +
        esc(title) +
        "</span>" +
        '<button type="button" class="copy" title="' +
        esc(t("copyTitle")) +
        '">' +
        ico("content_copy") +
        "<span>" +
        esc(t("copy")) +
        "</span></button></div><pre>" +
        esc(block.slice(line + 1).replace(/```$/, "")) +
        "</pre></div>"
      );
    })
    .join("");
}

let feedSignature = "";
async function render() {
  const ticket = ++renderTicket;
  const next = await rpc("state");
  if (ticket < appliedTicket) return;
  appliedTicket = ticket;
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
    logs = S.events.filter((x) => x[0] === "log"),
    agentEntries = Object.entries(S.agents),
    workers = agentEntries.filter(([id]) => id !== "main"),
    providerReady = S.provider_ready || {},
    isConnected = (provider) => providerReady[provider] === true,
    isOffline = (provider) => providerReady[provider] === false,
    connectedProvidersCount = Object.values(providerReady).filter(Boolean).length,
    enabledCount = agentEntries.filter(
      ([, a]) => a.enabled && isConnected(a.provider),
    ).length;

  $("#topProject").innerHTML =
    ico("folder_open") + '<span class="ellipsis">' + esc(basename(p)) + "</span>";
  $("#manager").innerHTML =
    '<b class="dot"></b><span>' +
    esc(t("orchestrator")) +
    '</span><span class="chipModel ellipsis">' +
    esc(main.model || main.provider) +
    "</span>" +
    ico("expand_more");
  const hasMem = Boolean(p && S.project_memories && S.project_memories[p]);
  $("#projectChip").innerHTML =
    ico("database") +
    '<span class="ellipsis">' +
    esc(p ? "@" + basename(p) : t("selectProject")) +
    "</span>" +
    (hasMem ? '<span class="memDot" title="' + esc(t("projectMemory")) + '"></span>' : "");

  const runNode = $("#runState");
  runNode.textContent = active
    ? t("running")
    : t("enabledCount", { n: enabledCount });
  runNode.classList.toggle("busy", active);

  $("nav").innerHTML = navItems()
    .map(([k, v, i]) => {
      let badge = "";
      if (k === "chat") badge = '<span class="navDot"></span>';
      else if (k === "agents")
        badge = '<span class="navBadge">' + agentEntries.length + "</span>";
      else if (k === "providers")
        badge =
          '<span class="navDot' +
          (connectedProvidersCount > 0 ? " green" : "") +
          '"></span>';
      return button(k, v, i, "", k === "chat" ? "active" : "", badge);
    })
    .join("");

  $("#projects").innerHTML =
    S.projects
      .map(
        (x) =>
          '<button type="button" class="' +
          (x === p ? "active" : "") +
          '" data-c="project" data-v="' +
          esc(x) +
          '"><span class="wsSwatch"></span><span class="ellipsis">' +
          esc(basename(x)) +
          "</span></button>",
      )
      .join("") || button("folder", t("addFolder"), "create_new_folder");

  $("#chats").innerHTML = S.chats
    .map(([id, title]) =>
      button(
        "history",
        title === "Yeni sohbet" || title === "New conversation"
          ? t("newChat")
          : title,
        "chat_bubble",
        id,
        id === S.chat ? "active" : "",
      ),
    )
    .join("");

  const turns = [];
  let currentTurn = null;
  for (const event of S.events) {
    if (event[0] === "user") {
      turns.push({ kind: "user", value: event[1], stamp: event[2] });
      currentTurn = {
        kind: "orchestrator",
        trace: new Map(),
        reply: null,
        stamp: event[2],
      };
      turns.push(currentTurn);
    } else if (event[0] === "task" && currentTurn) {
      currentTurn.trace.set(event[1].agent_id, event[1]);
      currentTurn.stamp = event[2];
    } else if (event[0] === "assistant") {
      if (currentTurn && !currentTurn.reply) {
        currentTurn.reply = event[1];
        currentTurn.stamp = event[2];
      } else {
        turns.push({
          kind: "orchestrator",
          trace: new Map(),
          reply: event[1],
          stamp: event[2],
        });
      }
    } else if (event[0] === "error") {
      turns.push({ kind: "error", value: event[1], stamp: event[2] });
    }
  }

  const taskText = {
    queued: t("queued"),
    running: t("running"),
    completed: t("completed"),
    failed: t("failed"),
  };
  const taskClass = {
    queued: "wait",
    running: "run",
    completed: "done",
    failed: "fail",
  };
  const taskIcon = {
    queued: "schedule",
    running: "pending",
    completed: "check_circle",
    failed: "error",
  };

  function traceBlock(entries) {
    if (!entries.size) return "";
    const providersUsed = new Set(
      Array.from(entries.keys(), (id) => S.agents[id]?.provider).filter(Boolean),
    );
    const summaryText =
      providersUsed.size > 1
        ? t("delegatedMulti", { p: providersUsed.size, n: entries.size })
        : t("delegatedSingle", { n: entries.size });
    return (
      '<details class="trace" open><summary>' +
      ico("expand_more", "chev") +
      "<span>" +
      esc(summaryText) +
      "</span></summary>" +
      Array.from(entries.values(), (v) => {
        const cls = taskClass[v.status] || "wait";
        const prov = S.agents[v.agent_id]?.provider;
        const detail = (prov ? prov + " · " : "") + v.instruction;
        return (
          '<div class="traceRow">' +
          ico(taskIcon[v.status] || "schedule", cls) +
          "<b>" +
          esc(v.role) +
          "</b><span>" +
          esc(detail) +
          '</span><small class="' +
          cls +
          '">' +
          esc(taskText[v.status] || v.status) +
          "</small></div>"
        );
      }).join("") +
      "</details>"
    );
  }

  function renderTurn(turn) {
    if (turn.kind === "user") {
      const v = turn.value;
      const files = (v.files || [])
        .map(
          (f) =>
            '<span class="filePill">' + ico("description") + esc(f) + "</span>",
        )
        .join("");
      return (
        '<article class="msg user">' +
        (files ? '<div class="userFiles">' + files + "</div>" : "") +
        '<div class="userBubble"><div class="prose">' +
        prose(v.text ?? v) +
        "</div></div></article>"
      );
    }
    if (turn.kind === "error") {
      return (
        '<article class="msg error"><div class="msgHead"><span class="msgAvatar">' +
        ico("error") +
        '</span><span class="msgAuthor">' +
        esc(t("error")) +
        "</span><time>" +
        esc((turn.stamp || "").slice(11)) +
        '</time></div><div class="prose">' +
        prose(turn.value?.text ?? turn.value) +
        "</div></article>"
      );
    }
    if (!turn.trace.size && !turn.reply) return "";
    const modelName = turn.reply?.model || main.model || main.provider;
    return (
      '<article class="msg assistant"><div class="msgHead"><span class="msgAvatar">' +
      ico("hub") +
      '</span><span class="msgAuthor">' +
      esc(t("orchestrator")) +
      "</span>" +
      (modelName
        ? '<span class="msgModel">' + esc(modelName) + "</span>"
        : "") +
      "<time>" +
      esc((turn.stamp || "").slice(11)) +
      "</time></div>" +
      traceBlock(turn.trace) +
      (turn.reply
        ? '<div class="prose">' + prose(turn.reply.text ?? turn.reply) + "</div>"
        : "") +
      "</article>"
    );
  }

  const signature = JSON.stringify([lang, S.chat, S.events, main]);
  if (signature !== feedSignature) {
    feedSignature = signature;
    const html = turns.map(renderTurn).join("");
    feed.innerHTML =
      html ||
      '<div class="empty"><div class="emptyBadge">' +
        ico("hub") +
        "</div><h1>" +
        esc(t("emptyTitle")) +
        "</h1><p>" +
        esc(t("emptyDesc", { role: main.role })) +
        "</p>" +
        '<div class="emptyActions">' +
        button("agents", t("editAgents"), "smart_toy", "", "chip") +
        button("folder", t("addProject"), "folder_open", "", "chip") +
        "</div></div>";
    if (follow) feed.scrollTop = feed.scrollHeight;
  }

  $("#files").innerHTML = S.files
    .map((f, i) => button("detach", f + " ×", "attach_file", i))
    .join("");
  $("#send").disabled = Boolean(S.busy);

  const runningWorkers = workers.filter(
    ([id]) =>
      tasks.filter((x) => x[1].agent_id === id).at(-1)?.[1]?.status ===
      "running",
  ).length;
  const idleWorkers =
    workers.filter(([, a]) => a.enabled && isConnected(a.provider)).length -
    runningWorkers;
  $("#activityMeta").textContent = t("activeIdle", {
    active: active ? runningWorkers + 1 : runningWorkers,
    idle: Math.max(0, idleWorkers),
  });

  function card(id, a) {
    const task = tasks.filter((x) => x[1].agent_id === id).at(-1)?.[1];
    const isMain = id === "main";
    const offline = isOffline(a.provider);
    let label = isMain
      ? active
        ? t("coordinating")
        : offline
          ? t("offline")
          : t("ready")
      : task
        ? taskText[task.status]
        : !a.enabled
          ? t("disabled")
          : offline
            ? t("offline")
            : t("ready");
    let tagCls = isMain
      ? offline && !active
        ? ""
        : "coord"
      : task?.status === "running"
        ? "run"
        : task?.status === "completed"
          ? "done"
          : task?.status === "failed"
            ? "fail"
            : "";
    let cardCls =
      "card clickable" +
      (isMain ? " mainCard" : "") +
      ((isMain && active) || task?.status === "running" ? " running" : "") +
      (task?.status === "failed" ? " failed" : "");
    let dotColor =
      offline && !active
        ? "var(--outline)"
        : isMain
          ? "var(--violet)"
          : a.enabled
            ? "var(--electric)"
            : "var(--outline)";
    let bar = "";
    if (
      !isMain &&
      task &&
      ["running", "completed", "failed"].includes(task.status)
    ) {
      const bCls = taskClass[task.status];
      bar =
        '<div class="barTrack"><div class="barFill ' + bCls + '"></div></div>';
    }
    return (
      '<div class="' +
      cardCls +
      '"><button type="button" data-c="edit" data-v="' +
      esc(id) +
      '"><div class="cardHead"><b class="dot" style="background:' +
      dotColor +
      '"></b><span class="cardTitle ellipsis">' +
      esc(a.role) +
      '</span><span class="tag ' +
      tagCls +
      '">' +
      esc(label) +
      '</span></div><div class="cardMeta">' +
      esc(
        a.provider +
          " · " +
          (a.model || t("cliDefault")) +
          effortTag(a) +
          (!isMain ? permTags(a) : ""),
      ) +
      "</div>" +
      (!isMain && task?.instruction
        ? '<p class="cardDesc">' + esc(task.instruction) + "</p>"
        : "") +
      bar +
      "</button></div>"
    );
  }

  const activeWorkers = [],
    idleWorkersList = [];
  for (const [id, a] of workers) {
    const task = tasks.filter((x) => x[1].agent_id === id).at(-1)?.[1];
    if (task && ["running", "completed", "failed"].includes(task.status))
      activeWorkers.push([id, a, task]);
    else idleWorkersList.push([id, a, task]);
  }

  function tagChips(a) {
    if (!a.expertise || !a.expertise.trim()) return "";
    const parts = a.expertise
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean)
      .slice(0, 4);
    if (!parts.length) return "";
    return (
      '<span class="tagRow">' +
      parts.map((p) => '<span class="expChip">' + esc(p) + "</span>").join("") +
      "</span>"
    );
  }

  function idleRow(id, a, task) {
    const connected = isConnected(a.provider);
    const offline = isOffline(a.provider);
    const st = task
      ? taskText[task.status]
      : !a.enabled
        ? t("disabled")
        : offline
          ? t("offline")
          : t("ready");
    const dotCls = !a.enabled
      ? "taskDot off"
      : connected
        ? "taskDot on"
        : "taskDot wait";
    const dotTitle = !a.enabled
      ? t("disabled")
      : connected
        ? t("canReceiveTasks")
        : t("canReceiveTasks") + " · " + t("offline");
    const statusCls = !a.enabled
      ? "idleStatus off"
      : connected && !task
        ? "idleStatus ready"
        : "idleStatus";
    return (
      '<button type="button" class="idleRow' +
      (a.enabled ? "" : " isDisabled") +
      '" data-c="edit" data-v="' +
      esc(id) +
      '"><span class="idleInfo"><span class="idleTitleRow"><b class="' +
      dotCls +
      '" title="' +
      esc(dotTitle) +
      '"></b><span class="cardTitle ellipsis">' +
      esc(a.role) +
      '</span></span><span class="cardMeta ellipsis">' +
      esc(
        a.provider +
          " · " +
          (a.model || t("cliDefault")) +
          effortTag(a) +
          permTags(a),
      ) +
      "</span>" +
      tagChips(a) +
      '</span><span class="' +
      statusCls +
      '">' +
      esc(st) +
      "</span></button>"
    );
  }

  const open = $("#activity details")?.open ?? true;
  $("#activity").innerHTML =
    card("main", main) +
    "<h4><span>" +
    esc(t("agents")) +
    "</span>" +
    button("add", t("add"), "add") +
    "</h4>" +
    activeWorkers.map(([id, a]) => card(id, a)).join("") +
    (idleWorkersList.length
      ? '<div class="idleGroup">' +
        idleWorkersList.map(([id, a, tk]) => idleRow(id, a, tk)).join("") +
        "</div>"
      : "") +
    '<details class="logBox" ' +
    (open ? "open" : "") +
    '><summary><span class="logLead">' +
    ico("terminal") +
    "<span>" +
    esc(t("execLogs")) +
    "</span></span>" +
    ico("expand_more", "chev") +
    '</summary><div class="logBody"><pre>' +
    esc(
      logs
        .slice(-12)
        .map((x) => x[2].slice(11) + "  " + x[1])
        .join("\n") || t("noTasksYet"),
    ) +
    "</pre>" +
    button("workflow", t("allActivity"), "arrow_forward") +
    "</div></details>";

  $("#foot").innerHTML =
    '<span class="footLeft"><span class="footDot' +
    (S.busy ? " busy" : enabledCount === 0 ? " off" : "") +
    '"></span><span>' +
    esc(S.busy ? t("taskRunning") : t("enabledAgents", { n: enabledCount })) +
    "</span><span>·</span><span>" +
    esc(S.providers.join(" · ")) +
    "</span></span>";
  $("#system").textContent = S.system;
  if (isModalOpen() && dialog.dataset.live === "workflow") flow();
}

function flow() {
  const list = S.events.filter((x) => x[0] === "task" || x[0] === "log");
  modal(
    t("navWorkflow"),
    '<div class="dialogList">' +
      (list
        .map(
          ([kind, v, ts]) =>
            '<div class="card"><small>' +
            esc(ts.slice(11)) +
            "</small><div><b>" +
            esc(kind === "task" ? v.role + " · " + v.status : v) +
            "</b></div>" +
            (kind === "task"
              ? '<div class="prose">' +
                esc(v.instruction) +
                (v.detail ? "\n" + esc(v.detail) : "") +
                "</div>"
              : "") +
            "</div>",
        )
        .join("") ||
        '<div class="catalogEmpty">' + esc(t("noFlowYet")) + "</div>") +
      "</div>",
  );
  dialog.dataset.live = "workflow";
}

function syncModelControls() {
  const input = $("#model"),
    clear = $("#clearModel");
  if (!input || !clear) return;
  clear.classList.toggle("hidden", !input.value.trim());
}

function renderCatalog() {
  const menu = $("#catalogMenu"),
    input = $("#model");
  if (!menu || !input) return;
  const cur = input.value.trim();
  const q = catalogFilter ? cur.toLocaleLowerCase(lang) : "";
  if (catalogLoading) {
    menu.innerHTML =
      '<div class="catalogEmpty">' + esc(t("loadingModels")) + "</div>";
    return;
  }
  const filtered = q
    ? catalogList.filter((m) => m.toLocaleLowerCase(lang).includes(q))
    : catalogList;
  const rows = [];
  if (!q || (t("cliDefault") + " " + t("auto")).toLocaleLowerCase(lang).includes(q)) {
    const isDef = cur === "";
    rows.push(
      '<button type="button" role="option" class="catalogItem defaultItem' +
        (isDef ? " selected" : "") +
        '" data-model=""><span class="ellipsis">' +
        esc(t("cliDefault")) +
        '</span><span class="itemMeta"><span class="itemTag">' +
        esc(t("auto")) +
        "</span>" +
        (isDef ? ico("check") : "") +
        "</span></button>",
    );
  }
  for (const m of filtered) {
    const sel = cur === m;
    rows.push(
      '<button type="button" role="option" class="catalogItem' +
        (sel ? " selected" : "") +
        '" data-model="' +
        esc(m) +
        '"><span class="ellipsis">' +
        esc(m) +
        "</span>" +
        (sel ? '<span class="itemMeta">' + ico("check") + "</span>" : "") +
        "</button>",
    );
  }
  if (!catalogList.length) {
    rows.push(
      '<div class="catalogEmpty">' + esc(t("catalogEmptyErr")) + "</div>",
    );
  } else if (!filtered.length && q) {
    rows.push(
      '<div class="catalogEmpty">' +
        esc(t("catalogCustom")) +
        "<code>" +
        esc(cur) +
        "</code></div>",
    );
  }
  menu.innerHTML = rows.join("");
  const items = menu.querySelectorAll(".catalogItem");
  if (catalogFocus >= items.length) catalogFocus = items.length - 1;
  if (catalogFocus >= 0 && items[catalogFocus]) {
    items[catalogFocus].classList.add("focused");
    items[catalogFocus].scrollIntoView({ block: "nearest" });
  }
}

function setCatalogOpen(open, filterMode = false) {
  catalogOpen = open;
  catalogFilter = filterMode;
  if (!open) catalogFocus = -1;
  const menu = $("#catalogMenu"),
    combo = $("#modelCombo"),
    btn = $("#toggleCatalog");
  if (menu) menu.classList.toggle("hidden", !open);
  if (combo) combo.classList.toggle("open", open);
  if (btn) btn.setAttribute("aria-expanded", String(open));
  if (open) renderCatalog();
}

function chooseCatalogModel(val) {
  const input = $("#model");
  if (!input) return;
  input.value = val;
  syncModelControls();
  setCatalogOpen(false);
  input.focus();
}

async function edit(id) {
  formId = id;
  catalogList = [];
  const a = S.agents[id] || {
    role: "",
    provider: "Codex",
    model: "",
    enabled: true,
    can_write: false,
    allow_mcp: false,
    allow_network: false,
  };
  modal(
    id ? t("editAgent") : t("addAgent"),
    '<div class="field"><label for="role">' +
      esc(t("roleLabel")) +
      '</label><input id="role" placeholder="' +
      esc(t("rolePlaceholder")) +
      '"></div>' +
      '<div class="field"><label for="provider">' +
      esc(t("providerLabel")) +
      '</label><div class="selectWrap"><select id="provider">' +
      S.providers.map((p) => "<option>" + esc(p) + "</option>").join("") +
      "</select>" +
      ico("expand_more") +
      "</div></div>" +
      '<div class="field"><div class="fieldHead"><label for="model">' +
      esc(t("modelLabel")) +
      '</label><span id="hint" class="fieldHint"></span></div>' +
      '<div class="comboWrap" id="modelWrap"><div class="combo" id="modelCombo">' +
      '<input id="model" placeholder="' +
      esc(t("cliDefaultAuto")) +
      '" autocomplete="off" spellcheck="false">' +
      '<button type="button" id="clearModel" class="comboClear hidden" title="' +
      esc(t("resetDefault")) +
      '">' +
      ico("close") +
      "</button>" +
      '<button type="button" id="toggleCatalog" class="comboBtn" aria-expanded="false"><span>' +
      esc(t("catalog")) +
      "</span>" +
      ico("expand_more") +
      "</button></div>" +
      '<div id="catalogMenu" class="catalogMenu hidden" role="listbox"></div></div></div>' +
      '<div class="field"><label for="effort">' +
      esc(t("effortLabel")) +
      '</label><select id="effort">' +
      '<option value="">' +
      esc(t("effortAuto")) +
      "</option>" +
      '<option value="low">' +
      esc(t("effortLow")) +
      "</option>" +
      '<option value="medium">' +
      esc(t("effortMedium")) +
      "</option>" +
      '<option value="high">' +
      esc(t("effortHigh")) +
      "</option>" +
      "</select></div>" +
      (id !== "main"
        ? '<div class="field"><label for="expertise">' +
          esc(t("expertiseLabel")) +
          '</label><input id="expertise" placeholder="' +
          esc(t("expertisePlaceholder")) +
          '"></div>' +
          '<div class="field"><label for="instructions">' +
          esc(t("instructionsLabel")) +
          '</label><textarea id="instructions" rows="2" placeholder="' +
          esc(t("instructionsPlaceholder")) +
          '"></textarea></div>' +
          '<div class="permGroup">' +
          '<label class="checkRow"><input id="enabled" type="checkbox"> ' +
          esc(t("canReceiveTasks")) +
          "</label>" +
          '<label class="checkRow"><input id="canWrite" type="checkbox"> ' +
          esc(t("canWriteFiles")) +
          "</label>" +
          '<div class="checkHint">' +
          esc(t("canWriteHint")) +
          "</div>" +
          '<label class="checkRow"><input id="allowMcp" type="checkbox"> ' +
          esc(t("canUseMcp")) +
          "</label>" +
          '<div class="checkHint">' +
          esc(t("canUseMcpHint")) +
          "</div>" +
          '<label class="checkRow"><input id="allowNetwork" type="checkbox"> ' +
          esc(t("canUseNet")) +
          "</label>" +
          '<div class="checkHint">' +
          esc(t("canUseNetHint")) +
          "</div>" +
          "</div>"
        : "") +
      '<div class="actions">' +
      button("save", t("save"), "check", "", "primary") +
      button("refreshModels", t("refreshList"), "refresh", "", "secondaryBtn") +
      (id && id !== "main"
        ? button("delete", t("delete"), "delete", id, "danger")
        : "") +
      "</div>",
  );

  const roleInput = $("#role"),
    providerSelect = $("#provider"),
    modelInput = $("#model");
  roleInput.value = a.role;
  providerSelect.value = a.provider;
  modelInput.value = a.model;
  if ($("#effort")) $("#effort").value = a.effort || "";
  if ($("#expertise")) $("#expertise").value = a.expertise || "";
  if ($("#instructions")) $("#instructions").value = a.instructions || "";
  if ($("#enabled")) $("#enabled").checked = a.enabled;
  if ($("#canWrite")) $("#canWrite").checked = Boolean(a.can_write);
  if ($("#allowMcp")) $("#allowMcp").checked = Boolean(a.allow_mcp);
  if ($("#allowNetwork")) $("#allowNetwork").checked = Boolean(a.allow_network);
  syncModelControls();

  providerSelect.onchange = () => {
    modelInput.value = "";
    syncModelControls();
    setCatalogOpen(false);
    models();
  };
  $("#toggleCatalog").onclick = () => setCatalogOpen(!catalogOpen, false);
  $("#clearModel").onclick = () => chooseCatalogModel("");
  modelInput.oninput = () => {
    syncModelControls();
    setCatalogOpen(true, true);
  };
  modelInput.onkeydown = (e) => {
    const items = $("#catalogMenu")?.querySelectorAll(".catalogItem") || [];
    if (e.key === "ArrowDown") {
      e.preventDefault();
      if (!catalogOpen) setCatalogOpen(true, false);
      else if (items.length) {
        catalogFocus = (catalogFocus + 1) % items.length;
        renderCatalog();
      }
    } else if (e.key === "ArrowUp" && catalogOpen && items.length) {
      e.preventDefault();
      catalogFocus = (catalogFocus - 1 + items.length) % items.length;
      renderCatalog();
    } else if (
      e.key === "Enter" &&
      catalogOpen &&
      catalogFocus >= 0 &&
      items[catalogFocus]
    ) {
      e.preventDefault();
      chooseCatalogModel(items[catalogFocus].dataset.model);
    } else if (e.key === "Escape" && catalogOpen) {
      e.preventDefault();
      e.stopPropagation();
      setCatalogOpen(false);
    }
  };
  models();
}

async function models() {
  const providerEl = $("#provider"),
    hintEl = $("#hint"),
    toggleBtn = $("#toggleCatalog");
  if (!providerEl) return;
  const p = providerEl.value;
  catalogLoading = true;
  catalogList = [];
  if (hintEl) hintEl.textContent = t("loadingModels");
  if (toggleBtn) toggleBtn.querySelector("span").textContent = t("loading");
  if (catalogOpen) renderCatalog();
  try {
    const list = await job("models", p);
    if ($("#provider") !== providerEl || p !== providerEl.value) return;
    catalogLoading = false;
    catalogList = list;
    if (hintEl) {
      hintEl.textContent =
        p === "Claude Code"
          ? t("claudeAliases")
          : t("modelsCount", { n: list.length });
    }
    if (toggleBtn) {
      toggleBtn.querySelector("span").textContent = t("catalogCount", {
        n: list.length,
      });
    }
    if (catalogOpen) renderCatalog();
  } catch (e) {
    if ($("#provider") === providerEl && p === providerEl.value) {
      catalogLoading = false;
      catalogList = [];
      if (hintEl) hintEl.textContent = t("catalogFailed");
      if (toggleBtn) toggleBtn.querySelector("span").textContent = t("catalog");
      if (catalogOpen) renderCatalog();
      tell(e.message);
    }
  }
}

function quotas() {
  modal(
    t("navProviders"),
    S.providers
      .map(
        (p, i) =>
          '<section class="card providerCard"><div class="row"><b>' +
          esc(p) +
          "</b>" +
          button("login", t("openLogin"), "login", p, "secondaryBtn") +
          '</div><pre id="q' +
          i +
          '">' +
          esc(t("querying")) +
          "</pre></section>",
      )
      .join("") +
      '<div class="actions">' +
      button("providers", t("refresh"), "refresh", "", "secondaryBtn") +
      "</div>",
  );
  S.providers.forEach(async (p, i) => {
    const node = $("#q" + i);
    if (!node) return;
    try {
      const res = await job("quota", p);
      if ($("#q" + i) === node) node.textContent = res;
    } catch (e) {
      if ($("#q" + i) === node) node.textContent = e.message;
    }
  });
}

async function act(cmd, val = "") {
  if (!S && cmd !== "theme" && cmd !== "lang") return;
  dialog.dataset.live = "";
  switch (cmd) {
    case "chat":
      closeModal();
      break;
    case "new":
    case "folder":
    case "project":
    case "history":
      await rpc(
        cmd === "history" ? "chat" : cmd,
        cmd === "new" ? project() : val,
      );
      closeModal();
      break;
    case "unlist":
      await rpc("unlist", val);
      await render();
      return act("projects");
    case "projects":
      modal(
        t("workspaces"),
        '<div class="dialogList">' +
          (S.projects
            .map((p) => {
              const hasM = Boolean(
                S.project_memories && S.project_memories[p],
              );
              return (
                '<div class="row">' +
                button("project", p, "folder", p, "listbtn") +
                button(
                  "memory",
                  hasM ? t("memoryActive") : t("memoryBtn"),
                  "bookmark",
                  p,
                  hasM ? "primary" : "secondaryBtn",
                ) +
                button("unlist", t("remove"), "delete", p, "danger") +
                "</div>"
              );
            })
            .join("") ||
            '<div class="catalogEmpty">' + esc(t("noProjects")) + "</div>") +
          "</div>" +
          '<div class="actions">' +
          button("folder", t("addFolder"), "add", "", "primary") +
          "</div>",
      );
      break;
    case "memory":
      {
        const target = val || project();
        if (!target) return act("projects");
        const existing = (S.project_memories && S.project_memories[target]) || "";
        modal(
          t("projectMemory") + " · " + basename(target),
          '<div class="checkHint" style="margin:0 0 10px 0">' +
            esc(t("memoryHint")) +
            "</div>" +
            '<div class="field"><textarea id="projectMemory" rows="8" placeholder="' +
            esc(t("memoryPlaceholder")) +
            '"></textarea></div>' +
            '<div class="actions">' +
            button("saveMemory", t("save"), "check", target, "primary") +
            (existing
              ? button("clearMemory", t("clearMemory"), "delete", target, "danger")
              : "") +
            button("projects", t("workspaces"), "arrow_back", "", "secondaryBtn") +
            "</div>",
        );
        $("#projectMemory").value = existing;
        $("#projectMemory").focus();
      }
      break;
    case "saveMemory":
      await rpc("save_memory", {
        project: val,
        content: $("#projectMemory")?.value ?? "",
      });
      await render();
      return act("projects");
    case "clearMemory":
      await rpc("save_memory", { project: val, content: "" });
      await render();
      return act("projects");
    case "agents":
      modal(
        t("navAgents"),
        '<div class="dialogList">' +
          Object.entries(S.agents)
            .map(([id, a]) =>
              button(
                "edit",
                a.role,
                "smart_toy",
                id,
                "listbtn",
                "<small>" +
                  esc(
                    a.provider +
                      " · " +
                      (a.model || t("cliDefault")) +
                      (id !== "main" ? permTags(a) : "") +
                      (id !== "main" && !a.enabled
                        ? " · " + t("disabled")
                        : ""),
                  ) +
                  "</small>",
              ),
            )
            .join("") +
          "</div>" +
          '<div class="actions">' +
          button("add", t("newAgent"), "add", "", "primary") +
          "</div>",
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
        effort: $("#effort")?.value ?? "",
        enabled: $("#enabled")?.checked ?? true,
        can_write: $("#canWrite")?.checked ?? false,
        allow_mcp: $("#allowMcp")?.checked ?? false,
        allow_network: $("#allowNetwork")?.checked ?? false,
        expertise: $("#expertise")?.value ?? "",
        instructions: $("#instructions")?.value ?? "",
      });
      closeModal();
      break;
    case "delete":
      await rpc("delete", val);
      closeModal();
      break;
    case "refreshModels":
      await models();
      break;
    case "providers":
      quotas();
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
      modal(t("navDiff"), "<pre id='diff'>" + esc(t("querying")) + "</pre>");
      {
        const node = $("#diff");
        job("diff", project())
          .then((res) => {
            if ($("#diff") === node) node.textContent = res;
          })
          .catch((e) => {
            if ($("#diff") === node) node.textContent = e.message;
          });
      }
      break;
    case "settings":
      modal(
        t("settings"),
        '<div class="dialogList">' +
          button("theme", t("toggleThemeBtn"), "contrast", "", "listbtn") +
          '<div class="field"><label>' +
          esc(t("langLabel")) +
          '</label><div class="row">' +
          button(
            "lang",
            t("langTr"),
            "translate",
            "tr",
            lang === "tr" ? "primary" : "secondaryBtn",
          ) +
          button(
            "lang",
            t("langEn"),
            "translate",
            "en",
            lang === "en" ? "primary" : "secondaryBtn",
          ) +
          "</div></div>" +
          "</div>",
      );
      dialog.dataset.live = "settings";
      break;
    case "lang":
      setLang(val || (lang === "tr" ? "en" : "tr"));
      break;
    case "theme":
      theme();
      break;
    case "effort":
      {
        const idx = EFFORT_CYCLE.indexOf(turnEffort);
        turnEffort = EFFORT_CYCLE[(idx + 1) % EFFORT_CYCLE.length];
        syncEffortButton();
      }
      break;
    case "send":
      {
        const v = $("#prompt").value;
        if (v.trim()) {
          await rpc("send", { text: v, effort: turnEffort });
          $("#prompt").value = "";
        }
      }
      break;
    case "search":
      modal(
        t("searchTitle"),
        '<input id="query" placeholder="' +
          esc(t("searchInput")) +
          '"><div id="matches"></div>',
      );
      {
        const update = () => {
          const q = $("#query").value.toLocaleLowerCase(lang);
          const rows = [
            ...S.chats.map(([k, title]) => [
              "history",
              title === "Yeni sohbet" || title === "New conversation"
                ? t("newChat")
                : title,
              "chat_bubble",
              k,
            ]),
            ...Object.entries(S.agents).map(([k, a]) => [
              "edit",
              a.role,
              "smart_toy",
              k,
            ]),
            ...S.projects.map((p) => ["project", p, "folder", p]),
          ];
          $("#matches").innerHTML =
            rows
              .filter((r) => r[1].toLocaleLowerCase(lang).includes(q))
              .map((r) => button(...r, "listbtn"))
              .join("") ||
            '<div class="catalogEmpty">' + esc(t("noMatches")) + "</div>";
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

overlay.addEventListener("mousedown", (e) => {
  if (e.target === overlay) closeModal();
});

document.addEventListener("click", (e) => {
  if (catalogOpen && !e.target.closest("#modelWrap")) {
    setCatalogOpen(false);
  }
  const catItem = e.target.closest(".catalogItem");
  if (catItem) {
    chooseCatalogModel(catItem.dataset.model);
    return;
  }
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
  ["effortBtn", "effort"],
  ["settings", "settings"],
  ["langToggle", "lang"],
  ["send", "send"],
  ["attach", "attach"],
])
  $("#" + id).onclick = () => action(c, v);

$("#dismiss").onclick = () => closeModal();

document
  .querySelectorAll("[data-win]")
  .forEach((b) => (b.onclick = () => rpc("window", b.dataset.win)));
$("header").onmousedown = (e) => {
  if (!e.target.closest("button")) rpc("window", "move");
};
$("#size").onmousedown = () => rpc("window", "resize");
document.onkeydown = (e) => {
  if (e.key === "Escape" && isModalOpen()) {
    e.preventDefault();
    if (catalogOpen) setCatalogOpen(false);
    else closeModal();
    return;
  }
  if (!e.ctrlKey) return;
  const cmd = { k: "search", n: "new", Enter: "send" }[e.key];
  if (cmd && (!isModalOpen() || cmd === "search")) {
    e.preventDefault();
    action(cmd);
  }
};

function handleBridgeEvent(msg) {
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
}

if (window.__TAURI__) {
  window.__TAURI__.event
    .listen("studio-changed", (ev) => handleBridgeEvent(ev.payload))
    .then(() => render());
} else if (typeof QWebChannel !== "undefined") {
  new QWebChannel(qt.webChannelTransport, (channel) => {
    api = channel.objects.studio;
    api.changed.connect(handleBridgeEvent);
    render();
  });
}
