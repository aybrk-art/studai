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
    deleteChat: "Sohbeti sil",
    navChat: "Sohbet",
    navAgents: "Ajan yönetimi",
    navProviders: "Model sağlayıcıları",
    navMcp: "MCP Merkezi",
    navSkills: "Skill Kütüphanesi",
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
    cancelled: "Durduruldu",
    skipped: "Atlandı",
    cancelRun: "Çalışan görevi durdur",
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
    installCli: "CLI Kur",
    updateCli: "CLI Güncelle",
    installingCli: "CLI kuruluyor… (birkaç saniye sürebilir)",
    updatingCli: "CLI güncelleniyor…",
    cliInstalled: "Kurulu",
    cliMissing: "Kurulu değil",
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
    mcpHubTitle: "Merkezi MCP Hub",
    mcpHubSection: "Studai MCP Sunucuları (tüm sağlayıcılarda ortak)",
    mcpDiscoveredSection: "CLI'larda Otomatik Bulunan MCP Sunucuları",
    mcpAdd: "MCP sunucusu ekle",
    mcpEdit: "MCP sunucusunu düzenle",
    mcpName: "Sunucu adı",
    mcpNamePlaceholder: "Örn. blender, roblox, figma",
    mcpTransport: "Aktarım türü",
    mcpCommand: "Komut",
    mcpCommandPlaceholder: "Örn. uvx veya npx",
    mcpArgs: "Argümanlar (her satırda bir argüman)",
    mcpArgsPlaceholder: "Örn.\n-y\n@modelcontextprotocol/server-filesystem",
    mcpUrl: "MCP sunucu URL'si",
    mcpUrlPlaceholder: "https://mcp.example.com/mcp",
    mcpImport: "Hub'a aktar",
    mcpImported: "Hub'da",
    mcpNoneHub: "Henüz Studai Hub'a eklenmiş MCP sunucusu yok.",
    mcpNoneDiscovered: "Kurulu CLI'larda kayıtlı MCP sunucusu bulunamadı.",
    mcpAssignLabel: "Bu ajana özel MCP sunucuları",
    mcpAssignHint:
      "Belirli sunucuları seçersen ajan yalnızca onları kullanır (kota tasarrufu + izolasyon). Hiçbirini seçmezsen sağlayıcıdaki tüm MCP'ler açık kalır.",
    mcpAssignEmpty: "Atanacak MCP bulunamadı. Sol menüdeki MCP Merkezi'nden ekleyebilirsin.",
    mcpSourceHub: "Hub",
    skillsTitle: "Sağlayıcı Bağımsız Skill Kütüphanesi (SKILL.md)",
    skillsStudaiSection: "Studai Skill'leri (~/.studai/skills/)",
    skillsDiscoveredSection: "Proje & CLI Skill'leri (Otomatik Bulunan)",
    skillAdd: "Yeni SKILL.md",
    skillEdit: "SKILL.md düzenle",
    skillImportFile: ".md dosyası aktar",
    skillCopyToStudai: "Kütüphaneye kopyala",
    skillIdLabel: "Skill kimliği (slug)",
    skillIdPlaceholder: "Örn. blender-mesh, roblox-rojo",
    skillNameLabel: "Ad",
    skillNamePlaceholder: "Örn. Blender Mesh Uzmanı",
    skillDescLabel: "Kısa açıklama (tetikleyici özet)",
    skillDescPlaceholder:
      "Örn. Temiz manifold 3D mesh oluşturma ve .blend doğrulama kuralları",
    skillBodyLabel: "Talimat içeriği (SKILL.md Markdown)",
    skillBodyPlaceholder: "Adım adım kuralları, kontrol listelerini ve örnekleri yaz…",
    skillNoneStudai: "Henüz Studai kütüphanesine eklenmiş SKILL.md yok.",
    skillNoneDiscovered: "Aktif projede veya kurulu CLI'larda skill bulunamadı.",
    skillAssignLabel: "Atanan Skill'ler (SKILL.md)",
    skillAssignHint:
      "Seçili SKILL.md talimatları Codex, Antigravity ve Claude Code dahil tüm sağlayıcılarda bu ajana otomatik ve kota dostu biçimde yüklenir.",
    skillAssignEmpty:
      "Henüz skill yok. Sol menüdeki Skill Kütüphanesi'nden oluşturabilir veya .md dosyası aktarabilirsin.",
    skillTag: "Skill",
    pendingReviews: "Bekleyen İzole Değişiklikler (Worktree / Snapshot)",
    noPendingReviews: "Onay bekleyen izole ajan değişikliği yok.",
    workspaceGitDiff: "Çalışma Alanı Git Diff",
    approveAll: "Tümünü Onayla",
    rollbackAll: "Tümünü Geri Al",
    applyFile: "Onayla",
    rollbackFile: "Geri Al",
    overlapWarn: "Çakışma",
    kindWorktree: "Git Worktree (İzole)",
    kindSnapshot: "Snapshot (Yedekli)",
    showDiff: "Diff önizlemesi",
    permApproval: "Onay",
    requireApproval: "Çalıştırmadan önce insan onayı iste (Approval Gate)",
    requireApprovalHint:
      "Bu ajan çalışmadan önce komutu, izinleri ve çalışma alanını gösterir; sen Onayla demeden CLI başlatılmaz.",
    approvalTitle: "İnsan onayı bekleniyor",
    approveAction: "Onayla",
    denyAction: "Reddet",
    receiptsTitle: "İşlem Makbuzları (Denetim Kaydı)",
    noReceiptsYet: "Henüz kaydedilmiş uzman işlem makbuzu yok.",
    flowLogsTitle: "Görev & Günlük Akışı",
    decisionAuto: "Otomatik",
    decisionApproved: "Onaylandı",
    decisionDenied: "Reddedildi",
    secretsRedactedBadge: "Gizli anahtarlar otomatik maskelenir",
    fallbackLabel: "Yedek sağlayıcı (isteğe bağlı)",
    fallbackNone: "Yok (kapalı · sessiz geçiş yapılmaz)",
    fallbackHint:
      "Yalnızca kota/hız sınırı hatasında bu yedek sağlayıcıya geçer ve sohbet günlüğünde açıkça bildirir.",
    failoverOrderLabel: "Ana Yönetici Yedekleme Sırası (Failover)",
    failoverOrderHint:
      "Ana yönetici kota/hız sınırına ulaşırsa seçili sağlayıcılar sırayla devralır. Hiçbiri seçili değilse otomatik geçiş yapılmaz.",
    permFallback: "Yedek",
    permSubagents: "Alt-Ajan",
    canSpawnSubagents: "Alt ajan oluşturabilir (Bütçeli Alt Ajan Ağacı)",
    canSpawnSubagentsHint:
      "Büyük görevlerde kendi altında en fazla 3 paralel salt-okunur alt ajan (maks. derinlik 2, toplam 6, düşük efor) çalıştırabilir.",
    subagentTreeTitle: "{n} alt ajan",
    cliProvidersSection: "Resmi CLI Abonelikleri (Ek API Maliyeti Yok)",
    apiProvidersSection: "BYO API & Yerel Modeller (İsteğe Bağlı · Windows Kasası)",
    apiOptGroupCli: "CLI Abonelikleri (Dosya Yazma + MCP)",
    apiOptGroupByo: "BYO API & Yerel Modeller (Salt-Okunur Metin/Kod)",
    apiKeyLabel: "API Anahtarı (yalnızca Windows kasasında saklanır)",
    apiKeyPlaceholderNew: "API anahtarını yapıştır (ör. nvapi-... / sk-...)",
    apiKeyPlaceholderSaved: "Kasada kayıtlı · Değiştirmek için yenisini yaz",
    apiBaseUrlLabel: "Base URL (isteğe bağlı · özel port / vLLM)",
    apiKeySavedBadge: "Anahtar Kasada",
    apiKeyMissingBadge: "Anahtar Yok",
    apiLocalBadge: "Yerel Sunucu",
    apiSaveTest: "Kaydet & Test Et",
    apiClearKey: "Anahtarı Sil",
    apiSavedNotice: "Ayar kaydedildi ve bağlantı test ediliyor…",
    apiOnlyPermNotice:
      "Doğrudan API ve yerel HTTP modelleri salt-okunur metin/kod modunda çalışır. Dosya yazma ve MCP için CLI sağlayıcılarını (Codex, Antigravity, Claude Code) seç.",
    quotaRemaining: "Kalan kota",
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
    deleteChat: "Delete conversation",
    navChat: "Workspace chat",
    navAgents: "Agent management",
    navProviders: "Model providers",
    navMcp: "MCP Hub",
    navSkills: "Skills (SKILL.md)",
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
    cancelled: "Cancelled",
    skipped: "Skipped",
    cancelRun: "Stop running task",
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
    installCli: "Install CLI",
    updateCli: "Update CLI",
    installingCli: "Installing CLI… (this may take a moment)",
    updatingCli: "Updating CLI…",
    cliInstalled: "Installed",
    cliMissing: "Not installed",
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
    mcpHubTitle: "Centralized MCP Hub",
    mcpHubSection: "Studai Hub Servers (shared across all providers)",
    mcpDiscoveredSection: "Auto-Discovered CLI MCP Servers",
    mcpAdd: "Add MCP server",
    mcpEdit: "Edit MCP server",
    mcpName: "Server name",
    mcpNamePlaceholder: "e.g. blender, roblox, figma",
    mcpTransport: "Transport",
    mcpCommand: "Command",
    mcpCommandPlaceholder: "e.g. uvx or npx",
    mcpArgs: "Arguments (one per line)",
    mcpArgsPlaceholder: "e.g.\n-y\n@modelcontextprotocol/server-filesystem",
    mcpUrl: "MCP server URL",
    mcpUrlPlaceholder: "https://mcp.example.com/mcp",
    mcpImport: "Import to Hub",
    mcpImported: "In Hub",
    mcpNoneHub: "No Studai Hub MCP servers added yet.",
    mcpNoneDiscovered: "No MCP servers detected in installed CLIs.",
    mcpAssignLabel: "Assigned MCP servers for this agent",
    mcpAssignHint:
      "Select specific servers to restrict this agent strictly to those MCPs (saves quota & prevents tool bleed). Leave all unchecked to allow all MCPs on its provider.",
    mcpAssignEmpty: "No MCP servers available yet. Add one in MCP Hub from the sidebar.",
    mcpSourceHub: "Hub",
    skillsTitle: "Cross-Provider Skills Library (SKILL.md)",
    skillsStudaiSection: "Studai Skills (~/.studai/skills/)",
    skillsDiscoveredSection: "Project & CLI Skills (Auto-Discovered)",
    skillAdd: "New SKILL.md",
    skillEdit: "Edit SKILL.md",
    skillImportFile: "Import .md file",
    skillCopyToStudai: "Copy to Studai",
    skillIdLabel: "Skill ID (slug)",
    skillIdPlaceholder: "e.g. blender-mesh, roblox-rojo",
    skillNameLabel: "Name",
    skillNamePlaceholder: "e.g. Blender Mesh Builder",
    skillDescLabel: "Short description (trigger summary)",
    skillDescPlaceholder:
      "e.g. Clean manifold 3D mesh creation and .blend verification workflow",
    skillBodyLabel: "Instructions (SKILL.md Markdown)",
    skillBodyPlaceholder: "Write step-by-step instructions, checklists, and rules…",
    skillNoneStudai: "No Studai SKILL.md entries yet.",
    skillNoneDiscovered: "No project or CLI skills detected.",
    skillAssignLabel: "Assigned Skills (SKILL.md)",
    skillAssignHint:
      "Selected SKILL.md instructions load identically across Codex, Antigravity, and Claude Code with quota-friendly progressive disclosure.",
    skillAssignEmpty:
      "No skills yet. Create or import a SKILL.md from the Skills sidebar item.",
    skillTag: "Skill",
    pendingReviews: "Pending Isolated Changes (Worktree / Snapshot)",
    noPendingReviews: "No isolated agent changes waiting for review.",
    workspaceGitDiff: "Workspace Git Diff",
    approveAll: "Approve all",
    rollbackAll: "Rollback all",
    applyFile: "Apply",
    rollbackFile: "Rollback",
    overlapWarn: "Overlap",
    kindWorktree: "Git Worktree (Isolated)",
    kindSnapshot: "Snapshot (Backup)",
    showDiff: "Diff preview",
    permApproval: "Gate",
    requireApproval: "Require human approval before running (Approval Gate)",
    requireApprovalHint:
      "Shows the exact instruction, permissions, and workspace before starting this agent; CLI will not run until you click Approve.",
    approvalTitle: "Human approval required",
    approveAction: "Approve",
    denyAction: "Deny",
    receiptsTitle: "Execution Receipts (Audit Trail)",
    noReceiptsYet: "No specialist execution receipts recorded yet.",
    flowLogsTitle: "Task & Execution Log",
    decisionAuto: "Auto",
    decisionApproved: "Approved",
    decisionDenied: "Denied",
    secretsRedactedBadge: "Secrets auto-redacted",
    fallbackLabel: "Fallback provider (optional)",
    fallbackNone: "None (disabled · no silent switching)",
    fallbackHint:
      "Only switches to this backup provider on quota/rate-limit errors and logs the switch visibly in the activity feed.",
    failoverOrderLabel: "Main Orchestrator Failover Order",
    failoverOrderHint:
      "If the primary orchestrator hits a quota or rate limit, checked backup providers take over in order. Unchecked = disabled.",
    permFallback: "Fallback",
    permSubagents: "Subagents",
    canSpawnSubagents: "Can spawn subagents (Budgeted Subagent Tree)",
    canSpawnSubagentsHint:
      "Lets heavy specialists spawn up to 3 parallel read-only child subagents (max depth 2, total cap 6, low effort) under Rust limits.",
    subagentTreeTitle: "{n} subagents",
    cliProvidersSection: "Official CLI Subscriptions (Zero Extra API Cost)",
    apiProvidersSection: "BYO API Keys & Local Models (Opt-In · Windows Vault)",
    apiOptGroupCli: "CLI Subscriptions (File Write + MCP)",
    apiOptGroupByo: "BYO API & Local Models (Read-Only Text/Code)",
    apiKeyLabel: "API Key (stored exclusively in Windows Credential Manager)",
    apiKeyPlaceholderNew: "Paste API key (e.g. nvapi-... / sk-...)",
    apiKeyPlaceholderSaved: "Saved in Vault · Enter a new key to replace",
    apiBaseUrlLabel: "Base URL (optional · custom port / vLLM)",
    apiKeySavedBadge: "Key in Vault",
    apiKeyMissingBadge: "No Key",
    apiLocalBadge: "Local Server",
    apiSaveTest: "Save & Test",
    apiClearKey: "Clear Key",
    apiSavedNotice: "Saved securely to Windows Vault — testing connection…",
    apiOnlyPermNotice:
      "Direct API and local HTTP models run in read-only text/code mode. Choose an official CLI provider (Codex, Antigravity, Claude Code) for file edits & MCP.",
    quotaRemaining: "Remaining quota",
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
    ["mcp", t("navMcp"), "extension"],
    ["skills", t("navSkills"), "auto_stories"],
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

function isApiProvider(p) {
  return Array.isArray(S?.api_providers) && S.api_providers.includes(p);
}

function allProviders() {
  return [...(S?.providers || []), ...(S?.api_providers || [])];
}

function quotaBadge(provider) {
  const q = S?.provider_quotas?.[provider];
  if (
    !q ||
    !q.connected ||
    q.remaining_pct === null ||
    q.remaining_pct === undefined
  )
    return "";
  const pct = Number(q.remaining_pct);
  const cls = pct >= 50 ? "qOk" : pct >= 20 ? "qWarn" : "qLow";
  const tip =
    t("quotaRemaining") +
    ": %" +
    pct +
    (q.window_label ? " (" + q.window_label + ")" : "") +
    (q.reset_hint ? " · " + q.reset_hint : "");
  return (
    '<span class="quotaPill ' +
    cls +
    '" title="' +
    esc(tip) +
    '">' +
    pct +
    "%</span>"
  );
}

function permTags(a) {
  const tags = [];
  if (a.can_write) tags.push(t("permWrite"));
  if (a.allow_mcp) {
    const srvs = Array.isArray(a.mcp_servers) ? a.mcp_servers : [];
    if (srvs.length === 1 || srvs.length === 2) {
      tags.push(t("permMcp") + "(" + srvs.join(",") + ")");
    } else if (srvs.length > 2) {
      tags.push(t("permMcp") + "(" + srvs.length + ")");
    } else {
      tags.push(t("permMcp"));
    }
  }
  if (a.allow_network) tags.push(t("permNet"));
  if (a.require_approval) tags.push(t("permApproval"));
  if (a.can_spawn_subagents) tags.push(t("permSubagents"));
  if (a.fallback_provider)
    tags.push(t("permFallback") + "(" + a.fallback_provider + ")");
  const sks = Array.isArray(a.skills) ? a.skills : [];
  if (sks.length === 1) tags.push(t("skillTag") + "(" + sks[0] + ")");
  else if (sks.length > 1) tags.push(t("skillTag") + "(" + sks.length + ")");
  return tags.length ? " · " + tags.join("+") : "";
}

function allMcpNames() {
  const names = new Set(Object.keys(S?.mcp_hub || {}));
  for (const s of S?.discovered_mcp || []) names.add(s.name);
  return names;
}

function availableMcpForProvider(provider, selected = []) {
  const map = new Map();
  for (const [name, srv] of Object.entries(S?.mcp_hub || {})) {
    map.set(name, { ...srv, source: t("mcpSourceHub") });
  }
  for (const srv of S?.discovered_mcp || []) {
    if (srv.source === provider && !map.has(srv.name)) {
      map.set(srv.name, srv);
    }
  }
  for (const name of selected || []) {
    if (!map.has(name)) {
      map.set(name, { name, transport: "stdio", source: provider, enabled: true });
    }
  }
  return Array.from(map.values()).sort((a, b) => a.name.localeCompare(b.name));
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
    quotaBadge(main.provider) +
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

  const mcpCount = allMcpNames().size;
  const skillCount = (S.skills || []).length;
  const pendingCount = (S.pending_changes || []).length;
  $("nav").innerHTML = navItems()
    .map(([k, v, i]) => {
      let badge = "";
      if (k === "chat") badge = '<span class="navDot"></span>';
      else if (k === "agents")
        badge = '<span class="navBadge">' + agentEntries.length + "</span>";
      else if (k === "mcp" && mcpCount > 0)
        badge = '<span class="navBadge">' + mcpCount + "</span>";
      else if (k === "skills" && skillCount > 0)
        badge = '<span class="navBadge">' + skillCount + "</span>";
      else if (k === "diff" && pendingCount > 0)
        badge = '<span class="navBadge">' + pendingCount + "</span>";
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
    .map(([id, title]) => {
      const label =
        title === "Yeni sohbet" || title === "New conversation"
          ? t("newChat")
          : title;
      return (
        '<div class="chatRow' +
        (id === S.chat ? " active" : "") +
        '">' +
        button("history", label, "chat_bubble", id, "chatMain") +
        '<button type="button" class="chatDel" data-c="deleteChat" data-v="' +
        esc(id) +
        '" title="' +
        esc(t("deleteChat")) +
        '" aria-label="' +
        esc(t("deleteChat")) +
        '">' +
        ico("delete_outline") +
        "</button></div>"
      );
    })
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
      const traceKey = event[1].step_id || event[1].agent_id;
      currentTurn.trace.set(traceKey, event[1]);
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
    cancelled: t("cancelled"),
    skipped: t("skipped"),
  };
  const taskClass = {
    queued: "wait",
    running: "run",
    completed: "done",
    failed: "fail",
    cancelled: "fail",
    skipped: "wait",
  };
  const taskIcon = {
    queued: "schedule",
    running: "pending",
    completed: "check_circle",
    failed: "error",
    cancelled: "cancel",
    skipped: "fast_forward",
  };

  function traceBlock(entries) {
    if (!entries.size) return "";
    const providersUsed = new Set(
      Array.from(entries.values(), (v) => S.agents[v.agent_id]?.provider).filter(Boolean),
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
        const depth = Number(v.depth || 0);
        const stageName =
          depth > 0
            ? "↳ " + (v.subagent_role || v.step_id)
            : v.step_id && v.step_id !== v.agent_id
              ? v.role + " (" + v.step_id + ")"
              : v.role;
        const depBadge =
          depth > 0
            ? '<span class="depTag">D' + depth + "</span>"
            : Array.isArray(v.depends_on) && v.depends_on.length
              ? '<span class="depTag">← ' + esc(v.depends_on.join(", ")) + "</span>"
              : "";
        const detail = (prov ? prov + " · " : "") + v.instruction;
        const rowCls =
          depth >= 2
            ? "traceRow traceSub d2"
            : depth === 1
              ? "traceRow traceSub d1"
              : "traceRow";
        return (
          '<div class="' +
          rowCls +
          '">' +
          ico(taskIcon[v.status] || "schedule", cls) +
          "<b>" +
          esc(stageName) +
          "</b>" +
          depBadge +
          "<span>" +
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

  const approvals = Array.isArray(S.pending_approvals) ? S.pending_approvals : [];
  const approvalBar = $("#approvalBar");
  if (approvalBar) {
    approvalBar.classList.toggle("hidden", approvals.length === 0);
    approvalBar.innerHTML = approvals
      .map(
        (ap) =>
          '<div class="approvalCard"><div class="approvalHead"><div class="approvalTitle">' +
          ico("shield") +
          "<span>" +
          esc(t("approvalTitle")) +
          " · " +
          esc(ap.role) +
          '</span><span class="approvalMeta">' +
          esc(ap.provider + " · " + ap.model + " · " + ap.created_at) +
          '</span></div><div class="approvalBtns">' +
          button("approveGate", t("approveAction"), "check", ap.id, "primary") +
          button("denyGate", t("denyAction"), "close", ap.id, "danger") +
          '</div></div><div class="approvalPerms">' +
          (ap.permissions || [])
            .map((pm) => '<span class="permPill">' + esc(pm) + "</span>")
            .join("") +
          (ap.workspace
            ? '<span class="approvalWs ellipsis" title="' +
              esc(ap.workspace) +
              '">' +
              ico("folder") +
              " " +
              esc(basename(ap.workspace)) +
              "</span>"
            : "") +
          '</div><pre class="approvalPrompt">' +
          esc(ap.instruction || "") +
          "</pre></div>",
      )
      .join("");
  }

  $("#files").innerHTML = S.files
    .map((f, i) => button("detach", f + " ×", "attach_file", i))
    .join("");
  const sendBtn = $("#send");
  if (sendBtn) {
    const busy = Boolean(S.busy);
    sendBtn.disabled = false;
    sendBtn.classList.toggle("stopBtn", busy);
    sendBtn.innerHTML = ico(busy ? "stop" : "arrow_upward");
    sendBtn.title = busy ? t("cancelRun") : t("sendTitle");
    sendBtn.setAttribute("aria-label", busy ? t("cancelRun") : t("sendTitle"));
  }

  const rootTasks = tasks.filter((x) => !(Number(x[1].depth || 0) > 0));
  const runningWorkers = workers.filter(
    ([id]) =>
      rootTasks.filter((x) => x[1].agent_id === id).at(-1)?.[1]?.status ===
      "running",
  ).length;
  const idleWorkers =
    workers.filter(([, a]) => a.enabled && isConnected(a.provider)).length -
    runningWorkers;
  $("#activityMeta").textContent = t("activeIdle", {
    active: active ? runningWorkers + 1 : runningWorkers,
    idle: Math.max(0, idleWorkers),
  });

  function subTreeHtml(rootStepId) {
    if (!rootStepId) return "";
    const prefix = rootStepId + ".sub";
    const latest = new Map();
    for (const ev of tasks) {
      const v = ev[1];
      if (v.step_id && v.step_id.startsWith(prefix)) {
        latest.set(v.step_id, v);
      }
    }
    if (!latest.size) return "";
    const nodes = Array.from(latest.values());
    return (
      '<details class="subTree" open><summary>' +
      ico("account_tree") +
      "<span>" +
      esc(t("subagentTreeTitle", { n: nodes.length })) +
      "</span>" +
      ico("expand_more", "chev") +
      '</summary><div class="subTreeList">' +
      nodes
        .map((n) => {
          const d = Number(n.depth || 1);
          const cls = taskClass[n.status] || "wait";
          return (
            '<div class="subNode d' +
            Math.min(d, 2) +
            '">' +
            ico(taskIcon[n.status] || "schedule", cls) +
            '<div class="subNodeInfo"><div class="subNodeHead"><b class="ellipsis">' +
            esc(n.subagent_role || n.step_id) +
            '</b><span class="depTag">D' +
            d +
            '</span><small class="' +
            cls +
            '">' +
            esc(taskText[n.status] || n.status) +
            '</small></div><div class="subNodeDesc ellipsis">' +
            esc(n.instruction || "") +
            "</div></div></div>"
          );
        })
        .join("") +
      "</div></details>"
    );
  }

  function card(id, a) {
    const task = rootTasks.filter((x) => x[1].agent_id === id).at(-1)?.[1];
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
    const tree = !isMain && task?.step_id ? subTreeHtml(task.step_id) : "";
    return (
      '<div class="' +
      cardCls +
      '"><button type="button" data-c="edit" data-v="' +
      esc(id) +
      '"><div class="cardHead"><b class="dot" style="background:' +
      dotColor +
      '"></b><span class="cardTitle ellipsis">' +
      esc(a.role) +
      "</span>" +
      ((isMain || a.enabled) && isConnected(a.provider)
        ? quotaBadge(a.provider)
        : "") +
      '<span class="tag ' +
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
      "</button>" +
      tree +
      "</div>"
    );
  }

  const activeWorkers = [],
    idleWorkersList = [];
  for (const [id, a] of workers) {
    const task = rootTasks.filter((x) => x[1].agent_id === id).at(-1)?.[1];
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
      "</span>" +
      (a.enabled && connected ? quotaBadge(a.provider) : "") +
      '</span><span class="cardMeta ellipsis">' +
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
  const receipts = Array.isArray(S.receipts) ? S.receipts : [];
  const decLabel = (d) =>
    d === "approved"
      ? t("decisionApproved")
      : d === "denied"
        ? t("decisionDenied")
        : t("decisionAuto");
  const stLabel = (s) =>
    s === "completed"
      ? t("completed")
      : s === "cancelled"
        ? t("cancelled")
        : s === "denied"
          ? t("decisionDenied")
          : t("failed");
  const receiptCards = receipts.length
    ? receipts
        .map(
          (r) =>
            '<div class="card receiptCard"><div class="receiptHead"><div><b>' +
            esc(r.role) +
            '</b> <span class="receiptMeta">' +
            esc(r.provider + " · " + r.model) +
            '</span></div><div class="receiptBadges"><span class="receiptBadge dec-' +
            esc(r.decision) +
            '">' +
            esc(decLabel(r.decision)) +
            '</span><span class="receiptBadge st-' +
            esc(r.status) +
            '">' +
            esc(stLabel(r.status)) +
            '</span><small>' +
            esc(r.stamp) +
            '</small></div></div><div class="receiptPerms">' +
            String(r.permissions || "")
              .split(",")
              .filter(Boolean)
              .map((pm) => '<span class="permPill">' + esc(pm) + "</span>")
              .join("") +
            '</div><div class="receiptText"><strong>Prompt:</strong> ' +
            esc(r.instruction) +
            '</div><div class="receiptSummary">' +
            esc(r.summary) +
            "</div></div>",
        )
        .join("")
    : '<div class="catalogEmpty">' + esc(t("noReceiptsYet")) + "</div>";

  modal(
    t("navWorkflow"),
    '<div class="dialogList">' +
      '<div class="sectionHead"><span>' +
      esc(t("receiptsTitle")) +
      '</span><span class="redactBadge">' +
      ico("verified_user") +
      " " +
      esc(t("secretsRedactedBadge")) +
      "</span></div>" +
      receiptCards +
      '<div class="sectionHead" style="margin-top:8px"><span>' +
      esc(t("flowLogsTitle")) +
      "</span></div>" +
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
      '<optgroup label="' +
      esc(t("apiOptGroupCli")) +
      '">' +
      S.providers.map((p) => "<option>" + esc(p) + "</option>").join("") +
      "</optgroup>" +
      ((S.api_providers || []).length
        ? '<optgroup label="' +
          esc(t("apiOptGroupByo")) +
          '">' +
          S.api_providers.map((p) => "<option>" + esc(p) + "</option>").join("") +
          "</optgroup>"
        : "") +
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
          '<div id="skillPicker" class="mcpPicker" style="margin-left:0"></div>' +
          '<div class="permGroup">' +
          '<div id="apiPermNotice" class="apiOnlyNotice hidden">' +
          esc(t("apiOnlyPermNotice")) +
          "</div>" +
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
          '<div id="mcpPicker" class="mcpPicker hidden"></div>' +
          '<label class="checkRow"><input id="allowNetwork" type="checkbox"> ' +
          esc(t("canUseNet")) +
          "</label>" +
          '<div class="checkHint">' +
          esc(t("canUseNetHint")) +
          "</div>" +
          '<label class="checkRow"><input id="requireApproval" type="checkbox"> ' +
          esc(t("requireApproval")) +
          "</label>" +
          '<div class="checkHint">' +
          esc(t("requireApprovalHint")) +
          "</div>" +
          '<label class="checkRow"><input id="canSpawnSubagents" type="checkbox"> ' +
          esc(t("canSpawnSubagents")) +
          "</label>" +
          '<div class="checkHint">' +
          esc(t("canSpawnSubagentsHint")) +
          "</div>" +
          "</div>" +
          '<div class="field"><label for="fallbackProvider">' +
          esc(t("fallbackLabel")) +
          '</label><div class="selectWrap"><select id="fallbackProvider"></select>' +
          ico("expand_more") +
          '</div><div class="checkHint" style="margin:4px 0 0">' +
          esc(t("fallbackHint")) +
          "</div></div>"
        : '<div id="failoverPicker" class="mcpPicker" style="margin-left:0"></div>') +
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
  if ($("#requireApproval"))
    $("#requireApproval").checked = Boolean(a.require_approval);
  if ($("#canSpawnSubagents"))
    $("#canSpawnSubagents").checked = Boolean(a.can_spawn_subagents);
  syncModelControls();

  const selectedMcpSet = new Set(Array.isArray(a.mcp_servers) ? a.mcp_servers : []);
  function renderMcpPicker() {
    const box = $("#mcpPicker"),
      allowEl = $("#allowMcp");
    if (!box || !allowEl) return;
    box.classList.toggle("hidden", !allowEl.checked);
    if (!allowEl.checked) return;
    const list = availableMcpForProvider(providerSelect.value, Array.from(selectedMcpSet));
    box.innerHTML =
      '<div class="mcpPickerHead">' +
      esc(t("mcpAssignLabel")) +
      '</div><div class="checkHint" style="margin:0">' +
      esc(t("mcpAssignHint")) +
      "</div>" +
      (list.length
        ? '<div class="mcpChoiceList">' +
          list
            .map(
              (srv) =>
                '<label class="mcpChoiceRow"><input type="checkbox" class="mcpChoice" value="' +
                esc(srv.name) +
                '"' +
                (selectedMcpSet.has(srv.name) ? " checked" : "") +
                '><span class="ellipsis">' +
                esc(srv.name) +
                '</span><span class="mcpSourceTag">' +
                esc(srv.source) +
                "</span></label>",
            )
            .join("") +
          "</div>"
        : '<div class="checkHint" style="margin:0">' +
          esc(t("mcpAssignEmpty")) +
          "</div>");
    box.querySelectorAll(".mcpChoice").forEach((cb) => {
      cb.onchange = () => {
        if (cb.checked) selectedMcpSet.add(cb.value);
        else selectedMcpSet.delete(cb.value);
      };
    });
  }
  if ($("#allowMcp")) {
    $("#allowMcp").onchange = renderMcpPicker;
    renderMcpPicker();
  }

  const skillBox = $("#skillPicker");
  if (skillBox) {
    const selectedSkillSet = new Set(Array.isArray(a.skills) ? a.skills : []);
    const catalogMap = new Map();
    for (const sk of S?.skills || []) catalogMap.set(sk.id, sk);
    for (const sid of selectedSkillSet) {
      if (!catalogMap.has(sid)) {
        catalogMap.set(sid, { id: sid, name: sid, description: "", source: "studai" });
      }
    }
    const allSkills = Array.from(catalogMap.values()).sort((x, y) =>
      x.id.localeCompare(y.id),
    );
    skillBox.innerHTML =
      '<div class="mcpPickerHead">' +
      esc(t("skillAssignLabel")) +
      '</div><div class="checkHint" style="margin:0">' +
      esc(t("skillAssignHint")) +
      "</div>" +
      (allSkills.length
        ? '<div class="mcpChoiceList">' +
          allSkills
            .map(
              (sk) =>
                '<label class="mcpChoiceRow" title="' +
                esc(sk.description || sk.name) +
                '"><input type="checkbox" class="skillChoice" value="' +
                esc(sk.id) +
                '"' +
                (selectedSkillSet.has(sk.id) ? " checked" : "") +
                '><span class="ellipsis">' +
                esc(sk.name) +
                '</span><span class="mcpSourceTag">' +
                esc(sk.source) +
                "</span></label>",
            )
            .join("") +
          "</div>"
        : '<div class="checkHint" style="margin:0">' +
          esc(t("skillAssignEmpty")) +
          "</div>");
  }

  function syncApiPermissions() {
    const apiOnly = isApiProvider(providerSelect.value);
    const notice = $("#apiPermNotice");
    if (notice) notice.classList.toggle("hidden", !apiOnly);
    for (const sel of ["#canWrite", "#allowMcp", "#allowNetwork"]) {
      const cb = $(sel);
      if (!cb) continue;
      if (apiOnly) cb.checked = false;
      cb.disabled = apiOnly;
      cb.closest("label")?.classList.toggle("isDisabled", apiOnly);
    }
    if (apiOnly && $("#mcpPicker")) $("#mcpPicker").classList.add("hidden");
  }

  let selectedFallback = a.fallback_provider || "";
  const selectedFailoverSet = new Set(
    Array.isArray(a.failover_order) ? a.failover_order : [],
  );
  function renderFailoverControls() {
    const primary = providerSelect.value;
    const others = allProviders().filter((p) => p !== primary);
    const fbSel = $("#fallbackProvider");
    if (fbSel) {
      if (selectedFallback === primary) selectedFallback = "";
      fbSel.innerHTML =
        '<option value="">' +
        esc(t("fallbackNone")) +
        "</option>" +
        others
          .map((p) => '<option value="' + esc(p) + '">' + esc(p) + "</option>")
          .join("");
      fbSel.value = selectedFallback;
      fbSel.onchange = () => {
        selectedFallback = fbSel.value;
      };
    }
    const foBox = $("#failoverPicker");
    if (foBox) {
      const ordered = [
        ...(Array.isArray(a.failover_order) ? a.failover_order : []).filter(
          (p) => others.includes(p),
        ),
        ...others.filter((p) => !(a.failover_order || []).includes(p)),
      ];
      foBox.innerHTML =
        '<div class="mcpPickerHead">' +
        esc(t("failoverOrderLabel")) +
        '</div><div class="checkHint" style="margin:0">' +
        esc(t("failoverOrderHint")) +
        '</div><div class="mcpChoiceList">' +
        ordered
          .map(
            (p) =>
              '<label class="mcpChoiceRow"><input type="checkbox" class="failoverChoice" value="' +
              esc(p) +
              '"' +
              (selectedFailoverSet.has(p) ? " checked" : "") +
              '><span class="ellipsis">' +
              esc(p) +
              "</span>" +
              quotaBadge(p) +
              "</label>",
          )
          .join("") +
        "</div>";
      foBox.querySelectorAll(".failoverChoice").forEach((cb) => {
        cb.onchange = () => {
          if (cb.checked) selectedFailoverSet.add(cb.value);
          else selectedFailoverSet.delete(cb.value);
        };
      });
    }
  }
  renderFailoverControls();
  syncApiPermissions();

  providerSelect.onchange = () => {
    modelInput.value = "";
    syncModelControls();
    setCatalogOpen(false);
    syncApiPermissions();
    renderMcpPicker();
    renderFailoverControls();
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

function mcpHub() {
  const hubEntries = Object.values(S?.mcp_hub || {});
  const hubNames = new Set(hubEntries.map((s) => s.name));
  const discovered = S?.discovered_mcp || [];
  const cmdSummary = (srv) =>
    srv.transport === "http"
      ? srv.url
      : [srv.command, ...(srv.args || [])].filter(Boolean).join(" ");

  modal(
    t("mcpHubTitle"),
    '<div class="mcpSectionTitle">' +
      esc(t("mcpHubSection")) +
      '</div><div class="dialogList">' +
      (hubEntries.length
        ? hubEntries
            .map(
              (srv) =>
                '<div class="mcpRowCard"><div class="mcpRowInfo"><div class="mcpRowHead"><b>' +
                esc(srv.name) +
                '</b><span class="mcpSourceTag">' +
                esc(srv.transport) +
                '</span></div><span class="mcpRowCmd ellipsis">' +
                esc(cmdSummary(srv)) +
                '</span></div><div class="mcpRowActions">' +
                button("editMcp", "", "edit", srv.name, "secondaryBtn") +
                button("deleteMcp", "", "delete", srv.name, "danger") +
                "</div></div>",
            )
            .join("")
        : '<div class="catalogEmpty">' + esc(t("mcpNoneHub")) + "</div>") +
      '</div><div class="mcpSectionTitle">' +
      esc(t("mcpDiscoveredSection")) +
      '</div><div class="dialogList">' +
      (discovered.length
        ? discovered
            .map((srv, idx) => {
              const inHub = hubNames.has(srv.name);
              return (
                '<div class="mcpRowCard"><div class="mcpRowInfo"><div class="mcpRowHead"><b>' +
                esc(srv.name) +
                '</b><span class="mcpSourceTag">' +
                esc(srv.source + " · " + srv.transport) +
                '</span></div><span class="mcpRowCmd ellipsis">' +
                esc(cmdSummary(srv)) +
                '</span></div><div class="mcpRowActions">' +
                (inHub
                  ? '<span class="mcpSourceTag">' + esc(t("mcpImported")) + "</span>"
                  : button("importMcp", t("mcpImport"), "download", String(idx), "secondaryBtn")) +
                "</div></div>"
              );
            })
            .join("")
        : '<div class="catalogEmpty">' + esc(t("mcpNoneDiscovered")) + "</div>") +
      '</div><div class="actions">' +
      button("addMcp", t("mcpAdd"), "add", "", "primary") +
      button("refreshMcp", t("refresh"), "refresh", "", "secondaryBtn") +
      "</div>",
  );
  dialog.dataset.live = "mcp";
}

function editMcpForm(name = "") {
  const existing = (name && S?.mcp_hub?.[name]) || {
    name: "",
    transport: "stdio",
    command: "",
    args: [],
    url: "",
    enabled: true,
  };
  modal(
    name ? t("mcpEdit") : t("mcpAdd"),
    '<div class="field"><label for="mcpName">' +
      esc(t("mcpName")) +
      '</label><input id="mcpName" placeholder="' +
      esc(t("mcpNamePlaceholder")) +
      '"' +
      (name ? " readonly" : "") +
      "></div>" +
      '<div class="field"><label for="mcpTransport">' +
      esc(t("mcpTransport")) +
      '</label><select id="mcpTransport"><option value="stdio">stdio</option><option value="http">http</option></select></div>' +
      '<div id="mcpStdioFields"><div class="field"><label for="mcpCommand">' +
      esc(t("mcpCommand")) +
      '</label><input id="mcpCommand" placeholder="' +
      esc(t("mcpCommandPlaceholder")) +
      '"></div><div class="field"><label for="mcpArgs">' +
      esc(t("mcpArgs")) +
      '</label><textarea id="mcpArgs" rows="2" placeholder="' +
      esc(t("mcpArgsPlaceholder")) +
      '"></textarea></div></div>' +
      '<div id="mcpHttpFields" class="hidden"><div class="field"><label for="mcpUrl">' +
      esc(t("mcpUrl")) +
      '</label><input id="mcpUrl" placeholder="' +
      esc(t("mcpUrlPlaceholder")) +
      '"></div></div>' +
      '<div class="actions">' +
      button("saveMcp", t("save"), "check", "", "primary") +
      button("mcp", t("navMcp"), "arrow_back", "", "secondaryBtn") +
      "</div>",
  );
  $("#mcpName").value = existing.name || "";
  $("#mcpTransport").value = existing.transport === "http" ? "http" : "stdio";
  $("#mcpCommand").value = existing.command || "";
  $("#mcpArgs").value = (existing.args || []).join("\n");
  $("#mcpUrl").value = existing.url || "";
  const syncTransport = () => {
    const isHttp = $("#mcpTransport").value === "http";
    $("#mcpStdioFields").classList.toggle("hidden", isHttp);
    $("#mcpHttpFields").classList.toggle("hidden", !isHttp);
  };
  $("#mcpTransport").onchange = syncTransport;
  syncTransport();
}

function skillsHub() {
  const all = S?.skills || [];
  const studaiSkills = all.filter((s) => s.editable);
  const discoveredSkills = all.filter((s) => !s.editable);
  const studaiIds = new Set(studaiSkills.map((s) => s.id));

  modal(
    t("skillsTitle"),
    '<div class="mcpSectionTitle">' +
      esc(t("skillsStudaiSection")) +
      '</div><div class="dialogList">' +
      (studaiSkills.length
        ? studaiSkills
            .map(
              (sk) =>
                '<div class="mcpRowCard"><div class="mcpRowInfo"><div class="mcpRowHead"><b>' +
                esc(sk.name) +
                '</b><span class="mcpSourceTag">' +
                esc(sk.id) +
                '</span></div><span class="mcpRowCmd ellipsis">' +
                esc(sk.description || sk.path) +
                '</span></div><div class="mcpRowActions">' +
                button("editSkill", "", "edit", sk.id, "secondaryBtn") +
                button("deleteSkill", "", "delete", sk.id, "danger") +
                "</div></div>",
            )
            .join("")
        : '<div class="catalogEmpty">' + esc(t("skillNoneStudai")) + "</div>") +
      '</div><div class="mcpSectionTitle">' +
      esc(t("skillsDiscoveredSection")) +
      '</div><div class="dialogList">' +
      (discoveredSkills.length
        ? discoveredSkills
            .map((sk) => {
              const copied = studaiIds.has(sk.id);
              return (
                '<div class="mcpRowCard"><div class="mcpRowInfo"><div class="mcpRowHead"><b>' +
                esc(sk.name) +
                '</b><span class="mcpSourceTag">' +
                esc(sk.source) +
                '</span></div><span class="mcpRowCmd ellipsis">' +
                esc(sk.description || sk.path) +
                '</span></div><div class="mcpRowActions">' +
                (copied
                  ? '<span class="mcpSourceTag">' + esc(t("mcpImported")) + "</span>"
                  : button("copySkill", t("skillCopyToStudai"), "download", sk.id, "secondaryBtn")) +
                "</div></div>"
              );
            })
            .join("")
        : '<div class="catalogEmpty">' + esc(t("skillNoneDiscovered")) + "</div>") +
      '</div><div class="actions">' +
      button("addSkill", t("skillAdd"), "add", "", "primary") +
      button("importSkillFile", t("skillImportFile"), "upload_file", "", "secondaryBtn") +
      button("refreshSkills", t("refresh"), "refresh", "", "secondaryBtn") +
      "</div>",
  );
  dialog.dataset.live = "skills";
}

function editSkillForm(id = "") {
  const existing = (id && (S?.skills || []).find((s) => s.id === id)) || {
    id: "",
    name: "",
    description: "",
    body: "",
  };
  modal(
    id ? t("skillEdit") : t("skillAdd"),
    '<div class="field"><label for="skillId">' +
      esc(t("skillIdLabel")) +
      '</label><input id="skillId" placeholder="' +
      esc(t("skillIdPlaceholder")) +
      '"' +
      (id ? " readonly" : "") +
      "></div>" +
      '<div class="field"><label for="skillName">' +
      esc(t("skillNameLabel")) +
      '</label><input id="skillName" placeholder="' +
      esc(t("skillNamePlaceholder")) +
      '"></div>' +
      '<div class="field"><label for="skillDesc">' +
      esc(t("skillDescLabel")) +
      '</label><input id="skillDesc" placeholder="' +
      esc(t("skillDescPlaceholder")) +
      '"></div>' +
      '<div class="field"><label for="skillBody">' +
      esc(t("skillBodyLabel")) +
      '</label><textarea id="skillBody" rows="8" placeholder="' +
      esc(t("skillBodyPlaceholder")) +
      '"></textarea></div>' +
      '<div class="actions">' +
      button("saveSkill", t("save"), "check", "", "primary") +
      button("skills", t("navSkills"), "arrow_back", "", "secondaryBtn") +
      "</div>",
  );
  $("#skillId").value = existing.id || "";
  $("#skillName").value = existing.name || "";
  $("#skillDesc").value = existing.description || "";
  $("#skillBody").value = existing.body || "";
}

function diffReview() {
  const pending = S?.pending_changes || [];
  const overlaps = new Set(S?.overlapping_files || []);
  const statusLetter = { added: "A", modified: "M", deleted: "D" };

  const pendingHtml = pending.length
    ? pending
        .map((ch) => {
          const kindBadge =
            ch.kind === "worktree" ? t("kindWorktree") : t("kindSnapshot");
          const filesHtml = (ch.files || [])
            .map((f) => {
              const pair = JSON.stringify({ id: ch.id, file: f.path });
              const badgeCls = statusLetter[f.status] ? f.status : "modified";
              const overlapTag = overlaps.has(f.path)
                ? '<span class="fileBadge conflict">' + esc(t("overlapWarn")) + "</span>"
                : "";
              return (
                '<div class="changeFileRow"><span class="fileBadge ' +
                badgeCls +
                '">' +
                esc(statusLetter[f.status] || "M") +
                '</span><span class="mcpRowCmd ellipsis" style="flex:1">' +
                esc(f.path) +
                "</span>" +
                overlapTag +
                button("applyFile", t("applyFile"), "check", pair, "secondaryBtn") +
                button("rollbackFile", t("rollbackFile"), "undo", pair, "danger") +
                "</div>"
              );
            })
            .join("");
          return (
            '<div class="changeCard"><div class="row"><div class="mcpRowHead"><b>' +
            esc(ch.role) +
            '</b><span class="mcpSourceTag">' +
            esc(kindBadge + " · " + basename(ch.project_dir)) +
            '</span></div><div class="mcpRowActions">' +
            button("applyChange", t("approveAll"), "check", ch.id, "primary") +
            button("rollbackChange", t("rollbackAll"), "undo", ch.id, "danger") +
            "</div></div><div>" +
            filesHtml +
            "</div>" +
            (ch.diff
              ? '<details class="changeDiffBox"><summary class="mcpRowCmd" style="cursor:pointer">' +
                esc(t("showDiff")) +
                "</summary><pre>" +
                esc(ch.diff) +
                "</pre></details>"
              : "") +
            "</div>"
          );
        })
        .join("")
    : '<div class="catalogEmpty">' + esc(t("noPendingReviews")) + "</div>";

  modal(
    t("navDiff"),
    '<div class="mcpSectionTitle">' +
      esc(t("pendingReviews")) +
      '</div><div class="dialogList">' +
      pendingHtml +
      '</div><div class="mcpSectionTitle">' +
      esc(t("workspaceGitDiff")) +
      '</div><pre id="diff">' +
      esc(t("querying")) +
      "</pre>",
  );
  dialog.dataset.live = "diff";

  const node = $("#diff");
  job("diff", project())
    .then((res) => {
      if ($("#diff") === node) node.textContent = res;
    })
    .catch((e) => {
      if ($("#diff") === node) node.textContent = e.message;
    });
}

function quotas() {
  const installedMap = S?.provider_installed || {};
  const apiProviders = S?.api_providers || [];
  const apiSpecs = S?.api_provider_specs || {};
  const apiEndpoints = S?.api_endpoints || {};
  const apiKeys = S?.api_key_saved || {};

  const cliHtml = S.providers
    .map((p, i) => {
      const installed = installedMap[p] !== false;
      const q = S?.provider_quotas?.[p];
      const pct =
        q && q.remaining_pct !== null && q.remaining_pct !== undefined
          ? Number(q.remaining_pct)
          : null;
      const barCls =
        pct === null ? "" : pct >= 50 ? "qOk" : pct >= 20 ? "qWarn" : "qLow";
      return (
        '<section class="card providerCard"><div class="row"><div class="mcpRowHead"><b>' +
        esc(p) +
        '</b><span class="mcpSourceTag">' +
        esc(installed ? t("cliInstalled") : t("cliMissing")) +
        "</span>" +
        quotaBadge(p) +
        '</div><div class="mcpRowActions">' +
        (installed
          ? button("cliUpdate", t("updateCli"), "system_update_alt", p, "secondaryBtn") +
            button("login", t("openLogin"), "login", p, "secondaryBtn")
          : button("cliInstall", t("installCli"), "download", p, "primary")) +
        "</div></div>" +
        (pct !== null
          ? '<div class="quotaMeter"><div class="quotaMeterFill ' +
            barCls +
            '" style="width:' +
            pct +
            '%"></div></div>'
          : "") +
        '<pre id="q' +
        i +
        '">' +
        esc(t("querying")) +
        "</pre></section>"
      );
    })
    .join("");

  const apiHtml = apiProviders
    .map((p, i) => {
      const spec = apiSpecs[p] || {};
      const saved = Boolean(apiKeys[p]);
      const baseVal = apiEndpoints[p] || "";
      const badgeText = spec.is_local
        ? t("apiLocalBadge")
        : saved
          ? t("apiKeySavedBadge")
          : t("apiKeyMissingBadge");
      const badgeCls =
        spec.is_local || saved ? "mcpSourceTag vaultOk" : "mcpSourceTag";
      return (
        '<section class="card providerCard"><div class="row"><div class="mcpRowHead"><b>' +
        esc(p) +
        '</b><span class="' +
        badgeCls +
        '">' +
        esc(badgeText) +
        '</span></div><div class="mcpRowActions">' +
        button("saveApiConfig", t("apiSaveTest"), "check", String(i), "primary") +
        (!spec.is_local && saved
          ? button("deleteApiKey", t("apiClearKey"), "delete", p, "danger")
          : "") +
        '</div></div><div class="apiConfigGrid">' +
        (!spec.is_local
          ? '<div class="field"><label for="apiKey' +
            i +
            '">' +
            esc(t("apiKeyLabel")) +
            '</label><input id="apiKey' +
            i +
            '" type="password" autocomplete="off" spellcheck="false" placeholder="' +
            esc(saved ? t("apiKeyPlaceholderSaved") : t("apiKeyPlaceholderNew")) +
            '"></div>'
          : "") +
        '<div class="field"><label for="apiUrl' +
        i +
        '">' +
        esc(t("apiBaseUrlLabel")) +
        '</label><input id="apiUrl' +
        i +
        '" autocomplete="off" spellcheck="false" value="' +
        esc(baseVal) +
        '" placeholder="' +
        esc(spec.default_base_url || "") +
        '"></div></div><pre id="aq' +
        i +
        '">' +
        esc(
          spec.requires_key && !saved
            ? t("apiKeyMissingBadge") + " · " + (spec.default_base_url || "")
            : t("querying"),
        ) +
        "</pre></section>"
      );
    })
    .join("");

  modal(
    t("navProviders"),
    '<div class="mcpSectionTitle">' +
      esc(t("cliProvidersSection")) +
      "</div>" +
      cliHtml +
      '<div class="mcpSectionTitle">' +
      esc(t("apiProvidersSection")) +
      "</div>" +
      apiHtml +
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
  apiProviders.forEach(async (p, i) => {
    const spec = apiSpecs[p] || {};
    if (spec.requires_key && !apiKeys[p]) return;
    const node = $("#aq" + i);
    if (!node) return;
    try {
      const res = await job("quota", p);
      if ($("#aq" + i) === node) node.textContent = res;
    } catch (e) {
      if ($("#aq" + i) === node) node.textContent = e.message;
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
    case "deleteChat":
      await rpc("delete_chat", val);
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
        mcp_servers: Array.from(
          document.querySelectorAll("#mcpPicker .mcpChoice:checked"),
          (el) => el.value,
        ),
        skills: Array.from(
          document.querySelectorAll("#skillPicker .skillChoice:checked"),
          (el) => el.value,
        ),
        allow_network: $("#allowNetwork")?.checked ?? false,
        require_approval: $("#requireApproval")?.checked ?? false,
        can_spawn_subagents: $("#canSpawnSubagents")?.checked ?? false,
        fallback_provider: $("#fallbackProvider")?.value ?? "",
        failover_order: Array.from(
          document.querySelectorAll("#failoverPicker .failoverChoice:checked"),
          (el) => el.value,
        ),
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
    case "mcp":
      mcpHub();
      break;
    case "addMcp":
      editMcpForm("");
      break;
    case "editMcp":
      editMcpForm(val);
      break;
    case "saveMcp":
      {
        const rawArgs = ($("#mcpArgs")?.value || "").trim();
        const args = rawArgs
          ? rawArgs
              .split(/\r?\n/)
              .map((line) => line.trim())
              .filter(Boolean)
          : [];
        await rpc("save_mcp", {
          name: $("#mcpName").value,
          transport: $("#mcpTransport").value,
          command: $("#mcpCommand").value,
          args,
          url: $("#mcpUrl").value,
          enabled: true,
        });
        await render();
        mcpHub();
      }
      break;
    case "deleteMcp":
      await rpc("delete_mcp", val);
      await render();
      mcpHub();
      break;
    case "importMcp":
      {
        const srv = (S?.discovered_mcp || [])[Number(val)];
        if (srv) {
          await rpc("save_mcp", {
            name: srv.name,
            transport: srv.transport,
            command: srv.command,
            args: srv.args || [],
            url: srv.url || "",
            enabled: true,
          });
          await render();
          mcpHub();
        }
      }
      break;
    case "refreshMcp":
      await rpc("refresh_mcp");
      break;
    case "skills":
      skillsHub();
      break;
    case "addSkill":
      editSkillForm("");
      break;
    case "editSkill":
      editSkillForm(val);
      break;
    case "saveSkill":
      await rpc("save_skill", {
        id: $("#skillId").value,
        name: $("#skillName").value,
        description: $("#skillDesc").value,
        body: $("#skillBody").value,
      });
      await render();
      skillsHub();
      break;
    case "deleteSkill":
      await rpc("delete_skill", val);
      await render();
      skillsHub();
      break;
    case "importSkillFile":
      await rpc("import_skill_file");
      await render();
      skillsHub();
      break;
    case "copySkill":
      {
        const sk = (S?.skills || []).find((s) => s.id === val);
        if (sk) {
          await rpc("save_skill", {
            id: sk.id,
            name: sk.name,
            description: sk.description,
            body: sk.body,
          });
          await render();
          skillsHub();
        }
      }
      break;
    case "refreshSkills":
      await rpc("refresh_skills");
      break;
    case "login":
      await rpc("login", val);
      break;
    case "saveApiConfig":
      {
        const idx = Number(val);
        const provider = (S?.api_providers || [])[idx];
        if (!provider) break;
        const keyInput = $("#apiKey" + idx);
        const urlInput = $("#apiUrl" + idx);
        const statusNode = $("#aq" + idx);
        await rpc("save_api_config", {
          provider,
          api_key: keyInput ? keyInput.value : "",
          base_url: urlInput ? urlInput.value : "",
        });
        if (keyInput) keyInput.value = "";
        if (statusNode) statusNode.textContent = t("apiSavedNotice");
        await render();
        quotas();
      }
      break;
    case "deleteApiKey":
      await rpc("delete_api_key", val);
      await render();
      quotas();
      break;
    case "cliInstall":
    case "cliUpdate":
      {
        const mode = cmd === "cliInstall" ? "install" : "update";
        const idx = (S?.providers || []).indexOf(val);
        const node = idx >= 0 ? $("#q" + idx) : null;
        if (node) {
          node.textContent =
            mode === "install" ? t("installingCli") : t("updatingCli");
        }
        try {
          const out = await job("cli_manage", { provider: val, mode });
          await render();
          if (idx >= 0 && $("#q" + idx) === node) {
            node.textContent = out;
          }
          if (mode === "install") quotas();
        } catch (e) {
          if (idx >= 0 && $("#q" + idx) === node) {
            node.textContent = e.message;
          } else {
            tell(e.message);
          }
        }
      }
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
      diffReview();
      break;
    case "applyChange":
      await rpc("apply_change", { id: val, file: null });
      await render();
      diffReview();
      break;
    case "rollbackChange":
      await rpc("rollback_change", { id: val, file: null });
      await render();
      diffReview();
      break;
    case "applyFile":
      {
        const p = JSON.parse(val);
        await rpc("apply_change", p);
        await render();
        diffReview();
      }
      break;
    case "rollbackFile":
      {
        const p = JSON.parse(val);
        await rpc("rollback_change", p);
        await render();
        diffReview();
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
    case "cancel":
      await rpc("cancel");
      break;
    case "approveGate":
      await rpc("approve", val);
      break;
    case "denyGate":
      await rpc("deny", val);
      break;
    case "send":
      {
        if (S?.busy) {
          await rpc("cancel");
          break;
        }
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
    render()
      .then(() => {
        if (isModalOpen() && dialog.dataset.live === "mcp") mcpHub();
        if (isModalOpen() && dialog.dataset.live === "skills") skillsHub();
        if (isModalOpen() && dialog.dataset.live === "diff") diffReview();
      })
      .catch((e) => tell(e.message));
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
