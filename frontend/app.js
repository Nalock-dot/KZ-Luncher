const state = {
  settings: {},
  systemInfo: {},
  jvmPresets: {},
  accounts: [],
  activeAccount: null,
  instances: [],
  mcVersions: [],
  servers: [],
  news: [],
  kzNews: [],
  kzVersion: "",
  newsReady: new Set(),
  modNews: [],
  ytVideos: [],
  newsTab: "k4zoku",
  carouselIdx: 0,
  screenshots: [],
  filteredScreenshots: [],
  lightboxIdx: -1,
  skins: [],
  activeSkin: null,
  cosmetics: { catalog: [], equipped: {}, color: "#22c55e", presets: [] },
  profile: { display_name: "", status: "online", custom_status: "/K4ZOKU", guild_tag: "K4ZK", bio: "", banner_color: "#2b3144", avatar_data_url: "", banner_data_url: "" },
  skinsMode: "wardrobe",
  lockerCategory: "all",
  lockerOnlyEquipped: false,
  currentAccountSkinUrl: "",
  currentAccountVariant: "classic",
  previewSkinId: "",
  skinsSort: "recent",
  homeSkinMode: "3d",
  w3dBgIndex: 1,
  modrinthType: "mod",
  selectedAccent: "#22c55e",
  selectedIcon: "cube",
  editAccent: "#22c55e",
  editIcon: "cube",
  selectedTurboProfile: "balanced",
  isLaunching: false,
  isGameRunning: false,
  playTimerId: null,
  playSeconds: 0,
  liveRamMb: 0,
  managedInstanceId: "",
  instancesView: "grid",
  instancesGroupFilter: "all",
  detailMainTab: "content",
  detailContentTab: "mods",
  detailModsCache: [],
  detailShotsCache: [],
  allLogs: [],
  currentLightboxPath: "",
};

let homeSkin3D = null;
let wardrobeSkin3D = null;

/* ==================== BUILT-IN INSTANCE VECTOR LOGOS ==================== */
const INSTANCE_ICONS = {
  cube: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><path d="M12 2 3 7v10l9 5 9-5V7l-9-5Z"/><path d="M3 7l9 5 9-5"/><path d="M12 12v10"/></svg>`,
  sword: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><path d="M14.5 17.5 3 6V3h3l11.5 11.5"/><path d="m13 19 6-6"/><path d="m16 16 4 4"/><path d="m19 21 2-2"/></svg>`,
  pickaxe: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><path d="M14 4c3 1 5 3 6 6"/><path d="M14 4 4 14l6 6L20 10"/><path d="m2 22 7-7"/></svg>`,
  bolt: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/></svg>`,
  diamond: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><polygon points="6 3 18 3 22 9 12 21 2 9 6 3"/><path d="M2 9h20"/><path d="M12 21 8 9l4-6 4 6-4 12Z"/></svg>`,
  crown: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><path d="m2 7 4 11h12l4-11-5 4-5-6-5 6-5-4Z"/></svg>`,
  heart: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z"/></svg>`,
  gear: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z"/></svg>`,
};

function renderInstanceLogoHtml(inst) {
  if (inst && inst.icon_data_url) {
    return `<img src="${inst.icon_data_url}" alt="" />`;
  }
  const key = inst && INSTANCE_ICONS[inst.icon] ? inst.icon : "cube";
  const color = escapeHtml(inst?.accent || "#22c55e");
  return `<span style="color:${color};display:inline-flex;">${INSTANCE_ICONS[key]}</span>`;
}

/* ==================== I18N (FR / EN) ==================== */
const I18N = {
  fr: {
    sec_library: "Bibliothèque",
    sec_system: "Système & Outils",
    nav_home: "Accueil",
    nav_instances: "Instances",
    nav_mods: "Modrinth",
    nav_worlds: "Mondes",
    nav_servers: "Serveurs",
    nav_skins: "Skins 3D",
    nav_screenshots: "Captures",
    nav_console: "Console",
    nav_storage: "Stockage",
    nav_settings: "Paramètres",
    cmd_placeholder: "Recherche rapide, instances, actions...",
    label_active_instance: "INSTANCE ACTIVE",
    play: "JOUER",
    ready: "Prêt",
    btn_optimize_fps: "Optimiser FPS",
    btn_quick_options: "Options jeu",
    btn_manage_mods: "Mods & Mondes",
    stat_ram: "MÉMOIRE JVM",
    stat_mods: "CONTENU",
    stat_display: "AFFICHAGE",
    stat_folder: "DOSSIER INSTANCE",
    stat_open: "Ouvrir ↗",
    servers_title: "Serveurs Quick-Join",
    servers_sub: "Statut en direct & connexion directe en 1 clic.",
    btn_ping: "↻ Ping",
    btn_add_server: "+ Serveur",
    news_title: "À la une",
    news_sub: "Les nouveautés de KZ-Luncher, de Minecraft et des mods.",
    instances_title: "Mes Instances",
    instances_sub: "Profils isolés avec logos personnalisables, Vanilla, Fabric, Quilt ou Modpacks.",
    btn_import_mrpack: "Importer .mrpack",
    btn_new_instance: "Nouvelle Instance",
    btn_add_account: "Ajouter un compte",
    modrinth_title: "Découvrir sur Modrinth",
    modrinth_sub: "Installation en 1 clic avec dépendances automatiques dans",
    btn_search: "Rechercher",
    skins_title: "Bibliothèque de Skins 3D",
    skins_sub: "Choisis un skin, regarde-le en 3D, puis équipe-le.",
    btn_import_skin_png: "Fichier PNG",
    screenshots_title: "Galerie de Captures",
    screenshots_sub: "Toutes tes captures d'écran Minecraft (F2) regroupées automatiquement.",
    console_title: "Console & Diagnostic",
    console_sub: "Logs en temps réel avec coloration et détecteur de crashs.",
    storage_title: "Stockage & Système",
    storage_sub: "Espace disque utilisé par KZ-Luncher, nettoyage du cache et raccourcis système.",
    settings_title: "Paramètres",
    settings_sub: "Apparence, performances, Java, comptes et mises à jour.",
    btn_save: "Enregistrer",
    stab_general: "Général & Thème",
    stab_perf: "Performance & Écran",
    stab_java: "Java (Temurin)",
    stab_integrations: "Comptes & Discord",
    opt_render: "Distance d'affichage",
    opt_sim: "Distance de simulation",
    opt_sens: "Sensibilité souris",
    opt_fps: "FPS Max (260 = Illimité)",
    opt_lang: "Langue du jeu",
    btn_save_options: "Sauvegarder options.txt",
  },
  en: {
    sec_library: "Library",
    sec_system: "System & Tools",
    nav_home: "Home",
    nav_instances: "Instances",
    nav_mods: "Modrinth",
    nav_worlds: "Worlds",
    nav_servers: "Servers",
    nav_skins: "3D Skins",
    nav_screenshots: "Screenshots",
    nav_console: "Console",
    nav_storage: "Storage",
    nav_settings: "Settings",
    cmd_placeholder: "Quick search, instances, actions...",
    label_active_instance: "ACTIVE INSTANCE",
    play: "PLAY",
    ready: "Ready",
    btn_optimize_fps: "Optimize FPS",
    btn_quick_options: "Game Options",
    btn_manage_mods: "Mods & Worlds",
    stat_ram: "JVM MEMORY",
    stat_mods: "CONTENT",
    stat_display: "DISPLAY",
    stat_folder: "INSTANCE FOLDER",
    stat_open: "Open ↗",
    servers_title: "Quick-Join Servers",
    servers_sub: "Live status & 1-click direct server join.",
    btn_ping: "↻ Ping",
    btn_add_server: "+ Server",
    news_title: "Featured",
    news_sub: "What's new in KZ-Luncher, Minecraft and mods.",
    instances_title: "My Instances",
    instances_sub: "Isolated profiles with custom logos, Vanilla, Fabric, Quilt, or Modpacks.",
    btn_import_mrpack: "Import .mrpack",
    btn_new_instance: "New Instance",
    btn_add_account: "Add an account",
    modrinth_title: "Discover on Modrinth",
    modrinth_sub: "1-click installation with automatic dependencies into",
    btn_search: "Search",
    skins_title: "3D Skin Wardrobe",
    skins_sub: "Rotate your skin in 3D, import .png files, or upload directly to Mojang.",
    btn_import_skin_png: "PNG file",
    screenshots_title: "Screenshots Gallery",
    screenshots_sub: "All your Minecraft F2 screenshots aggregated automatically.",
    console_title: "Console & Diagnostics",
    console_sub: "Real-time colored logs and automatic crash analyzer.",
    storage_title: "Storage & System",
    storage_sub: "Disk usage across KZ-Luncher, cache cleanup, and quick folder access.",
    settings_title: "Settings",
    settings_sub: "Appearance, performance, Java, accounts, and updates.",
    btn_save: "Save",
    stab_general: "General & Theme",
    stab_perf: "Performance & Display",
    stab_java: "Java (Temurin)",
    stab_integrations: "Accounts & Discord",
    opt_render: "Render Distance",
    opt_sim: "Simulation Distance",
    opt_sens: "Mouse Sensitivity",
    opt_fps: "Max FPS (260 = Unlimited)",
    opt_lang: "Game Language",
    btn_save_options: "Save options.txt",
  },
};

function api() {
  return window.pywebview.api;
}

/* ==================== MODALS ==================== */
let confirmResolver = null;

function closeModal(modal) {
  modal.classList.add("hidden");
  // Emptying the article also stops a video that is playing.
  if (modal.id === "modal-news") document.getElementById("modal-news-body").innerHTML = "";
  if (modal.id === "modal-confirm") settleConfirm(false);
}

function settleConfirm(answer) {
  const resolve = confirmResolver;
  confirmResolver = null;
  if (resolve) resolve(answer);
}

/** Ask before an action that cannot be undone. Resolves to true only if the user accepts. */
function askConfirm({ title, text, okLabel = "Supprimer", cancelLabel = "Annuler", danger = true }) {
  settleConfirm(false);
  document.getElementById("confirm-title").textContent = title;
  document.getElementById("confirm-text").textContent = text;
  const ok = document.getElementById("btn-confirm-ok");
  ok.textContent = okLabel;
  ok.className = danger ? "danger-btn" : "primary-btn";
  document.getElementById("modal-confirm").classList.remove("hidden");
  const cancel = document.getElementById("btn-confirm-cancel");
  cancel.textContent = cancelLabel;
  cancel.focus();
  return new Promise((resolve) => {
    confirmResolver = resolve;
  });
}

function showToast(message, kind = "info", duration = 3600) {
  const container = document.getElementById("toast-container");
  const el = document.createElement("div");
  el.className = `toast toast-${kind}`;
  el.textContent = message;
  container.appendChild(el);
  setTimeout(() => el.remove(), duration);
}

function escapeHtml(str) {
  return String(str ?? "")
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

function jsArg(str) {
  return escapeHtml(String(str ?? "").replaceAll("\\", "\\\\").replaceAll("'", "\\'"));
}

// Remote articles (RSS feeds, patch notes) are never inserted as is: the page can call the whole
// launcher API. Only the tags below are rebuilt, without any of their original attributes
// except the ones explicitly checked here.
const NEWS_TAGS = new Set(
  ("a b blockquote br code dd div dl dt em figcaption figure h1 h2 h3 h4 h5 h6 hr i img li ol p pre " +
    "s span strong sub sup table tbody td tfoot th thead tr u ul").split(" ")
);
const NEWS_DROPPED_TAGS = new Set("script style iframe frame object embed svg math template noscript form".split(" "));
const isWebUrl = (value) => /^https?:\/\//i.test(value || "");

function sanitizeNewsHtml(html) {
  const parsed = new DOMParser().parseFromString(String(html ?? ""), "text/html");
  const clean = document.createDocumentFragment();
  const copy = (from, to) => {
    for (const node of from.childNodes) {
      if (node.nodeType === Node.TEXT_NODE) {
        to.appendChild(document.createTextNode(node.textContent));
        continue;
      }
      if (node.nodeType !== Node.ELEMENT_NODE) continue;
      const tag = node.localName;
      if (NEWS_DROPPED_TAGS.has(tag)) continue;
      if (!NEWS_TAGS.has(tag)) {
        copy(node, to);
        continue;
      }
      const el = document.createElement(tag);
      if (tag === "a" && isWebUrl(node.getAttribute("href"))) {
        el.setAttribute("href", node.getAttribute("href"));
      }
      if (tag === "img") {
        if (!isWebUrl(node.getAttribute("src"))) continue;
        el.setAttribute("src", node.getAttribute("src"));
        el.setAttribute("alt", node.getAttribute("alt") || "");
      }
      if (tag === "td" || tag === "th") {
        for (const name of ["colspan", "rowspan"]) {
          if (/^\d{1,2}$/.test(node.getAttribute(name) || "")) el.setAttribute(name, node.getAttribute(name));
        }
      }
      copy(node, el);
      to.appendChild(el);
    }
  };
  copy(parsed.body, clean);
  return clean;
}

// Show a sanitized article; its links open in the system browser, never inside the app.
function renderArticle(container, html) {
  container.replaceChildren(sanitizeNewsHtml(html));
  container.querySelectorAll("a[href]").forEach((a) => {
    a.onclick = (e) => {
      e.preventDefault();
      api().open_external_url(a.getAttribute("href"));
    };
  });
}

function formatPlaytime(seconds) {
  const s = Number(seconds || 0);
  if (s < 60) return "< 1m";
  const mins = Math.floor(s / 60);
  const hours = Math.floor(mins / 60);
  return hours === 0 ? `${mins}m` : `${hours}h ${mins % 60}m`;
}

function formatClock(seconds) {
  const m = String(Math.floor(seconds / 60)).padStart(2, "0");
  const s = String(seconds % 60).padStart(2, "0");
  return `${m}:${s}`;
}

function getActiveInstance() {
  return (
    state.instances.find((i) => i.id === state.settings.active_instance_id) ||
    state.instances[0]
  );
}

function applyLanguage(lang) {
  const code = lang === "en" ? "en" : "fr";
  const dict = I18N[code];
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.dataset.i18n;
    if (dict[key]) el.textContent = dict[key];
  });
  document.getElementById("btn-toggle-lang").textContent = code.toUpperCase();
  if (!state.isGameRunning && !state.isLaunching) {
    document.getElementById("play-btn-text").textContent = dict.play;
    document.getElementById("global-status-text").textContent = dict.ready;
  }
}

/* ==================== 2D PIXEL AVATAR & CARD PREVIEW ==================== */
function renderSkin2DCanvas(canvas, dataUrl, variant = "classic", mode = "body") {
  if (!canvas || !dataUrl) return;
  window.KzSkinPicture.read(dataUrl).then((img) => {
    const scale = 5;
    const isLegacy = img.height === 32;
    const armW = variant === "slim" ? 3 : 4;
    const ctx = canvas.getContext("2d");

    if (mode === "avatar") {
      canvas.width = 8 * scale;
      canvas.height = 8 * scale;
      ctx.imageSmoothingEnabled = false;
      ctx.drawImage(img, 8, 8, 8, 8, 0, 0, 8 * scale, 8 * scale);
      ctx.drawImage(img, 40, 8, 8, 8, 0, 0, 8 * scale, 8 * scale);
      return;
    }

    canvas.width = 16 * scale;
    canvas.height = 32 * scale;
    ctx.imageSmoothingEnabled = false;
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    const draw = (sx, sy, sw, sh, dx, dy) =>
      ctx.drawImage(img, sx, sy, sw, sh, dx * scale, dy * scale, sw * scale, sh * scale);

    draw(8, 8, 8, 8, 4, 0);
    draw(40, 8, 8, 8, 4, 0);
    draw(20, 20, 8, 12, 4, 8);
    draw(44, 20, armW, 12, 4 - armW, 8);
    draw(4, 20, 4, 12, 4, 20);
    if (isLegacy) {
      draw(44, 20, armW, 12, 12, 8);
      draw(4, 20, 4, 12, 8, 20);
    } else {
      draw(36, 52, armW, 12, 12, 8);
      draw(20, 52, 4, 12, 8, 20);
      draw(20, 36, 8, 12, 4, 8);
      draw(44, 36, armW, 12, 4 - armW, 8);
      draw(52, 52, armW, 12, 12, 8);
      draw(4, 36, 4, 12, 4, 20);
      draw(4, 52, 4, 12, 8, 20);
    }
  }, () => {});
}

function renderAvatarUrlFromSkin(dataUrl, callback) {
  const c = document.createElement("canvas");
  window.KzSkinPicture.read(dataUrl).then((img) => {
    c.width = 48;
    c.height = 48;
    const ctx = c.getContext("2d");
    ctx.imageSmoothingEnabled = false;
    ctx.drawImage(img, 8, 8, 8, 8, 0, 0, 48, 48);
    ctx.drawImage(img, 40, 8, 8, 8, 0, 0, 48, 48);
    callback(c.toDataURL("image/png"));
  }, () => {});
}

/* ==================== NAVIGATION, THEME & STATUS ==================== */
function switchTab(tabId) {
  closeAllInstanceMenus();
  document.querySelectorAll(".nav-item").forEach((b) => {
    b.classList.toggle("active", b.dataset.tab === tabId);
  });
  document.querySelectorAll(".tab-panel").forEach((p) => {
    p.classList.toggle("active", p.id === `tab-${tabId}`);
  });
  if (tabId === "mods" && !document.getElementById("modrinth-results").children.length) {
    runModrinthSearch();
  } else if (tabId === "skins") {
    renderSkins();
  } else if (tabId === "worlds") {
    loadWorlds();
  } else if (tabId === "servers") {
    renderServersPage();
    if (Date.now() - serversPingedAt > 30000) refreshServers();
  } else if (tabId === "screenshots") {
    loadScreenshots();
  } else if (tabId === "storage") {
    loadStorage();
  } else if (tabId === "console") {
    document.getElementById("nav-crash-dot").classList.add("hidden");
  }
}

const THEME_TAG_LABELS = {
  aurora: "v2.3 · CARBON",
  crimson: "v2.3 · CRIMSON",
  emerald: "v2.3 · COBALT",
  nebula: "v2.3 · AMBER",
  frost: "v2.3 · MONO",
  cozy: "v2.3 · COZY",
};

function applyTheme(theme, persist = false) {
  const chosen = theme || "aurora";
  document.documentElement.setAttribute("data-theme", chosen);
  state.settings.theme = chosen;
  const tag = document.querySelector(".brand-tag");
  if (tag) tag.textContent = THEME_TAG_LABELS[chosen] || "v2.3";
  const cozyUnlocked = Boolean(state.settings.cozy_unlocked || chosen === "cozy");
  document.getElementById("dot-theme-cozy").classList.toggle("hidden", !cozyUnlocked);
  document.getElementById("card-theme-cozy").classList.toggle("hidden", !cozyUnlocked);
  document.querySelectorAll(".theme-dot").forEach((el) => {
    el.classList.toggle("active", el.dataset.quickTheme === chosen);
  });
  document.querySelectorAll(".theme-card").forEach((el) => {
    el.classList.toggle("active", el.dataset.themeChoice === chosen);
  });
  if (persist) api().update_settings({ theme: chosen });
}

function applyFluidMode(enabled, persist = false) {
  const isFluid = Boolean(enabled);
  state.settings.performance_mode = isFluid;
  document.body.classList.toggle("fluid-mode", isFluid);
  const fluidBtn = document.getElementById("btn-fluid-mode");
  fluidBtn.classList.toggle("active", isFluid);
  fluidBtn.setAttribute("aria-checked", String(isFluid));
  document.getElementById("set-perf-mode").checked = isFluid;
  if (homeSkin3D) homeSkin3D.setAutoRotate(!isFluid);
  if (wardrobeSkin3D) wardrobeSkin3D.setAutoRotate(!isFluid);
  if (persist) api().update_settings({ performance_mode: isFluid });
}

function updateGlobalStatus(mode, text) {
  const dot = document.getElementById("global-status-dot");
  dot.className = "status-dot";
  if (mode === "playing") dot.classList.add("playing");
  if (mode === "busy") dot.classList.add("busy");
  document.getElementById("global-status-text").textContent = text;
}

function startPlayTimer() {
  stopPlayTimer();
  state.playSeconds = 0;
  state.liveRamMb = 0;
  updateGlobalStatus("playing", "En jeu · 00:00");
  state.playTimerId = setInterval(async () => {
    state.playSeconds += 1;
    if (document.hidden) return;
    if (state.playSeconds % 4 === 0) {
      try {
        const stats = await api().get_game_stats();
        state.liveRamMb = stats.memory_mb || 0;
      } catch {}
    }
    const clock = formatClock(state.playSeconds);
    const ramSuffix = state.liveRamMb > 0 ? ` · ${(state.liveRamMb / 1024).toFixed(1)} GB` : "";
    updateGlobalStatus("playing", `En jeu · ${clock}${ramSuffix}`);
    document.getElementById("play-btn-text").textContent = `EN JEU · ${clock}`;
  }, 1000);
}

function stopPlayTimer() {
  if (state.playTimerId) {
    clearInterval(state.playTimerId);
    state.playTimerId = null;
  }
}

/* ==================== RENDERING ==================== */
function renderAll() {
  populateInstanceDetailHeader(state.instances.find((i) => i.id === state.managedInstanceId));
  applyTheme(state.settings.theme || "aurora", false);
  applyFluidMode(state.settings.performance_mode, false);
  renderSidebarAccount();
  renderHome();
  renderInstances();
  renderSkins();
  renderLocker();
  renderSettings();
  applyLanguage(state.settings.language || "fr");
}

function applyAvatarVisuals() {
  const acc = state.activeAccount;
  const prof = state.profile || {};
  const customAvatar = prof.avatar_data_url || "";
  const sidebarAvatar = document.getElementById("sidebar-avatar");
  const ppAvatar = document.getElementById("pp-avatar-img");
  if (customAvatar) {
    if (sidebarAvatar) sidebarAvatar.src = customAvatar;
    if (ppAvatar) ppAvatar.src = customAvatar;
    sidebarAvatar?.classList.remove("is-pixel");
    ppAvatar?.classList.remove("is-pixel");
  } else if (state.currentAccountSkinUrl) {
    renderAvatarUrlFromSkin(state.currentAccountSkinUrl, (url) => {
      if (sidebarAvatar) sidebarAvatar.src = url;
      if (ppAvatar) ppAvatar.src = url;
      sidebarAvatar?.classList.add("is-pixel");
      ppAvatar?.classList.add("is-pixel");
    });
  }
}

function renderProfilePopout() {
  const acc = state.activeAccount || { username: "Steve", account_type: "offline", uuid: "" };
  const prof = state.profile || {};
  const displayName = prof.display_name || acc.username;
  const status = prof.status || "online";

  const sbName = document.getElementById("sidebar-username");
  const sbSub = document.getElementById("sidebar-acctype");
  const sbDot = document.getElementById("sidebar-status-dot");
  if (sbName) sbName.textContent = displayName;
  if (sbSub) sbSub.textContent = prof.custom_status || (acc.account_type === "microsoft" ? "Compte Microsoft" : "Profil Local");
  if (sbDot) sbDot.className = `pp-status-dot status-${status}`;

  const banner = document.getElementById("pp-banner");
  const bannerImg = document.getElementById("pp-banner-img");
  if (banner) {
    banner.style.background = prof.banner_data_url
      ? "var(--bg-chrome)"
      : `linear-gradient(135deg, ${prof.banner_color || "#2b3144"} 0%, color-mix(in srgb, var(--accent) 35%, #11131a) 100%)`;
  }
  if (bannerImg) {
    bannerImg.src = prof.banner_data_url || "";
    bannerImg.classList.toggle("hidden", !prof.banner_data_url);
  }

  const ppDot = document.getElementById("pp-status-dot");
  if (ppDot) ppDot.className = `pp-status-dot status-${status}`;
  document.querySelectorAll("#pp-status-picker .pp-sdot").forEach((b) => {
    b.classList.toggle("active", b.dataset.pstatus === status);
  });

  const thought = document.getElementById("pp-thought");
  if (thought) {
    thought.textContent = prof.custom_status || "";
    thought.classList.toggle("hidden", !prof.custom_status);
  }
  document.getElementById("pp-display-name").textContent = displayName;
  document.getElementById("pp-username").textContent = acc.username;

  const tagEl = document.getElementById("pp-guild-tag");
  if (tagEl) {
    tagEl.textContent = prof.guild_tag || "";
    tagEl.classList.toggle("hidden", !prof.guild_tag);
  }
  const bioEl = document.getElementById("pp-bio");
  if (bioEl) {
    bioEl.textContent = prof.bio || "";
    bioEl.classList.toggle("hidden", !prof.bio);
  }
  const badgeAcc = document.getElementById("pp-badge-acc");
  if (badgeAcc) {
    badgeAcc.textContent = acc.account_type === "microsoft" ? "MS" : "MC";
    badgeAcc.title = acc.account_type === "microsoft" ? "Compte Microsoft Officiel" : "Profil Local";
  }

  const quickBox = document.getElementById("pp-quick-accounts");
  if (quickBox) {
    const others = (state.accounts || []).filter((a) => a.id !== acc.id);
    if (!others.length) {
      quickBox.innerHTML = "";
    } else {
      quickBox.innerHTML = others
        .slice(0, 4)
        .map(
          (a) =>
            `<button type="button" class="kz-qa-btn" onclick="quickSwitchAccount('${jsArg(a.id)}')">` +
            `<span class="kz-qa-dot ${a.account_type === "microsoft" ? "ms" : ""}"></span>` +
            `<span class="kz-qa-name">${escapeHtml(a.username)}</span>` +
            `</button>`
        )
        .join("");
    }
  }

  applyAvatarVisuals();
}

window.quickSwitchAccount = async (id) => {
  await window.selectAccount(id);
  document.getElementById("profile-popout")?.classList.add("hidden");
};

async function loadAnnouncementBanner() {
  const bar = document.getElementById("k4zoku-announcement-bar");
  if (!bar) return;
  try {
    const data = await api().get_k4zoku_announcement();
    if (!data || !data.active || !data.title) {
      bar.classList.add("hidden");
      return;
    }
    const dismissed = localStorage.getItem("kz_dismissed_announce");
    if (data.id && dismissed === data.id) {
      bar.classList.add("hidden");
      return;
    }
    const linkHtml = data.link_url
      ? `<button type="button" class="kz-announce-link">${escapeHtml(data.link_label || "Voir plus")}</button>`
      : "";
    bar.innerHTML = `
      <div class="kz-announce-left">
        <span class="kz-announce-badge">${escapeHtml(data.badge || "K4ZOKU")}</span>
        <span class="kz-announce-title">${escapeHtml(data.title)}</span>
      </div>
      <div class="kz-announce-right">
        ${linkHtml}
        <button type="button" class="kz-announce-close" title="Fermer">&#x2715;</button>
      </div>`;
    bar.classList.remove("hidden");
    const linkBtn = bar.querySelector(".kz-announce-link");
    if (linkBtn) linkBtn.onclick = () => api().open_external_url(data.link_url);
    const closeBtn = bar.querySelector(".kz-announce-close");
    if (closeBtn) {
      closeBtn.onclick = () => {
        if (data.id) localStorage.setItem("kz_dismissed_announce", data.id);
        bar.classList.add("hidden");
      };
    }
  } catch {
    bar.classList.add("hidden");
  }
}

/** Say at startup that a newer version is online. Nothing is installed without a click. */
async function announceUpdate() {
  let res;
  try {
    res = await api().check_launcher_update();
  } catch {
    return;
  }
  if (!res?.update_available) return;
  const bar = document.getElementById("update-bar");
  document.getElementById("update-bar-text").textContent =
    `KZ-Luncher v${res.latest_version} est disponible (tu as la v${res.current_version})`;
  const btn = document.getElementById("btn-update-now");
  btn.onclick = async () => {
    btn.disabled = true;
    await installUpdate(res);
    btn.disabled = false;
  };
  document.getElementById("btn-update-later").onclick = () => bar.classList.add("hidden");
  document.getElementById("k4zoku-announcement-bar").classList.add("hidden");
  bar.classList.remove("hidden");
}

/** Install the release found by check_launcher_update, or open its page when that is impossible. */
async function installUpdate(res) {
  // The launcher restarts: it would lose track of the running game.
  if (state.isLaunching || state.isGameRunning) {
    showToast("Ferme Minecraft avant de mettre à jour le launcher.", "error", 6000);
    return;
  }
  try {
    showToast(`Téléchargement de KZ-Luncher v${res.latest_version}...`, "info", 15000);
    await api().apply_github_update();
  } catch (err) {
    showToast(`Mise à jour auto échouée : ${err.message}`, "error", 8000);
    if (res.release_url) api().open_external_url(res.release_url);
  }
}

function openEditProfileModal() {
  const prof = state.profile || {};
  document.getElementById("profile-popout").classList.add("hidden");
  document.getElementById("prof-display-name").value = prof.display_name || "";
  document.getElementById("prof-guild-tag").value = prof.guild_tag || "";
  document.getElementById("prof-custom-status").value = prof.custom_status || "";
  document.getElementById("prof-banner-color").value = prof.banner_color || "#2b3144";
  document.getElementById("prof-bio").value = prof.bio || "";
  document.getElementById("modal-edit-profile").classList.remove("hidden");
}

async function renderSidebarAccount() {
  const acc = state.activeAccount;
  if (!acc) return;
  renderProfilePopout();

  let dataUrl = "";
  let variant = "classic";
  if (state.activeSkin && state.activeSkin.data_url) {
    dataUrl = state.activeSkin.data_url;
    variant = state.activeSkin.variant || "classic";
  } else {
    try {
      dataUrl = await api().get_player_skin_data_url(acc.username);
      if (dataUrl && (await window.KzSkinPicture.isSlim(dataUrl))) variant = "slim";
    } catch {}
  }

  if (dataUrl) {
    state.currentAccountSkinUrl = dataUrl;
    state.currentAccountVariant = variant;
    applyAvatarVisuals();
    if (homeSkin3D) homeSkin3D.loadSkin(dataUrl, variant);
    renderSkin2DCanvas(document.getElementById("home-skin-2d"), dataUrl, variant, "avatar");
    renderSkins();
  }
}

function renderHome() {
  const inst = getActiveInstance();
  document.getElementById("nav-instances-count").textContent = String(state.instances.length);

  const select = document.getElementById("home-instance-select");
  select.innerHTML = state.instances
    .map(
      (i) =>
        `<option value="${escapeHtml(i.id)}" ${
          inst && i.id === inst.id ? "selected" : ""
        }>${escapeHtml(i.name)} (${escapeHtml(i.mc_version)} · ${escapeHtml(i.loader)})</option>`
    )
    .join("");

  if (inst) {
    document.getElementById("hero-instance-logo").innerHTML = renderInstanceLogoHtml(inst);
    document.getElementById("hero-loader-badge").textContent = `${inst.loader.toUpperCase()} ${inst.mc_version}`;
    document.getElementById("hero-instance-name").textContent = inst.name;
    document.getElementById("hero-playtime-chip").textContent = `${formatPlaytime(inst.playtime_seconds)} jouées`;
    document.getElementById("stat-mods").textContent = `${inst.mods_count || 0} mods`;
    document.getElementById("stat-packs").textContent = `${inst.resourcepacks_count || 0} packs · ${inst.shaders_count || 0} shaders`;
    document.getElementById("modrinth-target-name").textContent = inst.name;
  }

  const effectiveRam = inst && inst.ram_mb > 0 ? inst.ram_mb : state.settings.ram_mb || 4096;
  document.getElementById("stat-ram").textContent = `${(effectiveRam / 1024).toFixed(1)} GB`;
  if (state.systemInfo.total_ram_mb) {
    document.getElementById("stat-sys-ram").textContent =
      `PC : ${(state.systemInfo.total_ram_mb / 1024).toFixed(0)} GB · ${state.systemInfo.cpu_cores} cœurs`;
  }
  document.getElementById("stat-res").textContent = `${state.settings.resolution_width || 1280} × ${state.settings.resolution_height || 720}`;
  document.getElementById("stat-screen-mode").textContent = state.settings.fullscreen ? "Plein écran" : "Mode fenêtré";

  const playBtn = document.getElementById("btn-play");
  const playText = document.getElementById("play-btn-text");
  const stopBtn = document.getElementById("btn-stop-game");
  const dict = I18N[state.settings.language === "en" ? "en" : "fr"];

  if (state.isGameRunning) {
    playBtn.disabled = true;
    playText.textContent = `EN JEU · ${formatClock(state.playSeconds)}`;
    stopBtn.classList.remove("hidden");
  } else if (state.isLaunching) {
    playBtn.disabled = true;
    playText.textContent = "LANCEMENT...";
    stopBtn.classList.add("hidden");
  } else {
    playBtn.disabled = false;
    playText.textContent = dict.play;
    stopBtn.classList.add("hidden");
  }
}

function closeAllInstanceMenus() {
  document.querySelectorAll(".instance-dropdown").forEach((m) => m.classList.add("hidden"));
}

window.toggleInstanceMenu = (event, id) => {
  event.stopPropagation();
  const target = document.getElementById(`inst-menu-${id}`);
  const wasHidden = target.classList.contains("hidden");
  closeAllInstanceMenus();
  if (wasHidden) target.classList.remove("hidden");
};

function renderLoaderChipIcon(loader) {
  const l = String(loader || "vanilla").toLowerCase();
  if (l === "fabric") {
    return `<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2"><path d="M12 2 2 7l10 5 10-5-10-5Z"/><path d="m2 17 10 5 10-5"/><path d="m2 12 10 5 10-5"/></svg>`;
  }
  if (l === "quilt") {
    return `<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2"><rect x="3" y="3" width="7" height="7" rx="1"/><rect x="14" y="3" width="7" height="7" rx="1"/><rect x="3" y="14" width="7" height="7" rx="1"/><rect x="14" y="14" width="7" height="7" rx="1"/></svg>`;
  }
  return `<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2"><path d="M12 2 3 7v10l9 5 9-5V7l-9-5Z"/><path d="M3 7l9 5 9-5"/><path d="M12 12v10"/></svg>`;
}

function renderEnvIcon(env) {
  if (env === "client") {
    return `<span class="cf-env-icon" title="Client uniquement"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="2" y="3" width="20" height="14" rx="2"/><line x1="8" y1="21" x2="16" y2="21"/><line x1="12" y1="17" x2="12" y2="21"/></svg></span>`;
  }
  if (env === "server") {
    return `<span class="cf-env-icon" title="Serveur uniquement"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="2" y="3" width="20" height="7" rx="2"/><rect x="2" y="14" width="20" height="7" rx="2"/><line x1="6" y1="6.5" x2="6.01" y2="6.5"/><line x1="6" y1="17.5" x2="6.01" y2="17.5"/></svg></span>`;
  }
  return `<span class="cf-env-icon" title="Client & Serveur"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="2" y="4" width="13" height="10" rx="1.5"/><line x1="6" y1="18" x2="11" y2="18"/><rect x="17" y="6" width="5" height="12" rx="1"/></svg></span>`;
}

function formatModSize(kb) {
  const n = Number(kb || 0);
  if (n >= 1024) return `${(n / 1024).toFixed(1)} MB`;
  return `${n} KB`;
}

function renderInstanceCoverHtml(inst, large = false) {
  if (inst && inst.icon_data_url) {
    return `<img class="cf-cover-img" src="${inst.icon_data_url}" alt="" />`;
  }
  const key = inst && INSTANCE_ICONS[inst.icon] ? inst.icon : "cube";
  const accent = escapeHtml((inst && inst.accent) || "#22c55e");
  return `
    <div class="cf-cover-art ${large ? "cf-cover-art-lg" : ""}" style="--inst-accent:${accent}">
      <div class="cf-cover-emblem" style="color:${accent}">${INSTANCE_ICONS[key]}</div>
    </div>`;
}

function showInstancesGallery() {
  state.managedInstanceId = "";
  document.getElementById("instance-detail-view").classList.add("hidden");
  document.getElementById("instances-gallery-view").classList.remove("hidden");
  renderInstances();
}

function formatLastPlayed(isoStr) {
  if (!isoStr) return "Jamais lancé";
  const ts = Date.parse(isoStr);
  if (Number.isNaN(ts)) return "Jamais lancé";
  const diffMin = Math.max(0, Math.floor((Date.now() - ts) / 60000));
  if (diffMin < 2) return "À l'instant";
  if (diffMin < 60) return `Il y a ${diffMin} min`;
  const diffH = Math.floor(diffMin / 60);
  if (diffH < 24) return `Il y a ${diffH}h`;
  const diffD = Math.floor(diffH / 24);
  if (diffD === 1) return "Hier";
  if (diffD < 30) return `Il y a ${diffD}j`;
  return new Date(ts).toLocaleDateString("fr-FR");
}

function renderInstancesGroupBar() {
  const bar = document.getElementById("instances-group-bar");
  if (!bar) return;
  const allCount = state.instances.length;
  const favCount = state.instances.filter((i) => i.pinned).length;
  const knownGroups = ["PvP", "Survie", "Modpacks", "Tests"];
  const pills = [
    { key: "all", label: "Toutes", count: allCount },
    { key: "__fav__", label: "★ Favoris", count: favCount },
  ];
  for (const g of knownGroups) {
    const cnt = state.instances.filter((i) => (i.group || "") === g).length;
    if (cnt > 0 || state.instancesGroupFilter === g) {
      pills.push({ key: g, label: g, count: cnt });
    }
  }
  bar.innerHTML = pills
    .map(
      (p) =>
        `<button class="cf-group-pill ${state.instancesGroupFilter === p.key ? "active" : ""}" onclick="setInstancesGroupFilter('${jsArg(p.key)}')">
          <span>${escapeHtml(p.label)}</span>
          <span class="cf-gp-cnt">${p.count}</span>
        </button>`
    )
    .join("");
}

window.setInstancesGroupFilter = (key) => {
  state.instancesGroupFilter = key;
  renderInstances();
};

window.togglePinInstance = async (id, ev) => {
  if (ev) ev.stopPropagation();
  const inst = state.instances.find((i) => i.id === id);
  if (!inst) return;
  state.instances = await api().update_instance(id, { pinned: !inst.pinned });
  renderInstances();
  showToast(!inst.pinned ? `"${inst.name}" épinglée en favori ★` : `"${inst.name}" retirée des favoris`);
};

function hideInstanceContextMenu() {
  const menu = document.getElementById("inst-context-menu");
  if (menu) menu.classList.add("hidden");
}

window.openInstanceContextMenu = (id, ev) => {
  if (ev) {
    ev.preventDefault();
    ev.stopPropagation();
  }
  const inst = state.instances.find((i) => i.id === id);
  const menu = document.getElementById("inst-context-menu");
  if (!inst || !menu) return;

  menu.innerHTML = `
    <button class="kz-ctx-item" onclick="hideInstanceContextMenu(); playSpecificInstance('${jsArg(inst.id)}')">&#x25B6; Jouer</button>
    <button class="kz-ctx-item" onclick="hideInstanceContextMenu(); openInstanceMods('${jsArg(inst.id)}', '${jsArg(inst.name)}')">📦 Ouvrir les détails</button>
    <button class="kz-ctx-item" onclick="hideInstanceContextMenu(); togglePinInstance('${jsArg(inst.id)}')">${inst.pinned ? "☆ Retirer des favoris" : "★ Épingler en favori"}</button>
    <div class="kz-ctx-sep"></div>
    <button class="kz-ctx-item" onclick="hideInstanceContextMenu(); openTurboModal('${jsArg(inst.id)}')">⚡ Optimiser FPS (KZ Turbo)</button>
    <button class="kz-ctx-item" onclick="hideInstanceContextMenu(); openEditInstance('${jsArg(inst.id)}')">✏️ Modifier / Groupe / Touches</button>
    <button class="kz-ctx-item" onclick="hideInstanceContextMenu(); openInstanceFolder('${jsArg(inst.id)}')">📂 Ouvrir le dossier</button>
    <div class="kz-ctx-sep"></div>
    <button class="kz-ctx-item" onclick="hideInstanceContextMenu(); createShortcut('${jsArg(inst.id)}')">🔗 Raccourci Bureau</button>
    <button class="kz-ctx-item" onclick="hideInstanceContextMenu(); exportInstancePack('${jsArg(inst.id)}')">📤 Exporter (.mrpack)</button>
    <button class="kz-ctx-item" onclick="hideInstanceContextMenu(); duplicateInstance('${jsArg(inst.id)}')">📋 Dupliquer</button>
    ${
      state.instances.length > 1
        ? `<div class="kz-ctx-sep"></div><button class="kz-ctx-item danger" onclick="hideInstanceContextMenu(); deleteInstance('${jsArg(inst.id)}')">🗑️ Supprimer</button>`
        : ""
    }
  `;
  menu.classList.remove("hidden");
  const vw = window.innerWidth;
  const vh = window.innerHeight;
  const rect = menu.getBoundingClientRect();
  const x = Math.min(ev ? ev.clientX : vw / 2, vw - rect.width - 10);
  const y = Math.min(ev ? ev.clientY : vh / 2, vh - rect.height - 10);
  menu.style.left = `${Math.max(8, x)}px`;
  menu.style.top = `${Math.max(8, y)}px`;
};
window.hideInstanceContextMenu = hideInstanceContextMenu;

function renderInstances() {
  renderInstancesGroupBar();
  const grid = document.getElementById("instances-grid");
  const activeId = state.settings.active_instance_id;
  const query = (document.getElementById("instances-search")?.value || "").trim().toLowerCase();
  const loaderFilter = (document.getElementById("instances-loader-filter")?.value || "").toLowerCase();
  const sortBy = document.getElementById("instances-sort")?.value || "recent";
  const grp = state.instancesGroupFilter || "all";

  let list = state.instances.filter((inst) => {
    if (grp === "__fav__" && !inst.pinned) return false;
    if (grp !== "all" && grp !== "__fav__" && (inst.group || "") !== grp) return false;
    if (query && !`${inst.name} ${inst.mc_version} ${inst.loader} ${inst.group || ""}`.toLowerCase().includes(query)) return false;
    if (loaderFilter && String(inst.loader || "").toLowerCase() !== loaderFilter) return false;
    return true;
  });

  // Always keep pinned instances at the top, then apply chosen sort
  list.sort((a, b) => {
    if (Boolean(a.pinned) !== Boolean(b.pinned)) return a.pinned ? -1 : 1;
    if (sortBy === "name") return a.name.localeCompare(b.name);
    if (sortBy === "playtime") return (b.playtime_seconds || 0) - (a.playtime_seconds || 0);
    if (sortBy === "mods") return (b.mods_count || 0) - (a.mods_count || 0);
    if (a.id === activeId) return -1;
    if (b.id === activeId) return 1;
    return String(b.last_played || "").localeCompare(String(a.last_played || ""));
  });

  const isList = state.instancesView === "list";
  grid.className = isList ? "cf-instances-list" : "cf-instances-grid";

  if (!list.length) {
    grid.innerHTML = `<div class="muted" style="padding:20px;">Aucune instance ne correspond à ton filtre.</div>`;
  } else if (isList) {
    grid.innerHTML = list
      .map((inst) => {
        const isPlaying = state.isGameRunning && inst.id === activeId;
        return `
      <div class="cf-list-row ${inst.id === activeId ? "active" : ""}" onclick="openInstanceMods('${jsArg(inst.id)}', '${jsArg(inst.name)}')" oncontextmenu="openInstanceContextMenu('${jsArg(inst.id)}', event)">
        <div class="cf-list-thumb">${renderInstanceCoverHtml(inst, false)}</div>
        <div class="cf-list-main">
          <div class="cf-list-title">
            <button class="cf-more-btn" style="width:22px;height:22px;color:${inst.pinned ? "#facc15" : "var(--muted)"};" onclick="togglePinInstance('${jsArg(inst.id)}', event)" title="Épingler">${inst.pinned ? "★" : "☆"}</button>
            <span>${escapeHtml(inst.name)}</span>
            ${inst.group ? `<span class="cf-group-chip">${escapeHtml(inst.group)}</span>` : ""}
            ${isPlaying ? `<span class="hero-badge" style="background:#22c55e;color:#052e16;">EN JEU</span>` : inst.id === activeId ? `<span class="hero-badge">ACTIVE</span>` : ""}
          </div>
          <div class="muted">
            ${escapeHtml((inst.loader || "vanilla").toUpperCase())} ${escapeHtml(inst.mc_version)} · ${inst.mods_count || 0} mod(s) · ${formatPlaytime(inst.playtime_seconds)} · ${formatLastPlayed(inst.last_played)}
          </div>
        </div>
        <div class="btn-row" onclick="event.stopPropagation()">
          <button class="primary-btn" onclick="playSpecificInstance('${jsArg(inst.id)}')">&#x25B6; Jouer</button>
          <button class="ghost-btn" onclick="openTurboModal('${jsArg(inst.id)}')" title="Optimiser FPS (KZ Turbo)">FPS</button>
          <button class="ghost-btn" onclick="openInstanceContextMenu('${jsArg(inst.id)}', event)" title="Plus d'actions">⋯</button>
        </div>
      </div>`;
      })
      .join("");
  } else {
    const cardsHtml = list
      .map((inst) => {
        const isPlaying = state.isGameRunning && inst.id === activeId;
        return `
      <article class="cf-card ${inst.id === activeId ? "active" : ""}" onclick="openInstanceMods('${jsArg(inst.id)}', '${jsArg(inst.name)}')" oncontextmenu="openInstanceContextMenu('${jsArg(inst.id)}', event)">
        <div class="cf-card-cover">
          ${renderInstanceCoverHtml(inst, true)}
          <button class="cf-pin-btn ${inst.pinned ? "pinned" : ""}" onclick="togglePinInstance('${jsArg(inst.id)}', event)" title="${inst.pinned ? "Retirer des favoris" : "Épingler en favori"}">${inst.pinned ? "★" : "☆"}</button>
          <div class="cf-card-badges">
            <span class="cf-pill-badge" title="${escapeHtml(inst.loader)}">${renderLoaderChipIcon(inst.loader)}</span>
            <span class="cf-pill-badge">${escapeHtml(inst.mc_version)}</span>
          </div>
          ${isPlaying ? `<span class="cf-playing-pill">● EN JEU</span>` : inst.id === activeId ? `<span class="cf-active-pill">ACTIVE</span>` : ""}
          <div class="cf-card-hover">
            <button class="primary-btn cf-hover-play" onclick="event.stopPropagation(); playSpecificInstance('${jsArg(inst.id)}')">&#x25B6; Jouer</button>
            <button class="ghost-btn cf-hover-open" onclick="event.stopPropagation(); openInstanceMods('${jsArg(inst.id)}', '${jsArg(inst.name)}')">Détails</button>
          </div>
        </div>
        <div class="cf-card-foot">
          <div class="cf-card-foot-row">
            <div class="cf-card-meta" style="min-width:0;flex:1;">
              <div style="display:flex;align-items:center;gap:6px;">
                <div class="cf-card-name" title="${escapeHtml(inst.name)}">${escapeHtml(inst.name)}</div>
                ${inst.group ? `<span class="cf-group-chip">${escapeHtml(inst.group)}</span>` : ""}
              </div>
              <div class="cf-card-sub">${inst.mods_count || 0} mod(s) · ${formatPlaytime(inst.playtime_seconds)} · ${formatLastPlayed(inst.last_played)}</div>
            </div>
            <button class="cf-more-btn" onclick="openInstanceContextMenu('${jsArg(inst.id)}', event)" title="Actions (clic droit)">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="currentColor"><circle cx="12" cy="5" r="2"/><circle cx="12" cy="12" r="2"/><circle cx="12" cy="19" r="2"/></svg>
            </button>
          </div>
        </div>
      </article>`;
      })
      .join("");

    const newCardHtml = `
      <button type="button" class="cf-new-card" onclick="document.getElementById('btn-new-instance').click()">
        <div class="cf-new-card-plus">+</div>
        <div style="font-weight:700;font-size:13px;">Nouvelle Instance</div>
        <div style="font-size:11px;opacity:0.75;">Vanilla, Fabric, Quilt ou .mrpack</div>
      </button>`;
    grid.innerHTML = cardsHtml + newCardHtml;
  }

  // Keep open detail workspace header in sync if editing name/logo/RAM
  if (state.managedInstanceId && !document.getElementById("instance-detail-view").classList.contains("hidden")) {
    const inst = state.instances.find((i) => i.id === state.managedInstanceId);
    if (inst) {
      populateInstanceDetailHeader(inst);
    } else {
      showInstancesGallery();
    }
  }
}

function renderIconPicker(containerId, currentKey, onPick) {
  const container = document.getElementById(containerId);
  if (!container) return;
  container.innerHTML = Object.entries(INSTANCE_ICONS)
    .map(
      ([key, svg]) =>
        `<button type="button" class="icon-choice ${currentKey === key ? "active" : ""}" data-icon-key="${key}" title="${key}">${svg}</button>`
    )
    .join("");
  container.querySelectorAll(".icon-choice").forEach((btn) => {
    btn.onclick = () => {
      container.querySelectorAll(".icon-choice").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      onPick(btn.dataset.iconKey);
    };
  });
}

/* ==================== SKIN LIBRARY ==================== */
const SELF_SKIN = "__self__";
const SKIN_ICONS = {
  check: '<svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>',
};

/** The skin shown on the left: one of the library, else the one of the account. */
function shownSkin() {
  let skin = state.skins.find((s) => s.id === state.previewSkinId);
  if (!skin && state.activeSkin) skin = state.skins.find((s) => s.id === state.activeSkin.id);
  state.previewSkinId = skin ? skin.id : SELF_SKIN;
  return (
    skin || {
      id: SELF_SKIN,
      name: state.activeAccount?.username || "Steve",
      variant: state.currentAccountVariant,
      data_url: state.currentAccountSkinUrl,
      active: true,
    }
  );
}

function renderSkinViewer() {
  const skin = shownSkin();
  const own = skin.id !== SELF_SKIN;
  const isMs = state.activeAccount?.account_type === "microsoft";

  const name = document.getElementById("sk-name");
  if (document.activeElement !== name) name.value = skin.name;
  name.readOnly = !own;
  name.title = own ? "Clique pour renommer" : "";
  document.getElementById("sk-state").textContent = own ? (skin.active ? "Équipé" : "") : "Mon compte";

  const equip = document.getElementById("btn-w3d-apply");
  // Kept clickable once equipped with a Microsoft account: the skin may have been chosen offline before.
  equip.disabled = !own || (skin.active && !isMs);
  equip.textContent = !own ? "Skin de ton compte" : !skin.active ? "Équiper ce skin" : isMs ? "Renvoyer à Minecraft" : "Skin équipé";
  equip.classList.toggle("sk-quiet", skin.active);
  document.getElementById("sk-own-actions").classList.toggle("hidden", !own);
  document.querySelectorAll("#sk-arms [data-arms]").forEach((b) => b.classList.toggle("active", b.dataset.arms === skin.variant));
  document.getElementById("sk-note").textContent = isMs
    ? "« Équiper » change aussi ton skin dans Minecraft."
    : "Compte hors ligne : le skin change seulement dans le launcher.";

  // Nothing to rebuild when the same skin is already on stage.
  const key = `${skin.variant}|${skin.data_url}`;
  if (wardrobeSkin3D && skin.data_url && state.stagedSkin !== key) {
    state.stagedSkin = key;
    wardrobeSkin3D.loadSkin(skin.data_url, skin.variant);
  }
  document.querySelectorAll("#skins-grid .sk-card").forEach((card) => {
    card.classList.toggle("selected", card.dataset.skin === skin.id);
    card.setAttribute("aria-pressed", String(card.dataset.skin === skin.id));
  });
}

function renderSkins() {
  const grid = document.getElementById("skins-grid");
  if (!grid) return;
  document.getElementById("skins-auth-hint").textContent = I18N[state.settings.language === "en" ? "en" : "fr"].skins_sub;
  document.getElementById("skins-count").textContent = String(state.skins.length);

  const search = document.getElementById("skins-search").value.trim();
  const query = search.toLowerCase();
  let list = state.skins.filter((s) => s.name.toLowerCase().includes(query) || (s.source_username || "").toLowerCase().includes(query));
  if (state.skinsSort === "name") list = [...list].sort((a, b) => a.name.localeCompare(b.name, "fr", { numeric: true }));
  // The account's own skin has a card only while no skin of the library replaces it.
  if (!query && !state.activeSkin && state.currentAccountSkinUrl) {
    list = [{ id: SELF_SKIN, name: state.activeAccount?.username || "Steve", variant: state.currentAccountVariant, data_url: state.currentAccountSkinUrl, active: true }, ...list];
  }

  const card = (s) => {
    const own = s.id !== SELF_SKIN;
    const detail = !own ? "Skin de ton compte" : s.source_username && s.source_username !== s.name ? `Skin de ${s.source_username}` : s.variant === "slim" ? "Bras fins" : "Bras larges";
    return `
      <div class="sk-card" role="button" tabindex="0" data-skin="${escapeHtml(s.id)}" aria-label="${escapeHtml(s.name)}">
        <div class="sk-pic"><canvas></canvas></div>
        ${s.active ? `<span class="sk-badge" title="${own ? "Skin équipé" : "Skin actuel"}">${SKIN_ICONS.check}</span>` : ""}
        <div class="sk-meta">
          <div class="sk-text"><strong title="${escapeHtml(s.name)}">${escapeHtml(s.name)}</strong><span>${own && s.active ? "<b>Équipé</b> · " : ""}${escapeHtml(detail)}</span></div>
          ${own && !s.active ? `<button type="button" class="sk-quick" data-equip="${escapeHtml(s.id)}">Équiper</button>` : ""}
        </div>
      </div>`;
  };
  const empty = query
    ? `<div class="sk-empty"><strong>Aucun skin trouvé</strong><span>Rien ne correspond à « ${escapeHtml(search)} ».</span></div>`
    : !state.skins.length
      ? `<div class="sk-empty"><strong>Ajoute ton premier skin</strong><span>Tape un pseudo Minecraft au-dessus, choisis un fichier PNG, ou glisse-le dans la fenêtre.</span></div>`
      : "";
  grid.innerHTML = list.map(card).join("") + (query && list.length ? "" : empty);
  grid.querySelectorAll(".sk-card").forEach((el, i) => window.KzSkinPicture.draw(el.querySelector("canvas"), list[i].data_url, list[i].variant));
  renderSkinViewer();
}

/** Thin or wide arms are read in the picture of each new skin: nobody has to know which one it is. */
async function fitNewSkins(known) {
  const fresh = state.skins.filter((s) => !known.has(s.id));
  for (const s of fresh) {
    const variant = (await window.KzSkinPicture.isSlim(s.data_url)) ? "slim" : "classic";
    if (variant !== s.variant) state.skins = await api().update_skin(s.id, "", variant);
  }
  return fresh.length;
}

async function addSkin(btn, ask) {
  const known = new Set(state.skins.map((s) => s.id));
  btn.disabled = true;
  try {
    const res = await ask();
    if (!res?.skin) return false;
    state.skins = res.skins;
    await fitNewSkins(known);
    state.previewSkinId = res.skin.id;
    document.getElementById("skins-search").value = "";
    renderSkins();
    showToast(`Skin « ${res.skin.name} » ajouté à ta bibliothèque`, "success");
    return true;
  } catch (err) {
    showToast(`Impossible d'ajouter ce skin : ${err?.message || err}`, "error");
    return false;
  } finally {
    btn.disabled = false;
  }
}

async function applySkinItem(skinId) {
  const equip = document.getElementById("btn-w3d-apply");
  state.previewSkinId = skinId;
  renderSkinViewer();
  equip.disabled = true;
  equip.textContent = state.activeAccount?.account_type === "microsoft" ? "Envoi à Minecraft…" : "Un instant…";
  try {
    const res = await api().apply_skin(skinId);
    state.skins = res.skins || state.skins;
    state.activeSkin = res.skin;
    showToast(
      res.uploaded_to_mojang ? `Skin « ${res.skin.name} » équipé dans Minecraft` : `Skin « ${res.skin.name} » équipé dans le launcher`,
      res.uploaded_to_mojang ? "success" : "info"
    );
  } catch (err) {
    showToast(`Le skin n'a pas été équipé : ${err?.message || err}`, "error");
  }
  renderSkins();
  renderSidebarAccount();
}

async function changeSkin(skinId, name, variant) {
  try {
    state.skins = await api().update_skin(skinId, name, variant);
  } catch (err) {
    showToast(`Modification impossible : ${err}`, "error");
  }
  const changed = state.skins.find((s) => s.id === skinId);
  if (changed && state.activeSkin?.id === skinId) {
    state.activeSkin = changed;
    if (variant && state.activeAccount?.account_type === "microsoft") showToast("Clique sur « Renvoyer à Minecraft » pour avoir ces bras en jeu.", "info");
    renderSidebarAccount();
  }
  renderSkins();
}

async function deleteSkinItem(skinId) {
  const skin = state.skins.find((s) => s.id === skinId);
  if (!skin) return;
  const accepted = await askConfirm({
    title: `Supprimer « ${skin.name} » ?`,
    text: "Le skin sera retiré de ta bibliothèque. Ton skin dans Minecraft ne change pas.",
  });
  if (!accepted) return;
  const res = await api().delete_skin(skinId);
  state.skins = res.skins;
  state.activeSkin = res.active_skin;
  if (state.previewSkinId === skinId) state.previewSkinId = "";
  renderSkins();
  renderSidebarAccount();
  showToast("Skin supprimé");
}

function setupSkinLibrary() {
  const grid = document.getElementById("skins-grid");
  const pick = (card) => {
    state.previewSkinId = card.dataset.skin;
    renderSkinViewer();
  };
  grid.onclick = (e) => {
    const equip = e.target.closest("[data-equip]");
    if (equip) return applySkinItem(equip.dataset.equip);
    const card = e.target.closest(".sk-card");
    if (card) pick(card);
  };
  grid.onkeydown = (e) => {
    if ((e.key !== "Enter" && e.key !== " ") || !e.target.matches(".sk-card")) return;
    e.preventDefault();
    pick(e.target);
  };
  // The character shows its back while the mouse is on its card.
  const turn = (e, yaw) => {
    const card = e.target.closest?.(".sk-card");
    if (card && !card.contains(e.relatedTarget)) window.KzSkinPicture.turn(card.querySelector("canvas"), yaw, state.settings.performance_mode);
  };
  grid.onmouseover = (e) => turn(e, 208);
  grid.onmouseout = (e) => turn(e, 28);

  document.getElementById("skins-search").oninput = renderSkins;
  document.querySelectorAll("#skins-sort [data-sort]").forEach((btn) => {
    btn.onclick = () => {
      state.skinsSort = btn.dataset.sort;
      document.querySelectorAll("#skins-sort [data-sort]").forEach((b) => b.classList.toggle("active", b === btn));
      renderSkins();
    };
  });

  const userInput = document.getElementById("skin-username-input");
  const userBtn = document.getElementById("btn-import-skin-user");
  userBtn.onclick = async () => {
    const username = userInput.value.trim();
    if (!username) return userInput.focus();
    if (await addSkin(userBtn, () => api().import_skin_username(username, "classic"))) userInput.value = "";
  };
  userInput.onkeydown = (e) => {
    if (e.key === "Enter" && !userBtn.disabled) userBtn.click();
  };
  const fileBtn = document.getElementById("btn-import-skin-file");
  fileBtn.onclick = () => addSkin(fileBtn, () => api().import_skin_dialog("", "classic"));
  const selfBtn = document.getElementById("btn-import-skin-self");
  selfBtn.onclick = () => addSkin(selfBtn, () => api().import_skin_username(state.activeAccount?.username || "Steve", "classic"));

  const name = document.getElementById("sk-name");
  name.onkeydown = (e) => {
    if (e.key === "Enter") name.blur();
    if (e.key === "Escape") {
      name.value = shownSkin().name;
      name.blur();
    }
  };
  name.onblur = () => {
    const skin = shownSkin();
    const next = name.value.trim();
    if (skin.id === SELF_SKIN || !next || next === skin.name) name.value = skin.name;
    else changeSkin(skin.id, next, "");
  };
  document.querySelectorAll("#sk-arms [data-arms]").forEach((btn) => {
    btn.onclick = () => {
      const skin = shownSkin();
      if (skin.id !== SELF_SKIN && skin.variant !== btn.dataset.arms) changeSkin(skin.id, "", btn.dataset.arms);
    };
  });
  document.getElementById("btn-sk-delete").onclick = () => deleteSkinItem(shownSkin().id);
  document.getElementById("btn-w3d-apply").onclick = () => {
    const skin = shownSkin();
    if (skin.id !== SELF_SKIN) applySkinItem(skin.id);
  };
  document.getElementById("btn-w3d-zoom-in").onclick = () => wardrobeSkin3D.setZoom(wardrobeSkin3D.zoom + 0.12);
  document.getElementById("btn-w3d-zoom-out").onclick = () => wardrobeSkin3D.setZoom(wardrobeSkin3D.zoom - 0.12);
}

/* ==================== K4ZOKU COSMETIC LOCKER (LUNAR CLIENT STYLE) ==================== */
function syncCosmeticsTo3D() {
  if (homeSkin3D && typeof homeSkin3D.setCosmetics === "function") {
    homeSkin3D.setCosmetics(state.cosmetics);
  }
  if (wardrobeSkin3D && typeof wardrobeSkin3D.setCosmetics === "function") {
    wardrobeSkin3D.setCosmetics(state.cosmetics);
  }
}

function getPreviewBaseSkinUrl() {
  const skin = shownSkin();
  return { url: skin.data_url || "", variant: skin.variant || "classic", name: skin.name };
}

function renderLocker() {
  const cos = state.cosmetics || { catalog: [], equipped: {}, color: "#22c55e", presets: [] };
  const eq = cos.equipped || {};
  const color = cos.color || "#22c55e";
  const byId = Object.fromEntries((cos.catalog || []).map((c) => [c.id, c]));
  const equippedCount = Object.values(eq).filter(Boolean).length;

  const badge = document.getElementById("locker-equipped-count");
  if (badge) badge.textContent = String(equippedCount);

  // Subtle dynamic studio spotlight matching chosen 3D cosmetic color
  const stage = document.getElementById("wardrobe-skin-3d");
  if (stage) {
    stage.style.setProperty("--cos-spotlight", color);
  }

  // Render Live 6-Slot Equipped Dock under 3D Character
  const dock = document.getElementById("locker-equipped-dock");
  if (dock) {
    const slotDefs = [
      { key: "cape", label: "Cape" },
      { key: "wings", label: "Ailes" },
      { key: "hat", label: "Tête" },
      { key: "face", label: "Visage" },
      { key: "outfit", label: "Style" },
      { key: "aura", label: "Aura" },
    ];
    dock.innerHTML = slotDefs
      .map((s) => {
        const itemId = eq[s.key];
        const item = itemId ? byId[itemId] : null;
        if (!item) {
          return `<div class="dock-slot"><span class="dock-slot-lbl">${s.label}</span><span class="dock-slot-empty">—</span></div>`;
        }
        return `
        <div class="dock-slot active" style="--dock-col:${escapeHtml(color)}" title="${escapeHtml(item.name)}">
          <span class="dock-slot-lbl">${s.label}</span>
          <span class="dock-slot-val">${escapeHtml(item.name)}</span>
          <button type="button" class="dock-slot-x" onclick="unequipCosmeticSlot('${jsArg(s.key)}')" title="Retirer">✕</button>
        </div>`;
      })
      .join("");
  }

  const colorInput = document.getElementById("locker-color-input");
  if (colorInput) colorInput.value = color;
  document.querySelectorAll("#locker-color-swatches .locker-swatch").forEach((sw) => {
    sw.classList.toggle("active", (sw.dataset.lcolor || "").toLowerCase() === color.toLowerCase());
  });

  const isPresets = state.lockerCategory === "presets";
  document.getElementById("locker-grid").classList.toggle("hidden", isPresets);
  document.getElementById("locker-presets-pane").classList.toggle("hidden", !isPresets);

  if (isPresets) {
    const pGrid = document.getElementById("locker-presets-grid");
    const presets = cos.presets || [];
    if (!presets.length) {
      pGrid.innerHTML = `<div class="muted">Aucun preset sauvegardé.</div>`;
      return;
    }
    pGrid.innerHTML = presets
      .map((p) => {
        const names = Object.values(p.equipped || {})
          .filter(Boolean)
          .map((id) => byId[id]?.name || id);
        return `
        <div class="locker-preset-card">
          <div class="locker-preset-top">
            <span class="locker-preset-dot" style="background:${escapeHtml(p.color)}"></span>
            <strong class="locker-preset-name">${escapeHtml(p.name)}</strong>
            <span class="loader-badge">${names.length} item(s)</span>
          </div>
          <div class="muted" style="font-size:11.5px;min-height:30px;">${names.length ? escapeHtml(names.join(" · ")) : "Aucun cosmétique"}</div>
          <div class="btn-row" style="margin-top:auto;">
            <button class="primary-btn" style="flex:1;height:28px;font-size:11.5px;" onclick="applyCosmeticPreset('${jsArg(p.id)}')">Équiper</button>
            <button class="danger-btn" style="height:28px;padding:0 8px;" onclick="deleteCosmeticPreset('${jsArg(p.id)}')">✕</button>
          </div>
        </div>`;
      })
      .join("");
    return;
  }

  const rarityLabels = {
    signature: "K4ZOKU",
    legendary: "Légendaire",
    epic: "Épique",
    rare: "Rare",
  };
  const query = (document.getElementById("locker-search")?.value || "").trim().toLowerCase();
  const rarityFilter = document.getElementById("locker-rarity-filter")?.value || "";

  const items = (cos.catalog || []).filter((item) => {
    if (state.lockerCategory !== "all" && item.slot !== state.lockerCategory) return false;
    if (rarityFilter && item.rarity !== rarityFilter) return false;
    if (state.lockerOnlyEquipped && eq[item.slot] !== item.id) return false;
    if (query && !`${item.name} ${item.desc} ${item.slot}`.toLowerCase().includes(query)) return false;
    return true;
  });

  const grid = document.getElementById("locker-grid");
  if (!items.length) {
    grid.innerHTML = `<div class="cf-empty-row" style="grid-column:1/-1;">Aucun cosmétique trouvé pour ce filtre.</div>`;
    return;
  }

  grid.innerHTML = items
    .map((item) => {
      const isEquipped = eq[item.slot] === item.id;
      return `
      <div class="cos-card rarity-${escapeHtml(item.rarity)} ${isEquipped ? "equipped" : ""}" style="--cos-tint:${escapeHtml(color)}" onclick="toggleCosmeticItem('${jsArg(item.id)}')">
        <div class="cos-rarity-bar"></div>
        <div class="cos-card-top">
          <span class="cos-rarity-tag">${escapeHtml(rarityLabels[item.rarity] || item.rarity)}</span>
          ${isEquipped ? `<span class="cos-eq-check" title="Équipé">✓</span>` : `<span class="cos-mode-pill">3D</span>`}
        </div>
        <div class="cos-preview-stage"><img class="cos-thumb" data-cos="${escapeHtml(item.id)}" alt="" /></div>
        <div class="cos-card-name">${escapeHtml(item.name)}</div>
        <div class="cos-card-desc">${escapeHtml(item.desc)}</div>
        <div class="cos-card-cta">${isEquipped ? "Équipé" : "Équiper"}</div>
      </div>`;
    })
    .join("");
  drawCosmeticPictures(items, color);
}

/** Draw the pictures of the cards a few at a time, so that the page never freezes. */
let cosPicturesRun = 0;
function drawCosmeticPictures(items, color) {
  const run = ++cosPicturesRun;
  const byId = Object.fromEntries(items.map((i) => [i.id, i]));
  const waiting = [...document.querySelectorAll("#locker-grid img[data-cos]")];
  const step = () => {
    if (run !== cosPicturesRun) return;
    const end = performance.now() + 12;
    while (waiting.length && performance.now() < end) {
      const img = waiting.shift();
      const url = window.KzCosmetics?.picture(byId[img.dataset.cos], color);
      if (url) img.src = url;
    }
    if (waiting.length) setTimeout(step, 0);
  };
  step();
}

const BACK_COSMETICS = ["cape", "wings", "outfit_hoodie_kz"];

window.toggleCosmeticItem = async (itemId) => {
  state.cosmetics = await api().equip_cosmetic(itemId);
  syncCosmeticsTo3D();
  renderLocker();
  // Turn the character to the side where the new item shows.
  const item = (state.cosmetics.catalog || []).find((c) => c.id === itemId);
  if (item && state.cosmetics.equipped?.[item.slot] === itemId) {
    const back = BACK_COSMETICS.includes(item.slot) || BACK_COSMETICS.includes(item.id);
    document.querySelector(`[data-wcam="${back ? "back" : "iso"}"]`)?.click();
  }
};

window.unequipCosmeticSlot = async (slot) => {
  state.cosmetics = await api().unequip_cosmetic_slot(slot);
  syncCosmeticsTo3D();
  renderLocker();
};

window.applyCosmeticPreset = async (presetId) => {
  state.cosmetics = await api().apply_cosmetics_preset(presetId);
  syncCosmeticsTo3D();
  renderLocker();
  showToast("Preset K4ZOKU équipé !", "success");
};

window.deleteCosmeticPreset = async (presetId) => {
  state.cosmetics = await api().delete_cosmetics_preset(presetId);
  renderLocker();
  showToast("Preset supprimé");
};

/* ==================== STORAGE & STATS TAB ==================== */
async function loadStorage() {
  const bars = document.getElementById("storage-bars");
  bars.innerHTML = `<div class="muted">Analyse de l'espace disque...</div>`;
  try {
    const info = await api().get_storage_info();
    const stats = info.stats || {};
    document.getElementById("storage-total").textContent = `${info.total_mb} MB`;
    document.getElementById("storage-root-path").textContent = info.root_dir;
    document.getElementById("st-total-playtime").textContent = formatPlaytime(stats.total_playtime_seconds || 0);
    document.getElementById("st-instances-count").textContent = `${stats.instances_count || 0} instance(s)`;
    document.getElementById("st-mods-total").textContent = `${stats.total_mods || 0} mods`;
    document.getElementById("st-worlds-total").textContent = `${stats.total_worlds || 0} monde(s) · ${stats.total_backups || 0} backup(s)`;
    document.getElementById("st-screenshots-total").textContent = `${stats.total_screenshots || 0} captures`;
    document.getElementById("st-files-total").textContent = `${Number(info.total_files || 0).toLocaleString()} fichiers`;
    document.getElementById("st-java-count").textContent = `${info.java_count || 0} Java détecté(s)`;

    const labels = {
      instances: "Instances & Mondes",
      assets: "Assets Minecraft",
      libraries: "Librairies",
      versions: "Versions JAR",
      runtimes: "Java (Temurin)",
      skins: "Skins 3D",
      cache: "Cache temporaire",
    };
    const total = info.total_mb || 1;
    const counts = info.file_counts || {};
    bars.innerHTML = Object.entries(info.sections)
      .map(([key, mb]) => {
        const pct = Math.min(100, Math.round((mb / total) * 100));
        return `
          <div class="storage-bar-row">
            <div class="storage-bar-top">
              <span>${escapeHtml(labels[key] || key)} <span class="muted">(${counts[key] || 0} fich.)</span></span>
              <strong>${mb} MB (${pct}%)</strong>
            </div>
            <div class="progress-track"><div class="progress-fill" style="width:${pct}%"></div></div>
          </div>`;
      })
      .join("");

    const topBox = document.getElementById("storage-top-instances");
    const topList = stats.top_instances || [];
    const maxSec = Math.max(60, ...topList.map((t) => t.playtime_seconds || 0));
    topBox.innerHTML = topList.length
      ? topList
          .map((t) => {
            const pct = Math.min(100, Math.round(((t.playtime_seconds || 0) / maxSec) * 100));
            return `
              <div class="storage-bar-row">
                <div class="storage-bar-top">
                  <span>${escapeHtml(t.name)} <span class="muted">(${escapeHtml(t.mc_version)} · ${t.mods_count} mods)</span></span>
                  <strong>${formatPlaytime(t.playtime_seconds)}</strong>
                </div>
                <div class="progress-track"><div class="progress-fill" style="width:${pct}%"></div></div>
              </div>`;
          })
          .join("")
      : `<div class="muted">Aucune statistique de jeu enregistrée pour l'instant.</div>`;

    if (state.systemInfo.total_ram_mb) {
      const availGb = (state.systemInfo.avail_ram_mb / 1024).toFixed(1);
      const totalGb = (state.systemInfo.total_ram_mb / 1024).toFixed(0);
      document.getElementById("storage-sys-specs").textContent =
        `${state.systemInfo.os} · ${availGb} GB libres / ${totalGb} GB RAM · ${state.systemInfo.cpu_cores} cœurs CPU`;
    }
  } catch (err) {
    bars.innerHTML = `<div class="muted">Erreur : ${escapeHtml(err)}</div>`;
  }
}

/* ==================== SERVERS, NEWS, SETTINGS & ACCOUNTS ==================== */
function renderServers() {
  renderServersPage();
  const grid = document.getElementById("servers-grid");
  if (!state.servers.length) {
    grid.innerHTML = `<div class="muted">Aucun serveur enregistré. Clique sur "+ Serveur" pour ajouter le tien.</div>`;
    return;
  }
  grid.innerHTML = state.servers
    .map(
      (srv) => `
      <div class="server-card">
        <div class="server-top">
          <img class="server-icon" src="${escapeHtml(srv.favicon || "")}" onerror="this.style.opacity='0.2'" alt="" />
          <div style="overflow:hidden;flex:1;">
            <div class="server-name">${escapeHtml(srv.name)}</div>
            <div class="server-motd" title="${escapeHtml(srv.motd)}">${escapeHtml(srv.motd)}</div>
          </div>
          <span class="ping-badge ${srv.online ? "ping-online" : "ping-offline"}">
            ${srv.online ? `${srv.latency_ms} ms` : "OFF"}
          </span>
        </div>
        <div class="server-meta">
          <span class="muted">
            ${srv.online ? `${Number(srv.players_online).toLocaleString()} / ${Number(srv.players_max).toLocaleString()} joueurs` : escapeHtml(srv.address)}
          </span>
          <div class="btn-row">
            <button class="primary-btn" style="height:28px;padding:0 11px;font-size:11.5px;" onclick="quickJoinServer('${jsArg(srv.address)}')">Rejoindre</button>
            <button class="danger-btn" style="height:28px;padding:0 7px;" onclick="removeServer('${jsArg(srv.address)}')" title="Retirer">✕</button>
          </div>
        </div>
      </div>`
    )
    .join("");
}

function formatCompactNumber(n) {
  const num = Number(n || 0);
  if (num >= 1_000_000) return `${(num / 1_000_000).toFixed(1)}M`;
  if (num >= 1_000) return `${(num / 1_000).toFixed(1)}K`;
  return String(num);
}

/** Title and summary of a version: its first change, whose bold part is the headline. */
function releaseHeadline(item) {
  const first = item.body.split("\n").find((l) => l.startsWith("- "))?.slice(2) || "";
  const bold = first.match(/\*\*(.+?)\*\*/);
  const rest = (bold ? first.replace(bold[0], "") : first).replace(/[*`]/g, "").replace(/^[\s,;:.]+/, "");
  return {
    title: bold ? bold[1].replace(/\s*:\s*$/, "") : item.title || `KZ-Luncher v${item.version}`,
    summary: rest.charAt(0).toUpperCase() + rest.slice(1),
  };
}

function launcherNewsCard(item, idx) {
  const { title, summary } = releaseHeadline(item);
  const date = new Date(item.published);
  const day = isNaN(date) ? "" : ` · ${date.toLocaleDateString("fr-FR", { day: "numeric", month: "long" })}`;
  return `
    <article class="news-card" onclick="openLauncherNews(${idx})">
      <div class="news-thumb-wrap kz-news-thumb">
        <span class="kz-news-version">${escapeHtml(item.version)}</span>
        ${item.version === state.kzVersion ? `<span class="news-thumb-badge">Ta version</span>` : ""}
      </div>
      <div class="news-card-body">
        <div class="news-card-kicker">KZ-Luncher${escapeHtml(day)}</div>
        <div class="news-card-title" title="${escapeHtml(title)}">${escapeHtml(title)}</div>
        <div class="news-card-sub">${escapeHtml(summary)}</div>
        <div class="news-card-foot">
          <span class="muted">Notes de version</span>
          <span class="stat-link" style="font-size:11.5px;font-weight:600;">Lire &#x2192;</span>
        </div>
      </div>
    </article>`;
}

function discordNewsCard() {
  return `
    <article class="news-card" onclick="api().open_discord_invite()">
      <div class="news-thumb-wrap kz-discord-thumb">
        ${document.querySelector("#btn-join-discord svg")?.outerHTML || ""}
      </div>
      <div class="news-card-body">
        <div class="news-card-kicker">Communauté</div>
        <div class="news-card-title">Le Discord K4ZOKU</div>
        <div class="news-card-sub">Retrouve les autres joueurs, demande de l'aide ou propose une idée pour le launcher.</div>
        <div class="news-card-foot">
          <span class="muted">Ouvre ton navigateur</span>
          <span class="stat-link" style="font-size:11.5px;font-weight:600;">Rejoindre &#x2197;</span>
        </div>
      </div>
    </article>`;
}

function channelNewsCard() {
  return `
    <article class="news-card" onclick="api().open_external_url('https://www.youtube.com/@K4ZOKU.OFFICIEL')">
      <div class="news-thumb-wrap kz-youtube-thumb">
        <svg viewBox="0 0 24 24" fill="currentColor"><polygon points="7 4 20 12 7 20"/></svg>
      </div>
      <div class="news-card-body">
        <div class="news-card-kicker">YouTube</div>
        <div class="news-card-title">La chaîne K4ZOKU</div>
        <div class="news-card-sub">Retrouve toutes les vidéos et les Shorts sur la chaîne.</div>
        <div class="news-card-foot">
          <span class="muted">Ouvre ton navigateur</span>
          <span class="stat-link" style="font-size:11.5px;font-weight:600;">Voir &#x2197;</span>
        </div>
      </div>
    </article>`;
}

/** The few Markdown marks used in the release notes. */
function notesToHtml(markdown) {
  const inline = (t) => escapeHtml(t).replace(/\*\*(.+?)\*\*/g, "<strong>$1</strong>").replace(/`([^`]+)`/g, "<code>$1</code>");
  let html = "";
  let inList = false;
  for (const raw of markdown.split("\n")) {
    const line = raw.trim();
    const item = line.startsWith("- ");
    if (item !== inList) html += item ? "<ul>" : "</ul>";
    inList = item;
    if (item) html += `<li>${inline(line.slice(2))}</li>`;
    else if (/^#+ /.test(line)) html += `<h3>${inline(line.replace(/^#+ /, ""))}</h3>`;
    else if (line) html += `<p>${inline(line)}</p>`;
  }
  return html + (inList ? "</ul>" : "");
}

function renderNews() {
  const container = document.getElementById("news-grid");
  const isMods = state.newsTab === "mods";
  const isVideos = state.newsTab === "videos";

  if (!state.newsReady.has(state.newsTab)) {
    container.innerHTML = `<div class="muted" style="padding:24px;">Chargement des actualités...</div>`;
    return;
  }

  if (state.newsTab === "k4zoku") {
    container.innerHTML =
      state.kzNews.map(launcherNewsCard).join("") + discordNewsCard() + (state.kzNews.length < 2 ? channelNewsCard() : "");
    return;
  }

  if (isVideos) {
    const list = state.ytVideos.slice(0, 3);
    const videos = list
      .map(
        (v, idx) => `
        <article class="news-card" onclick="openVideoModal(${idx})">
          <div class="news-thumb-wrap">
            <img class="news-thumb-img" src="${escapeHtml(v.image)}" alt="" />
            <span class="news-thumb-badge">${escapeHtml(v.published)}</span>
            <button class="carousel-yt-play" type="button" title="Regarder">
              <svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor"><polygon points="6 4 20 12 6 20 6 4"/></svg>
            </button>
          </div>
          <div class="news-card-body">
            <div class="news-card-kicker">${escapeHtml(v.channel)}</div>
            <div class="news-card-title" title="${escapeHtml(v.title)}">${escapeHtml(v.title)}</div>
            <div class="news-card-sub">${escapeHtml(v.summary)}</div>
          </div>
        </article>`
      )
      .join("");
    container.innerHTML = videos + (list.length < 3 ? channelNewsCard() : "");
    return;
  }

  if (isMods) {
    const list = state.modNews.slice(0, 3);
    if (!list.length) {
      container.innerHTML = `<div class="muted">Mods indisponibles hors connexion.</div>`;
      return;
    }
    container.innerHTML = list
      .map(
        (m, idx) => `
        <article class="news-card" onclick="openModNewsDetail(${idx})">
          <div class="news-thumb-wrap">
            ${
              m.image
                ? `<img class="news-thumb-img" src="${escapeHtml(m.image)}" onerror="this.style.display='none'" alt="" />`
                : `<img src="${escapeHtml(m.icon_url)}" style="width:56px;height:56px;border-radius:10px;" onerror="this.style.display='none'" alt="" />`
            }
            <span class="news-thumb-badge">MC ${escapeHtml(m.latest_version || "?")}</span>
          </div>
          <div class="news-card-body">
            <div class="news-card-kicker">${escapeHtml(m.author)} · ${formatCompactNumber(m.downloads)} DL</div>
            <div class="news-card-title">${escapeHtml(m.title)}</div>
            <div class="news-card-sub">${escapeHtml(m.summary)}</div>
            <div class="news-card-foot" onclick="event.stopPropagation()">
              <span class="muted">MàJ ${escapeHtml(m.date_modified)}</span>
              <button class="primary-btn" style="height:27px;padding:0 10px;font-size:11px;" onclick="installModrinth('${jsArg(m.project_id)}', this, 'mod')">Installer</button>
            </div>
          </div>
        </article>`
      )
      .join("");
    return;
  }

  const ordered = [
    ...state.news.filter((n) => n.type === "release"),
    ...state.news.filter((n) => n.type !== "release"),
  ].slice(0, 3);

  if (!ordered.length) {
    container.innerHTML = `<div class="muted">Actualités indisponibles hors connexion.</div>`;
    return;
  }

  container.innerHTML = ordered
    .map((item) => {
      const idx = state.news.indexOf(item);
      return `
        <article class="news-card" onclick="openNewsModal(${idx})">
          <div class="news-thumb-wrap">
            <img class="news-thumb-img" src="${escapeHtml(item.image)}" onerror="this.style.display='none'" alt="" />
            <span class="news-thumb-badge">${escapeHtml(item.version)}</span>
          </div>
          <div class="news-card-body">
            <div class="news-card-kicker">${escapeHtml(item.type)} · Minecraft Java</div>
            <div class="news-card-title">${escapeHtml(item.title)}</div>
            <div class="news-card-foot">
              <span class="muted">Patch note officiel</span>
              <span class="stat-link" style="font-size:11.5px;font-weight:600;">Lire &#x2192;</span>
            </div>
          </div>
        </article>`;
    })
    .join("");
}

window.openLauncherNews = (idx) => {
  const item = state.kzNews[idx];
  if (!item) return;
  document.getElementById("modal-news-title").textContent = `KZ-Luncher v${item.version}`;
  const bodyEl = document.getElementById("modal-news-body");
  renderArticle(bodyEl, notesToHtml(item.body) || "<p>Aucune note pour cette version.</p>");
  bodyEl.insertAdjacentHTML(
    "beforeend",
    `<div style="margin-top:12px;"><button class="ghost-btn" onclick="api().open_external_url('${jsArg(item.url)}')">Voir sur GitHub &#x2197;</button></div>`
  );
  document.getElementById("modal-news").classList.remove("hidden");
};

window.openVideoModal = (idx) => {
  const v = state.ytVideos[idx];
  if (!v) return;
  document.getElementById("modal-news-title").textContent = `${v.title} — ${v.channel}`;
  const bodyEl = document.getElementById("modal-news-body");
  bodyEl.innerHTML = `
    <iframe class="yt-embed-frame"
      src="https://www.youtube-nocookie.com/embed/${encodeURIComponent(v.video_id)}?autoplay=1"
      allow="autoplay; encrypted-media; picture-in-picture" allowfullscreen></iframe>
    <div class="btn-row" style="margin-top:10px;justify-content:space-between;">
      <span class="muted">Publiée le ${escapeHtml(v.published)}</span>
      <button class="ghost-btn" onclick="api().open_external_url('${jsArg(v.url)}')">Ouvrir sur YouTube &#x2197;</button>
    </div>`;
  document.getElementById("modal-news").classList.remove("hidden");
};

window.moveCarousel = (delta) => {
  state.carouselIdx += delta;
  renderNews();
};

window.setCarousel = (idx) => {
  state.carouselIdx = idx;
  renderNews();
};

window.openModNewsDetail = (idx) => {
  const m = state.modNews[idx];
  if (!m) return;
  document.getElementById("modal-news-title").textContent = `${m.title} — par ${m.author}`;
  const bodyEl = document.getElementById("modal-news-body");
  bodyEl.innerHTML = `
    <div style="display:flex;align-items:center;gap:12px;margin-bottom:12px;">
      <img src="${escapeHtml(m.icon_url)}" style="width:52px;height:52px;border-radius:8px;" onerror="this.style.display='none'" alt="" />
      <div>
        <div style="font-size:14px;font-weight:700;color:var(--text-main);">${escapeHtml(m.title)}</div>
        <div class="muted">${formatCompactNumber(m.downloads)} téléchargements · ${formatCompactNumber(m.follows)} abonnés · MC ${escapeHtml(m.latest_version)} · MàJ ${escapeHtml(m.date_modified)}</div>
      </div>
    </div>
    <p style="margin-bottom:14px;">${escapeHtml(m.summary)}</p>
    <div class="news-chips" style="margin-bottom:14px;">
      ${(m.loaders || []).map((l) => `<span class="hero-badge">${escapeHtml(l.toUpperCase())}</span>`).join("")}
      ${(m.categories || []).map((c) => `<span class="news-chip">${escapeHtml(c)}</span>`).join("")}
    </div>
    <div class="btn-row">
      <button class="primary-btn" onclick="installModrinth('${jsArg(m.project_id)}', this, 'mod')">Installer dans l'instance active</button>
      <button class="ghost-btn" onclick="api().open_external_url('${jsArg(m.url)}')">Ouvrir sur Modrinth ↗</button>
    </div>`;
  document.getElementById("modal-news").classList.remove("hidden");
};

function renderSettings() {
  const s = state.settings;
  const ramSlider = document.getElementById("set-ram");
  if (state.systemInfo.max_alloc_mb) {
    ramSlider.max = String(state.systemInfo.max_alloc_mb);
    document.getElementById("ram-system-hint").textContent =
      `Recommandé : ${state.systemInfo.recommended_ram_mb} MB (PC : ${(state.systemInfo.total_ram_mb / 1024).toFixed(0)} GB)`;
  }
  ramSlider.value = s.ram_mb || 4096;
  document.getElementById("ram-label").textContent = `${s.ram_mb || 4096} MB`;
  document.getElementById("set-width").value = s.resolution_width || 1280;
  document.getElementById("set-height").value = s.resolution_height || 720;
  document.getElementById("set-fullscreen").checked = Boolean(s.fullscreen);
  document.getElementById("set-perf-mode").checked = Boolean(s.performance_mode);
  const compSwitch = document.getElementById("set-companion-mod");
  if (compSwitch) compSwitch.checked = s.companion_mod !== false;
  document.getElementById("set-minimize-launch").checked = Boolean(s.minimize_on_launch);
  const autoBk = document.getElementById("set-auto-backup-worlds");
  if (autoBk) autoBk.checked = Boolean(s.auto_backup_worlds);
  const syncOpt = document.getElementById("set-sync-global-options");
  if (syncOpt) syncOpt.checked = Boolean(s.sync_global_options);
  document.getElementById("set-auto-jvm").checked = s.auto_jvm_tuning !== false;
  document.getElementById("set-high-priority").checked = Boolean(s.high_priority);
  document.getElementById("set-fast-gpu").checked = s.gpu_choice === "on";
  document.getElementById("set-native-frame").checked = Boolean(s.native_window_frame);
  document.body.classList.toggle("native-frame", Boolean(s.native_window_frame));
  document.getElementById("set-lang").value = s.language || "fr";
  document.getElementById("set-discord-rpc").checked = s.discord_rpc !== false;
  document.getElementById("set-discord-app-id").value = s.discord_app_id || "";
  document.getElementById("set-github-repo").value = s.github_repo || "";
  const cosApiEl = document.getElementById("set-cosmetics-api-url");
  if (cosApiEl) cosApiEl.value = s.cosmetics_api_url || "";
  document.getElementById("set-jvm-args").value = s.jvm_args || "";
  document.getElementById("set-java-path").value = s.java_path || "";
  document.getElementById("set-azure-id").value = s.azure_client_id || "";
}

function renderAccountsModal() {
  const list = document.getElementById("accounts-list");
  const activeId = state.activeAccount?.id;
  list.innerHTML = state.accounts
    .map(
      (acc) => `
      <div class="account-row ${acc.id === activeId ? "active" : ""}">
        <div>
          <div style="font-weight:700;font-size:13px;">${escapeHtml(acc.username)}</div>
          <div class="muted">${acc.account_type === "microsoft" ? "Microsoft Officiel" : "Profil Local"}</div>
        </div>
        <div class="btn-row">
          <button class="ghost-btn" onclick="selectAccount('${jsArg(acc.id)}')">Utiliser</button>
          ${
            state.accounts.length > 1
              ? `<button class="danger-btn" onclick="removeAccount('${jsArg(acc.id)}')">✕</button>`
              : ""
          }
        </div>
      </div>`
    )
    .join("");
}

/* ==================== GAME & INSTANCE ACTIONS ==================== */
/** Asked once, before the first launch: a Windows setting never changes without the player's yes. */
async function askGpuChoice() {
  if (state.settings.gpu_choice) return;
  const yes = await askConfirm({
    title: "Utiliser ta meilleure carte graphique ?",
    text: "Certains PC, surtout les portables, ont deux cartes graphiques. KZ-Luncher peut demander à Windows de lancer Minecraft avec la plus puissante. Ça change un réglage de Windows pour Java. Tu peux revenir en arrière quand tu veux dans Paramètres.",
    okLabel: "Oui, l'utiliser",
    cancelLabel: "Non merci",
    danger: false,
  });
  try {
    state.settings = await api().update_settings({ gpu_choice: yes ? "on" : "off" });
    document.getElementById("set-fast-gpu").checked = yes;
  } catch {
    // Not saved: the launcher changes nothing and asks again next time.
  }
}

async function launchCurrent(quickJoinAddress = "") {
  const inst = getActiveInstance();
  if (!inst) return;
  if (state.isLaunching || state.isGameRunning) {
    showToast("Une session Minecraft est déjà active.", "error");
    return;
  }
  state.isLaunching = true;
  await askGpuChoice();
  renderHome();
  updateGlobalStatus("busy", "Préparation...");
  document.getElementById("launch-progress-wrap").classList.remove("hidden");
  document.getElementById("crash-banner").classList.add("hidden");
  await api().launch_game(inst.id, quickJoinAddress);
}

window.playSpecificInstance = async (id) => {
  closeAllInstanceMenus();
  await api().select_instance(id);
  state.settings.active_instance_id = id;
  renderAll();
  switchTab("home");
  await launchCurrent("");
};

window.quickJoinServer = async (address) => {
  if (!getActiveInstance()) {
    showToast("Crée d'abord une instance pour rejoindre un serveur.", "error");
    return;
  }
  if (!state.isLaunching && !state.isGameRunning) {
    switchTab("home"); // the launch progress is shown there
    showToast(`Lancement vers ${address}...`, "info");
  }
  await launchCurrent(address);
};

window.removeServer = async (address) => {
  const name = state.servers.find((s) => s.address === address)?.name || address;
  const accepted = await askConfirm({
    title: "Retirer ce serveur ?",
    text: `${name} (${address}) sera retiré de ta liste. Tu pourras le rajouter avec son adresse.`,
    okLabel: "Retirer",
  });
  if (!accepted) return;
  setServers(await api().remove_server(address));
  showToast("Serveur retiré");
};

window.openNewsModal = async (idx) => {
  const item = state.news[idx];
  if (!item) return;
  document.getElementById("modal-news-title").textContent = `${item.title} (${item.version})`;
  const bodyEl = document.getElementById("modal-news-body");
  bodyEl.innerHTML = `<div class="muted">Chargement des notes de mise à jour...</div>`;
  document.getElementById("modal-news").classList.remove("hidden");

  let rawBody = item.body || "";
  if (!rawBody && item.content_path) {
    try {
      rawBody = await api().get_patch_note_body(item.content_path);
      item.body = rawBody;
    } catch {}
  }

  renderArticle(bodyEl, rawBody || `<p>${escapeHtml(item.summary || "Aucune note disponible.")}</p>`);
};

window.selectInstance = async (id) => {
  await api().select_instance(id);
  state.settings.active_instance_id = id;
  renderAll();
};

window.openInstanceFolder = (id) => {
  closeAllInstanceMenus();
  api().open_folder(`instances/${id}`);
};

window.duplicateInstance = async (id) => {
  closeAllInstanceMenus();
  state.instances = await api().duplicate_instance(id);
  const fresh = await api().get_initial_state();
  state.settings = fresh.settings;
  renderAll();
  showToast("Instance dupliquée !", "success");
};

window.openEditInstance = (id) => {
  closeAllInstanceMenus();
  const inst = state.instances.find((i) => i.id === id);
  if (!inst) return;
  document.getElementById("edit-inst-id").value = inst.id;
  document.getElementById("edit-inst-name").value = inst.name;
  document.getElementById("edit-inst-ram").value = inst.ram_mb || 0;
  document.getElementById("edit-inst-ram").max = String(state.systemInfo.max_alloc_mb || 32768);
  document.getElementById("edit-inst-group").value = inst.group || "";
  document.getElementById("edit-inst-version").value = inst.mc_version || "1.21.4";
  document.getElementById("edit-inst-loader").value = inst.loader || "vanilla";
  const copySel = document.getElementById("edit-inst-copy-from");
  const others = state.instances.filter((i) => i.id !== inst.id);
  copySel.innerHTML = others.length
    ? others.map((o) => `<option value="${escapeHtml(o.id)}">${escapeHtml(o.name)} (${escapeHtml(o.mc_version)})</option>`).join("")
    : `<option value="">Aucune autre instance</option>`;
  state.editIcon = inst.icon || "cube";
  state.editAccent = inst.accent || "#22c55e";
  renderIconPicker("edit-inst-icons", state.editIcon, (key) => {
    state.editIcon = key;
  });
  document.querySelectorAll("[data-edit-accent]").forEach((d) => {
    d.classList.toggle("active", d.dataset.editAccent === state.editAccent);
  });
  document.getElementById("modal-edit-instance").classList.remove("hidden");
};

window.deleteInstance = async (id) => {
  closeAllInstanceMenus();
  const inst = state.instances.find((i) => i.id === id);
  if (!inst) return false;
  const accepted = await askConfirm({
    title: "Supprimer cette instance ?",
    text: `« ${inst.name} » sera supprimée avec ses mondes, ses mods, ses captures et ses sauvegardes. Cette action est définitive.`,
  });
  if (!accepted) return false;
  try {
    state.instances = await api().delete_instance(id);
  } catch (err) {
    showToast(`${err.message || err}`, "error");
    return false;
  }
  const fresh = await api().get_initial_state();
  state.settings = fresh.settings;
  renderAll();
  showToast("Instance supprimée");
  return true;
};

window.openTurboModal = (instanceId) => {
  closeAllInstanceMenus();
  const inst = state.instances.find((i) => i.id === instanceId) || getActiveInstance();
  if (!inst) return;
  document.getElementById("turbo-instance-id").value = inst.id;
  document.getElementById("turbo-instance-hint").textContent =
    `Instance : ${inst.name} (${inst.loader.toUpperCase()} ${inst.mc_version}) — tes touches et mondes sont préservés.`;
  document.getElementById("turbo-vanilla-note").textContent =
    inst.loader === "vanilla"
      ? `Convertira automatiquement "${inst.name}" de Vanilla vers Fabric ${inst.mc_version}.`
      : "";
  document.getElementById("modal-turbo").classList.remove("hidden");
};

window.exportInstancePack = async (id) => {
  closeAllInstanceMenus();
  try {
    const res = await api().export_instance_mrpack_dialog(id);
    if (res && res.exported) {
      showToast(`Exporté (.mrpack) : ${res.modrinth_files} mod(s) Modrinth + ${res.override_mods} local(aux)`, "success");
    }
  } catch (err) {
    showToast(`Erreur export : ${err}`, "error");
  }
};

window.createShortcut = async (id) => {
  closeAllInstanceMenus();
  try {
    const res = await api().create_desktop_shortcut(id);
    showToast(`Raccourci Bureau créé : ${res.name}`, "success");
  } catch (err) {
    showToast(`Erreur raccourci : ${err}`, "error");
  }
};

/* ==================== CURSEFORGE-REVISITED FULL INSTANCE WORKSPACE ==================== */
function formatLastPlayed(iso) {
  if (!iso) return "Jamais lancé";
  try {
    const dt = new Date(iso);
    if (Number.isNaN(dt.getTime())) return iso;
    return dt.toLocaleDateString("fr-FR", { day: "2-digit", month: "2-digit", year: "numeric" });
  } catch {
    return iso;
  }
}

function updateDetailTurboState() {
  const btn = document.getElementById("btn-detail-turbo");
  if (!btn) return;
  const hasTurboMods = (state.detailModsCache || []).some((m) =>
    /sodium|lithium|ferritecore/i.test(`${m.display_name || ""} ${m.filename || ""}`)
  );
  const engaged = Boolean(
    hasTurboMods || (state.turboActivatedIds && state.turboActivatedIds.has(state.managedInstanceId))
  );
  btn.classList.toggle("is-turbo-active", engaged);
  const txt = btn.querySelector(".turbo-btn-text");
  if (txt) txt.textContent = engaged ? "KZ Turbo · Actif" : "KZ Turbo";
}

/** Minecraft version KZ-Client is built for (COMPANION_MC_VERSION in companion.rs). */
const KZ_CLIENT_MC = "1.21.4";

/** Why KZ-Client cannot run with this choice, or "" when it can. */
function kzClientIssue(loader, version) {
  if (state.settings.companion_mod === false) {
    return "Désactivé pour toutes les instances dans Paramètres › Fenêtre & Client en jeu.";
  }
  if ((loader === "fabric" || loader === "quilt") && version === KZ_CLIENT_MC) return "";
  const names = { vanilla: "Vanilla", fabric: "Fabric", quilt: "Quilt", neoforge: "NeoForge", forge: "Forge" };
  return `Incompatible avec ${names[loader] || loader} ${version} : KZ-Client marche seulement avec Fabric ou Quilt en ${KZ_CLIENT_MC}.`;
}

/** Update a KZ-Client switch and its text. `prefix` is "detail" or "new-inst". */
function renderKzClientSwitch(prefix, loader, version, wanted) {
  const issue = kzClientIssue(loader, version);
  const box = document.getElementById(`${prefix}-kz`);
  box.checked = wanted && !issue;
  box.disabled = Boolean(issue);
  const note = document.getElementById(`${prefix}-kz-note`);
  note.textContent = issue || "HUD, menus aux couleurs du thème et cosmétiques en jeu. S'applique au prochain lancement.";
  note.classList.toggle("is-blocked", Boolean(issue));
}

function refreshNewInstanceKzClient() {
  renderKzClientSwitch(
    "new-inst",
    document.getElementById("new-inst-loader").value,
    document.getElementById("new-inst-version").value,
    state.newInstKzClient !== false
  );
}

function populateInstanceDetailHeader(inst) {
  if (!inst) return;
  renderKzClientSwitch("detail", inst.loader, inst.mc_version, inst.kz_client !== false);
  const activeId = state.settings.active_instance_id;
  document.getElementById("detail-inst-cover").innerHTML = renderInstanceCoverHtml(inst, true);
  document.getElementById("detail-inst-name").textContent = inst.name;
  document.getElementById("detail-inst-active-badge").classList.toggle("hidden", inst.id !== activeId);
  const ramLabel = inst.ram_mb > 0 ? `${inst.ram_mb} MB dédiés` : "RAM globale";
  const sourceLabel = inst.modpack_source ? `Modpack · ${inst.modpack_source}` : "Mon profil";
  document.getElementById("detail-inst-sub").textContent = `${sourceLabel} · ${ramLabel}`;
  document.getElementById("detail-meta-lastplayed").textContent = formatLastPlayed(inst.last_played);
  document.getElementById("detail-meta-playtime").textContent = formatPlaytime(inst.playtime_seconds);
  document.getElementById("detail-meta-mc").textContent = inst.mc_version;
  const loaderLabel =
    inst.loader && inst.loader !== "vanilla"
      ? `${inst.loader.charAt(0).toUpperCase() + inst.loader.slice(1)}${inst.loader_version ? ` - ${inst.loader_version}` : ""}`
      : "Vanilla";
  document.getElementById("detail-meta-loader").textContent = loaderLabel;
  document.getElementById("btn-detail-delete").classList.toggle("hidden", state.instances.length <= 1);
}

/** Refresh the instance page after its files changed. */
function refreshInstanceDetail(instanceId) {
  const inst = state.instances.find((i) => i.id === instanceId);
  if (!inst) return;
  populateInstanceDetailHeader(inst);
  refreshInstanceOverview(instanceId);
  if (state.detailMainTab === "content") switchDetailContentTab(state.detailContentTab || "mods");
}

/** Id of the instance whose page is on screen, or "" when there is none. */
function openInstanceId() {
  const page = document.getElementById("instance-detail-view");
  return page.offsetParent !== null ? state.managedInstanceId || "" : "";
}

async function refreshInstanceOverview(instanceId) {
  try {
    const ov = await api().get_instance_overview(instanceId);
    document.getElementById("detail-meta-disk").textContent = `${ov.disk_mb} MB`;
    document.getElementById("detail-count-content").textContent = String(ov.total_content_count || 0);
    document.getElementById("detail-count-shots").textContent = String(ov.screenshots_count || 0);
    document.getElementById("detail-count-mods").textContent = String(ov.mods_count || 0);
    document.getElementById("detail-count-datapacks").textContent = String(ov.datapacks_count || 0);
    document.getElementById("detail-count-rp").textContent = String(ov.resourcepacks_count || 0);
    document.getElementById("detail-count-shaders").textContent = String(ov.shaders_count || 0);
    document.getElementById("detail-count-worlds").textContent = String(ov.worlds_count || 0);
  } catch {}
}

window.openInstanceMods = async (id, _name = "") => {
  closeAllInstanceMenus();
  const inst = state.instances.find((i) => i.id === id);
  if (!inst) return;
  state.managedInstanceId = id;
  switchTab("instances");
  document.getElementById("instances-gallery-view").classList.add("hidden");
  document.getElementById("instance-detail-view").classList.remove("hidden");
  populateInstanceDetailHeader(inst);
  refreshInstanceOverview(id);
  switchDetailMainTab("content");
  switchDetailContentTab("mods");
};

function switchDetailMainTab(mainTab) {
  state.detailMainTab = mainTab;
  document.querySelectorAll("#detail-main-tabs .cf-ptab").forEach((b) => {
    b.classList.toggle("active", b.dataset.dtab === mainTab);
  });
  ["content", "logs", "screenshots", "options"].forEach((key) => {
    document.getElementById(`dpane-${key}`).classList.toggle("hidden", key !== mainTab);
  });
  const id = state.managedInstanceId;
  if (!id) return;
  if (mainTab === "content") switchDetailContentTab(state.detailContentTab || "mods");
  else if (mainTab === "logs") refreshInstanceLogs(id);
  else if (mainTab === "screenshots") refreshInstanceShots(id);
  else if (mainTab === "options") refreshQuickOptions(id);
}

function switchDetailContentTab(ctab) {
  state.detailContentTab = ctab;
  document.querySelectorAll("#detail-content-tabs .cf-stab").forEach((b) => {
    b.classList.toggle("active", b.dataset.ctab === ctab);
  });
  ["mods", "datapacks", "resourcepacks", "shaders", "worlds"].forEach((key) => {
    document.getElementById(`cpane-${key}`).classList.toggle("hidden", key !== ctab);
  });
  const id = state.managedInstanceId;
  if (!id) return;
  if (ctab === "mods") refreshInstanceMods(id);
  else if (ctab === "worlds") refreshInstanceWorlds(id);
  else refreshInstancePacks(id);
}

function switchInstanceMgrTab(subtab) {
  if (subtab === "options") {
    switchDetailMainTab("options");
  } else if (subtab === "worlds") {
    switchDetailMainTab("content");
    switchDetailContentTab("worlds");
  } else if (subtab === "packs") {
    switchDetailMainTab("content");
    switchDetailContentTab("resourcepacks");
  } else {
    switchDetailMainTab("content");
    switchDetailContentTab("mods");
  }
}

function renderDetailModsTable() {
  const instanceId = state.managedInstanceId;
  const container = document.getElementById("installed-mods-list");
  const query = (document.getElementById("detail-mods-search")?.value || "").trim().toLowerCase();
  const statusFilter = document.getElementById("detail-mods-filter")?.value || "all";
  const sortBy = document.getElementById("detail-mods-sort")?.value || "name";

  let mods = (state.detailModsCache || []).filter((m) => {
    if (statusFilter === "enabled" && !m.enabled) return false;
    if (statusFilter === "disabled" && m.enabled) return false;
    if (query) {
      const hay = `${m.display_name || ""} ${m.filename || ""} ${m.author || ""}`.toLowerCase();
      if (!hay.includes(query)) return false;
    }
    return true;
  });

  if (sortBy === "size") {
    mods.sort((a, b) => (b.size_kb || 0) - (a.size_kb || 0));
  } else if (sortBy === "status") {
    mods.sort((a, b) => Number(b.enabled) - Number(a.enabled) || (a.display_name || a.filename).localeCompare(b.display_name || b.filename));
  } else {
    mods.sort((a, b) => (a.display_name || a.filename).localeCompare(b.display_name || b.filename));
  }

  if (!mods.length) {
    container.innerHTML = `<div class="cf-empty-row">Aucun mod installé${query || statusFilter !== "all" ? " pour ce filtre" : ""}. Clique sur <strong>+ Ajouter du contenu</strong> pour en installer depuis Modrinth !</div>`;
    return;
  }

  container.innerHTML = mods
    .map((m) => {
      const name = m.display_name || m.filename;
      const initials = escapeHtml(name.replace(/[^a-zA-Z0-9]/g, "").slice(0, 2).toUpperCase() || "M");
      const iconHtml = m.icon_data_url
        ? `<img class="cf-mod-icon" src="${m.icon_data_url}" alt="" />`
        : `<div class="cf-mod-icon cf-mod-icon-fallback">${initials}</div>`;
      const verBadge = m.version ? `<span class="cf-ver-tag">${escapeHtml(m.version)}</span>` : "";
      return `
      <div class="cf-table-row cf-mods-grid-cols ${m.enabled ? "" : "is-disabled"}">
        <div class="cf-mod-cell">
          ${iconHtml}
          <div class="cf-mod-text">
            <div class="cf-mod-title" title="${escapeHtml(m.description || name)}">${escapeHtml(name)} ${verBadge}</div>
            <div class="cf-mod-file" title="${escapeHtml(m.filename)}">${escapeHtml(m.filename)}</div>
          </div>
        </div>
        <div class="cf-author-cell" title="${escapeHtml(m.author || "—")}">${escapeHtml(m.author || "—")}</div>
        <div style="text-align:center;">${renderEnvIcon(m.environment || "both")}</div>
        <div class="cf-size-cell">${formatModSize(m.size_kb)}</div>
        <div style="display:flex;justify-content:center;">
          <label class="cf-switch" title="${m.enabled ? "Désactiver ce mod" : "Activer ce mod"}">
            <input type="checkbox" ${m.enabled ? "checked" : ""} onchange="toggleMod('${jsArg(instanceId)}', '${jsArg(m.filename)}')" />
            <span class="cf-switch-slider"></span>
          </label>
        </div>
        <div style="display:flex;justify-content:flex-end;">
          <button class="cf-trash-btn" onclick="deleteMod('${jsArg(instanceId)}', '${jsArg(m.filename)}')" title="Supprimer ce mod">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/><path d="M10 11v6M14 11v6"/><path d="M9 6V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2"/></svg>
          </button>
        </div>
      </div>`;
    })
    .join("");
}

async function refreshInstanceMods(instanceId) {
  const container = document.getElementById("installed-mods-list");
  container.innerHTML = `<div class="cf-empty-row">Lecture des métadonnées des mods...</div>`;
  state.detailModsCache = await api().list_instance_mods(instanceId);
  renderDetailModsTable();
  updateDetailTurboState();
  refreshInstanceOverview(instanceId);
}

window.toggleMod = async (instanceId, filename) => {
  state.detailModsCache = await api().toggle_mod(instanceId, filename);
  renderDetailModsTable();
  refreshInstanceOverview(instanceId);
  state.instances = await api().list_instances();
  renderHome();
  populateInstanceDetailHeader(state.instances.find((i) => i.id === instanceId));
};

window.deleteMod = async (instanceId, filename) => {
  const accepted = await askConfirm({
    title: "Supprimer ce mod ?",
    text: `${filename} sera supprimé de l'instance. Pour l'enlever sans le perdre, désactive-le plutôt.`,
  });
  if (!accepted) return;
  state.detailModsCache = await api().delete_mod(instanceId, filename);
  renderDetailModsTable();
  refreshInstanceOverview(instanceId);
  state.instances = await api().list_instances();
  renderAll();
};

/* ==================== SERVERS PAGE ==================== */
let serversPingedAt = 0;
let pingRun = 0;
let pinging = false;
let editedServer = "";

function setServers(list) {
  pingRun++; // a ping still running would bring back the previous list
  pinging = false;
  serversPingedAt = Date.now();
  state.servers = list;
  renderServers();
}

function pingLevel(ms) {
  return ms < 80 ? "good" : ms < 160 ? "fair" : "poor";
}

function renderServersPage() {
  const servers = state.servers;
  const online = servers.filter((s) => s.online);
  const players = online.reduce((sum, s) => sum + Number(s.players_online || 0), 0);
  document.getElementById("btn-servers-refresh").disabled = pinging;
  document.getElementById("servers-summary").textContent = pinging
    ? "Actualisation…"
    : servers.length
      ? `${online.length} en ligne sur ${servers.length} · ${players.toLocaleString()} joueurs`
      : "";
  const select = document.getElementById("servers-instance");
  select.innerHTML = state.instances
    .map((i) => `<option value="${escapeHtml(i.id)}">${escapeHtml(i.name)} (${escapeHtml(i.mc_version)})</option>`)
    .join("");
  select.value = getActiveInstance()?.id || "";
  document.getElementById("servers-page").innerHTML = servers.length
    ? servers.map(serverPageCard).join("")
    : `<div class="cf-empty-row">${pinging ? "Recherche des serveurs…" : "Aucun serveur. Ajoute celui où tu joues avec tes potes."}</div>`;
}

function serverPageCard(srv) {
  const addr = `'${jsArg(srv.address)}'`;
  const fill = srv.players_max > 0 ? Math.min(100, (srv.players_online / srv.players_max) * 100) : 0;
  const star = srv.favorite ? "Retirer des favoris" : "Mettre en favori";
  return `<div class="sv-card${srv.online ? "" : " sv-off"}">
    <div class="sv-top">
      ${srv.favicon ? `<img class="sv-icon" src="${escapeHtml(srv.favicon)}" alt="" />` : `<div class="sv-icon">${escapeHtml((srv.name || "?").charAt(0).toUpperCase())}</div>`}
      <div class="sv-text">
        <div class="sv-name" title="${escapeHtml(srv.name)}">${escapeHtml(srv.name)}</div>
        <button class="sv-address" onclick="copyServerAddress(${addr})" title="Copier l'adresse">${escapeHtml(srv.address)}</button>
      </div>
      <button class="sv-star${srv.favorite ? " on" : ""}" onclick="toggleServerFavorite(${addr})" title="${star}" aria-label="${star}">
        <svg viewBox="0 0 24 24" stroke="currentColor" stroke-width="2" stroke-linejoin="round"><path d="m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2L12 17.3l-5.6 2.9 1.1-6.2L3 9.6l6.2-.9L12 3Z"/></svg>
      </button>
    </div>
    <div class="sv-motd" title="${escapeHtml(srv.motd)}">${srv.online ? escapeHtml(srv.motd) : "Ne répond pas pour le moment."}</div>
    <div class="sv-live">
      <span>${srv.online ? `<b>${Number(srv.players_online).toLocaleString()}</b> / ${Number(srv.players_max).toLocaleString()} joueurs` : "Hors ligne"}</span>
      ${srv.online ? `<span class="sv-ping sv-${pingLevel(srv.latency_ms)}">${srv.latency_ms} ms</span>` : ""}
    </div>
    <div class="sv-gauge"><i style="width:${fill}%"></i></div>
    <div class="btn-row sv-actions">
      <button class="primary-btn" onclick="quickJoinServer(${addr})">Rejoindre</button>
      <button class="ghost-btn" onclick="editServer(${addr})">Modifier</button>
      <button class="ghost-btn" onclick="removeServer(${addr})">Retirer</button>
    </div>
  </div>`;
}

window.copyServerAddress = async (address) => {
  try {
    await navigator.clipboard.writeText(address);
    showToast(`Adresse copiée : ${address}`, "success");
  } catch {
    showToast("Impossible de copier l'adresse.", "error");
  }
};

window.toggleServerFavorite = async (address) => {
  const favorite = !state.servers.find((s) => s.address === address)?.favorite;
  try {
    const saved = await api().set_server_favorite(address, favorite);
    const known = new Map(state.servers.map((s) => [s.address, s]));
    state.servers = saved.filter((s) => known.has(s.address)).map((s) => ({ ...known.get(s.address), favorite: s.favorite }));
    renderServers();
    if (pinging) refreshServers(); // the running ping still has the previous order
  } catch (err) {
    showToast(err?.message || String(err), "error");
  }
};

function openServerForm(server = null) {
  editedServer = server?.address || "";
  document.getElementById("srv-modal-title").textContent = server ? "Modifier le serveur" : "Ajouter un serveur";
  document.getElementById("btn-save-server").textContent = server ? "Enregistrer" : "Ajouter";
  document.getElementById("srv-name").value = server?.name || "";
  document.getElementById("srv-address").value = server?.address || "";
  document.getElementById("modal-add-server").classList.remove("hidden");
}

window.editServer = (address) => openServerForm(state.servers.find((s) => s.address === address));

async function saveServerForm() {
  const button = document.getElementById("btn-save-server");
  const name = document.getElementById("srv-name").value.trim();
  const address = document.getElementById("srv-address").value.trim();
  const edited = editedServer;
  button.disabled = true;
  try {
    setServers(edited ? await api().update_server(edited, name, address) : await api().add_server(name, address));
    document.getElementById("modal-add-server").classList.add("hidden");
    showToast(edited ? "Serveur modifié" : `Serveur ajouté : ${address}`, "success");
  } catch (err) {
    showToast(err?.message || String(err), "error");
  } finally {
    button.disabled = false;
  }
}

/* ==================== WORLDS PAGE ==================== */
const GAME_MODES = ["Survie", "Créatif", "Aventure", "Spectateur"];
let allWorlds = { worlds: [], removed: [] };
const openBackups = new Set();

async function loadWorlds() {
  const list = document.getElementById("worlds-list");
  if (!list.children.length) list.innerHTML = `<div class="cf-empty-row">Lecture des mondes…</div>`;
  try {
    allWorlds = await api().list_all_worlds();
  } catch (err) {
    list.innerHTML = `<div class="cf-empty-row">Impossible de lire les mondes : ${escapeHtml(err.message || String(err))}</div>`;
    return;
  }
  renderWorlds();
}

function renderWorlds() {
  const { worlds, removed } = allWorlds;
  const card = (w, gone) => {
    const key = `${w.instance_id}/${w.folder}`;
    const args = `'${jsArg(w.instance_id)}', '${jsArg(w.folder)}'`;
    const count = w.backups.length;
    const status = gone
      ? "Monde supprimé"
      : count
        ? `Dernière sauvegarde : ${escapeHtml(w.backups[0].date)}`
        : "Jamais sauvegardé";
    const details = [w.instance_name, w.mc_version, gone ? "" : GAME_MODES[w.game_type], gone ? "" : `${w.size_mb} Mo`, gone ? "" : `joué le ${w.last_modified}`];
    const rows = openBackups.has(key)
      ? w.backups
          .map(
            (b) => `<div class="wd-backup"><span>${escapeHtml(b.date)} · ${b.size_mb} Mo${b.filename.startsWith("auto_") ? " · automatique" : ""}</span>
              <button class="ghost-btn" onclick="restoreFromWorlds('${jsArg(w.instance_id)}', '${jsArg(b.filename)}')">Restaurer</button></div>`
          )
          .join("")
      : "";
    return `<div class="wd-card">
      <div class="wd-row">
        ${w.icon ? `<img class="wd-icon" src="${escapeHtml(w.icon)}" alt="" />` : `<div class="wd-icon"></div>`}
        <div class="wd-text">
          <div class="wd-name">${escapeHtml(w.name || w.folder)}${w.locked ? ` <span class="wd-open">ouvert dans Minecraft</span>` : ""}</div>
          <div class="muted">${escapeHtml(details.filter(Boolean).join(" · "))}</div>
          <div class="wd-status${!gone && !count ? " wd-warn" : ""}">${status}</div>
        </div>
        <div class="btn-row">
          ${gone ? "" : `<button class="primary-btn" onclick="quickPlayWorld(${args})">Jouer</button>
          <button class="ghost-btn" onclick="backupFromWorlds(${args})"${w.locked ? " disabled" : ""}>Sauvegarder</button>`}
          <button class="ghost-btn" onclick="toggleWorldBackups(${args})"${count ? "" : " disabled"}>Sauvegardes (${count})</button>
          ${gone ? "" : `<button class="ghost-btn" onclick="openWorldFolder('${jsArg(w.path)}')">Dossier</button>`}
        </div>
      </div>
      ${rows ? `<div class="wd-backups">${rows}</div>` : ""}
    </div>`;
  };
  document.getElementById("btn-backup-all").disabled = !worlds.length;
  document.getElementById("worlds-list").innerHTML =
    (worlds.length
      ? worlds.map((w) => card(w, false)).join("")
      : `<div class="cf-empty-row">Aucun monde pour l'instant. Crée un monde solo dans Minecraft, il apparaîtra ici.</div>`) +
    (removed.length ? `<h3 class="wd-title">Mondes supprimés, encore récupérables</h3>` + removed.map((w) => card(w, true)).join("") : "");
}

window.toggleWorldBackups = (instanceId, folder) => {
  const key = `${instanceId}/${folder}`;
  if (!openBackups.delete(key)) openBackups.add(key);
  renderWorlds();
};

window.backupFromWorlds = async (instanceId, folder) => {
  showToast(`Sauvegarde de « ${folder} »…`, "info");
  await window.backupWorld(instanceId, folder);
  await loadWorlds();
};

window.restoreFromWorlds = async (instanceId, filename) => {
  await window.restoreWorldBackup(instanceId, filename);
  await loadWorlds();
};

async function backupAllWorlds() {
  const button = document.getElementById("btn-backup-all");
  button.disabled = true;
  showToast("Sauvegarde de tous les mondes…", "info");
  let done = 0;
  const failed = [];
  for (const w of allWorlds.worlds) {
    try {
      await api().backup_world(w.instance_id, w.folder);
      done++;
    } catch (err) {
      failed.push(w.name || w.folder);
    }
  }
  if (done) showToast(`${done} monde(s) sauvegardé(s)`, "success");
  if (failed.length) showToast(`Pas sauvegardé(s) : ${failed.join(", ")}`, "error");
  await loadWorlds();
}

async function refreshInstanceWorlds(instanceId) {
  const [worlds, backups] = await Promise.all([
    api().list_worlds(instanceId),
    api().list_world_backups(instanceId).catch(() => []),
  ]);
  const container = document.getElementById("installed-worlds-list");
  if (!worlds.length) {
    container.innerHTML = `<div class="cf-empty-row">Aucun monde trouvé dans <code>saves/</code> pour cette instance.</div>`;
  } else {
    container.innerHTML = worlds
      .map(
        (w) => `
      <div class="cf-table-row cf-pack-row">
        <div class="cf-mod-cell">
          <div class="cf-mod-icon cf-mod-icon-fallback">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="9"/><path d="M2 12h20M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10Z"/></svg>
          </div>
          <div class="cf-mod-text">
            <div class="cf-mod-title">${escapeHtml(w.folder)}</div>
            <div class="cf-mod-file">${w.size_mb} MB · Modifié le ${escapeHtml(w.last_modified)}</div>
          </div>
        </div>
        <div class="btn-row">
          <button class="primary-btn" style="height:28px;padding:0 10px;" onclick="quickPlayWorld('${jsArg(instanceId)}', '${jsArg(w.folder)}')" title="Lancer directement ce monde (Quick Play)">&#x25B6; Jouer</button>
          <button class="ghost-btn" onclick="openWorldCheats('${jsArg(instanceId)}', '${jsArg(w.folder)}')">Commandes</button>
          <button class="ghost-btn" onclick="backupWorld('${jsArg(instanceId)}', '${jsArg(w.folder)}')">Backup .zip</button>
          <button class="ghost-btn" onclick="openWorldFolder('${jsArg(w.path)}')">Dossier</button>
          <button class="cf-trash-btn" onclick="deleteWorld('${jsArg(instanceId)}', '${jsArg(w.folder)}')" title="Supprimer le monde">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/></svg>
          </button>
        </div>
      </div>`
      )
      .join("");
  }

  const bkContainer = document.getElementById("installed-backups-list");
  if (bkContainer) {
    if (!backups.length) {
      bkContainer.innerHTML = `<div class="cf-empty-row">Aucune sauvegarde .zip pour le moment.</div>`;
    } else {
      bkContainer.innerHTML = backups
        .map(
          (b) => `
        <div class="cf-table-row cf-pack-row">
          <div class="cf-mod-cell">
            <div class="cf-mod-text">
              <div class="cf-mod-title">${escapeHtml(b.filename)}</div>
              <div class="cf-mod-file">${b.size_mb} MB · ${escapeHtml(b.date)}</div>
            </div>
          </div>
          <div class="btn-row">
            <button class="ghost-btn" onclick="restoreWorldBackup('${jsArg(instanceId)}', '${jsArg(b.filename)}')">Restaurer</button>
          </div>
        </div>`
        )
        .join("");
    }
  }
}

window.quickPlayWorld = async (instanceId, folder) => {
  try {
    await askGpuChoice();
    showToast(`Quick Play : lancement direct sur "${folder}"...`, "info");
    await api().launch_game(instanceId, "", folder);
  } catch (err) {
    showToast(`Erreur Quick Play : ${err}`, "error");
  }
};

window.restoreWorldBackup = async (instanceId, filename) => {
  const accepted = await askConfirm({
    title: "Restaurer cette sauvegarde ?",
    text: `Le monde actuel sera remplacé par ${filename}. Une copie du monde actuel sera ajoutée aux sauvegardes.`,
    okLabel: "Restaurer",
  });
  if (!accepted) return;
  try {
    const res = await api().restore_world_backup(instanceId, filename);
    showToast(`Backup restauré (${res.restored_files} fichiers) !`, "success");
    await refreshInstanceWorlds(instanceId);
  } catch (err) {
    showToast(`Erreur restauration : ${err.message || err}`, "error");
  }
};

window.backupWorld = async (instanceId, folder) => {
  try {
    const res = await api().backup_world(instanceId, folder);
    showToast(`Backup créé : ${res.filename} (${res.size_mb} MB)`, "success");
  } catch (err) {
    showToast(`Erreur backup : ${err}`, "error");
  }
};

window.openWorldFolder = (path) => api().open_file_location(path);

window.deleteWorld = async (instanceId, folder) => {
  const accepted = await askConfirm({
    title: "Supprimer ce monde ?",
    text: `« ${folder} » sera supprimé définitivement. Ses sauvegardes .zip sont conservées.`,
  });
  if (!accepted) return;
  try {
    await api().delete_world(instanceId, folder);
    showToast(`Monde supprimé : ${folder}`);
  } catch (err) {
    showToast(`${err.message || err}`, "error");
  }
  await refreshInstanceWorlds(instanceId);
  refreshInstanceOverview(instanceId);
};

function populateWorldCheatsModal(data, { preserveForm = false } = {}) {
  if (!preserveForm) {
    document.getElementById("wc-gametype").value = String(data.game_type ?? 0);
    document.getElementById("wc-allow-commands").checked = Boolean(data.allow_commands);
    document.getElementById("wc-keep-inv").checked = Boolean(data.keep_inventory);
    document.getElementById("wc-mob-grief").checked = data.mob_griefing !== false;
    document.getElementById("wc-daylight").checked = data.daylight_cycle !== false;
    document.getElementById("wc-weather").checked = data.weather_cycle !== false;
    document.getElementById("wc-fire").checked = data.fire_tick !== false;
  }
  const locked = Boolean(data.world_locked);
  const liveReady = Boolean(data.companion_live);
  const blocked = locked && !liveReady;
  const banner = document.getElementById("wc-lock-banner");
  const lockText = document.getElementById("wc-lock-text");
  if (banner && lockText) {
    banner.style.borderColor = blocked ? "rgba(255, 86, 86, 0.45)" : "rgba(67, 181, 129, 0.35)";
    banner.style.background = blocked ? "rgba(255, 86, 86, 0.12)" : "rgba(67, 181, 129, 0.08)";
    lockText.style.color = blocked ? "#ffb4b4" : "#b8f3d4";
    lockText.textContent = liveReady
      ? "KZ-Client actif en jeu ! Tes boutons et règles s'appliquent EN DIRECT dans ton monde Solo sans le quitter."
      : blocked
        ? "Monde actuellement ouvert sans KZ-Client ! Quitte ce monde (menu Solo), clique sur Actualiser, puis applique."
        : "Monde fermé — prêt à modifier level.dat (entre ensuite dans le monde pour voir l'effet).";
  }
  for (const id of ["btn-wc-day", "btn-wc-night", "btn-wc-clear-weather", "btn-wc-heal", "btn-wc-xp", "btn-save-world-cheats"]) {
    const btn = document.getElementById(id);
    if (btn) btn.disabled = blocked;
  }
  const stats = document.getElementById("wc-player-stats");
  if (stats) {
    stats.textContent = data.has_player
      ? `Joueur Solo : ${data.player_health}❤ · Faim ${data.player_food}/20 · Niveau XP ${data.player_xp_level}`
      : "Les stats joueur seront disponibles après ta première connexion au monde.";
  }
}

window.openWorldCheats = async (instanceId, folder) => {
  try {
    const data = await api().get_world_cheats(instanceId, folder);
    document.getElementById("wc-instance-id").value = instanceId;
    document.getElementById("wc-world-folder").value = folder;
    document.getElementById("wc-modal-title").textContent = `Commandes Solo — ${data.world_name || folder}`;
    populateWorldCheatsModal(data);
    document.getElementById("modal-world-cheats").classList.remove("hidden");
  } catch (err) {
    showToast(`Erreur lecture monde : ${err}`, "error");
  }
};

async function refreshInstancePacks(instanceId) {
  const [rps, shs, dps] = await Promise.all([
    api().list_packs(instanceId, "resourcepacks"),
    api().list_packs(instanceId, "shaderpacks"),
    api().list_packs(instanceId, "datapacks"),
  ]);
  const renderList = (items, kind, emptyMsg, iconLabel) => {
    if (!items.length) return `<div class="cf-empty-row">${emptyMsg}</div>`;
    return items
      .map(
        (p) => `
        <div class="cf-table-row cf-pack-row">
          <div class="cf-mod-cell">
            <div class="cf-mod-icon cf-mod-icon-fallback">${iconLabel}</div>
            <div class="cf-mod-text">
              <div class="cf-mod-title">${escapeHtml(p.filename)}</div>
              <div class="cf-mod-file">${formatModSize(p.size_kb)} · ${p.is_dir ? "Dossier" : "Archive"}</div>
            </div>
          </div>
          <button class="cf-trash-btn" onclick="deletePack('${jsArg(instanceId)}', '${kind}', '${jsArg(p.filename)}')" title="Supprimer">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/></svg>
          </button>
        </div>`
      )
      .join("");
  };
  document.getElementById("installed-rp-list").innerHTML = renderList(rps, "resourcepacks", "Aucun resource pack installé.", "RP");
  document.getElementById("installed-sh-list").innerHTML = renderList(shs, "shaderpacks", "Aucun shader installé.", "SH");
  document.getElementById("installed-dp-list").innerHTML = renderList(dps, "datapacks", "Aucun data pack dans datapacks/.", "DP");
}

window.deletePack = async (instanceId, kind, filename) => {
  const accepted = await askConfirm({
    title: "Supprimer ce fichier ?",
    text: `${filename} sera supprimé de l'instance.`,
  });
  if (!accepted) return;
  await api().delete_pack(instanceId, kind, filename);
  await refreshInstancePacks(instanceId);
  refreshInstanceOverview(instanceId);
  state.instances = await api().list_instances();
  renderAll();
};

async function refreshInstanceLogs(instanceId) {
  const box = document.getElementById("detail-log-box");
  const meta = document.getElementById("detail-log-meta");
  box.innerHTML = `<div class="muted">Lecture de logs/latest.log...</div>`;
  try {
    const res = await api().read_instance_latest_log(instanceId);
    if (!res.exists || !res.lines.length) {
      meta.textContent = "Aucun fichier logs/latest.log trouvé";
      box.innerHTML = `<div class="muted">Lance cette instance au moins une fois pour générer un journal Minecraft.</div>`;
      return;
    }
    meta.textContent = `logs/latest.log · ${res.total_lines} lignes · Mis à jour le ${res.updated_at}`;
    box.innerHTML = res.lines
      .map((line) => `<div class="log-line ${classifyLogLine(line)}">${escapeHtml(line)}</div>`)
      .join("");
    box.scrollTop = box.scrollHeight;
  } catch (err) {
    box.innerHTML = `<div class="log-line log-error">Erreur lecture log : ${escapeHtml(err)}</div>`;
  }
}

/** Small pictures already received, by capture. */
const shotThumbs = new Map();
const shotQueue = [];
let shotsLoading = 0;

/** Ask for the picture of each card only when it comes near the screen. */
function loadThumbnails(grid, shots) {
  const seen = new IntersectionObserver(
    (entries) => {
      for (const { target, isIntersecting } of entries) {
        if (!isIntersecting) continue;
        seen.unobserve(target);
        shotQueue.push({ card: target, shot: shots[[...grid.children].indexOf(target)] });
      }
      nextThumbnails();
    },
    { rootMargin: "300px" }
  );
  for (const card of grid.children) seen.observe(card);
}

/** Four at a time: a long gallery must not slow down a running game. */
function nextThumbnails() {
  while (shotsLoading < 4 && shotQueue.length) {
    const { card, shot } = shotQueue.shift();
    if (!card.isConnected || !shot) continue;
    shotsLoading++;
    showThumbnail(card, shot).finally(() => {
      shotsLoading--;
      nextThumbnails();
    });
  }
}

async function showThumbnail(card, shot) {
  const key = `${shot.path}|${shot.mtime}`;
  try {
    if (!shotThumbs.has(key)) shotThumbs.set(key, await api().get_screenshot(shot.path, true));
    card.querySelector("img").src = shotThumbs.get(key);
  } catch {
    card.querySelector("img").classList.add("hidden");
    card.classList.add("unreadable");
  }
}

async function refreshInstanceShots(instanceId) {
  state.detailShotsInstance = instanceId;
  const grid = document.getElementById("detail-shots-grid");
  grid.innerHTML = `<div class="muted">Chargement des captures...</div>`;
  try {
    state.detailShotsCache = await api().list_instance_screenshots(instanceId);
    if (!state.detailShotsCache.length) {
      grid.innerHTML = `<div class="cf-empty-row">Aucune capture d'écran (F2) dans cette instance pour l'instant.</div>`;
      return;
    }
    grid.innerHTML = state.detailShotsCache
      .map(
        (s, idx) => `
        <div class="screenshot-card" onclick="openInstanceShotLightbox(${idx})">
          <img alt="" />
          <div class="screenshot-overlay">
            <strong>${escapeHtml(s.filename)}</strong><br/>
            <span class="muted">${s.size_kb} KB</span>
          </div>
        </div>`
      )
      .join("");
    loadThumbnails(grid, state.detailShotsCache);
  } catch {
    grid.innerHTML = `<div class="muted">Impossible de charger les captures.</div>`;
  }
}

window.openInstanceShotLightbox = (idx) => {
  state.filteredScreenshots = state.detailShotsCache.slice();
  state.lightboxInstance = state.detailShotsInstance;
  window.openLightbox(idx);
};

/** After a capture was renamed or deleted: refresh the page it was opened from. */
async function refreshShotsPage() {
  const id = state.lightboxInstance;
  document.getElementById("modal-lightbox").classList.add("hidden");
  if (!id) return renderFilteredScreenshots();
  await Promise.all([refreshInstanceShots(id), refreshInstanceOverview(id)]);
}

async function refreshQuickOptions(instanceId) {
  const opts = await api().get_quick_options(instanceId);
  const render = Number(opts.renderDistance || 12);
  const sim = Number(opts.simulationDistance || 8);
  const fovDeg = Math.round(70 + Number(opts.fov || 0) * 40);
  const sensPct = Math.round(Number(opts.mouseSensitivity || 0.5) * 200);

  document.getElementById("qopt-render").value = String(render);
  document.getElementById("qopt-render-val").textContent = String(render);
  document.getElementById("qopt-sim").value = String(sim);
  document.getElementById("qopt-sim-val").textContent = String(sim);
  document.getElementById("qopt-fov").value = String(Math.min(110, Math.max(50, fovDeg)));
  document.getElementById("qopt-fov-val").textContent = `${fovDeg}°`;
  document.getElementById("qopt-sens").value = String(Math.min(200, Math.max(10, sensPct)));
  document.getElementById("qopt-sens-val").textContent = `${sensPct}%`;
  document.getElementById("qopt-fps").value = opts.maxFps || "144";
  document.getElementById("qopt-lang").value = opts.lang || "fr_fr";
  document.getElementById("qopt-vsync").checked = opts.enableVsync === "true";
  document.getElementById("qopt-autojump").checked = opts.autoJump === "true";
  document.getElementById("qopt-rawmouse").checked = opts.rawMouseInput !== "false";
}

window.selectAccount = async (id) => {
  const res = await api().select_account(id);
  state.activeAccount = res.active_account;
  renderAll();
  renderAccountsModal();
};

window.removeAccount = async (id) => {
  const res = await api().remove_account(id);
  state.accounts = res.accounts;
  state.activeAccount = res.active_account;
  renderAll();
  renderAccountsModal();
};

/* ==================== MODRINTH, SCREENSHOTS & CONSOLE ==================== */
async function runModrinthSearch() {
  const query = document.getElementById("modrinth-query").value.trim();
  const verChoice = document.getElementById("modrinth-version").value;
  const loaderChoice = document.getElementById("modrinth-loader").value;
  const category = document.getElementById("modrinth-category").value;
  const sortBy = document.getElementById("modrinth-sort").value;
  const inst = getActiveInstance();
  const mcVersion = verChoice === "__instance__" ? (inst ? inst.mc_version : "") : verChoice;
  const loader = loaderChoice === "__instance__" ? (inst ? inst.loader : "") : loaderChoice;

  const container = document.getElementById("modrinth-results");
  const k4Strip = document.getElementById("k4zoku-modpacks-strip");
  if (k4Strip) {
    if (state.modrinthType === "modpack") {
      k4Strip.classList.remove("hidden");
      if (!k4Strip.dataset.loaded) {
        k4Strip.dataset.loaded = "1";
        api().get_k4zoku_modpacks().then((packs) => {
          if (!Array.isArray(packs) || !packs.length) return;
          k4Strip.innerHTML = `
            <div class="kz-featured-head">
              <strong>Sélection Officielle K4ZOKU</strong>
              <span class="muted">Packs optimisés et prêts en 1 clic</span>
            </div>
            <div class="kz-featured-grid">
              ${packs
                .map(
                  (p) => `
                <div class="kz-featured-card">
                  <div class="kz-featured-top">
                    <span class="kz-featured-tag">${escapeHtml(p.tag || "K4ZOKU")}</span>
                    <span class="muted">${escapeHtml(p.mc_version || "")} · ${escapeHtml(p.loader || "fabric")}</span>
                  </div>
                  <div class="kz-featured-title">${escapeHtml(p.title)}</div>
                  <div class="kz-featured-desc">${escapeHtml(p.description || "")}</div>
                  <button class="primary-btn" style="height:28px;margin-top:8px;" onclick="installModpack('${jsArg(p.project_id)}', '${jsArg(p.title)}')">Installer en 1 clic</button>
                </div>`
                )
                .join("")}
            </div>`;
        }).catch(() => {});
      }
    } else {
      k4Strip.classList.add("hidden");
    }
  }
  container.innerHTML = `<div class="muted">Recherche sur Modrinth...</div>`;
  try {
    const [results, installedIds] = await Promise.all([
      api().search_modrinth(
        query,
        state.modrinthType,
        mcVersion,
        loader,
        category,
        sortBy
      ),
      inst && state.modrinthType !== "modpack"
        ? api().get_installed_mod_identifiers(inst.id).catch(() => [])
        : Promise.resolve([]),
    ]);
    const installedSet = new Set((installedIds || []).map((x) => String(x).toLowerCase()));
    const isInstalled = (p) => {
      if (state.modrinthType === "modpack") return false;
      const slug = (p.slug || "").toLowerCase();
      const title = (p.title || "").toLowerCase();
      const cleanSlug = slug.replace(/[^a-z0-9]/g, "");
      if (installedSet.has(slug) || installedSet.has(title) || installedSet.has(slug.replace(/-/g, "_"))) return true;
      for (const id of installedSet) {
        if (cleanSlug.length >= 4 && id.replace(/[^a-z0-9]/g, "").includes(cleanSlug)) return true;
      }
      return false;
    };
    if (!results.length) {
      container.innerHTML = `<div class="muted">Aucun résultat compatible trouvé pour ${inst?.mc_version || "cette version"}.</div>`;
      return;
    }
    container.innerHTML = results
      .map((p) => {
        const installed = isInstalled(p);
        return `
        <div class="mod-card mod-card-clickable" onclick="openModrinthDetail('${jsArg(p.project_id)}')">
          <div class="mod-header">
            <img class="mod-icon" src="${escapeHtml(p.icon_url || "")}" onerror="this.style.visibility='hidden'" alt="" />
            <div style="min-width:0;flex:1;">
              <div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap;">
                <span style="font-weight:700;font-size:13.5px;">${escapeHtml(p.title)}</span>
                ${installed ? `<span class="mod-installed-badge">Installé ✓</span>` : ""}
              </div>
              <div class="muted">par ${escapeHtml(p.author)}</div>
            </div>
          </div>
          <div class="mod-desc">${escapeHtml(p.description)}</div>
          <div class="mod-footer">
            <span class="muted">${Number(p.downloads).toLocaleString()} DL</span>
            <div class="mod-footer-actions" onclick="event.stopPropagation()">
              <button class="ghost-btn" style="padding:5px 9px;font-size:11.5px;" onclick="openModrinthDetail('${jsArg(p.project_id)}')">Versions</button>
              ${
                state.modrinthType === "modpack"
                  ? `<button class="primary-btn" onclick="installModpack('${jsArg(p.project_id)}', '${jsArg(p.title)}', this)">Installer Pack</button>`
                  : `<button class="primary-btn" ${installed ? "disabled" : ""} onclick="installModrinth('${jsArg(p.project_id)}', this)">${installed ? "Installé ✓" : "Installer"}</button>`
              }
            </div>
          </div>
        </div>`;
      })
      .join("");
  } catch (err) {
    container.innerHTML = `<div class="muted">Erreur Modrinth : ${escapeHtml(err)}</div>`;
  }
}

window.openModrinthDetail = async (projectId) => {
  const modal = document.getElementById("modal-modrinth-detail");
  const titleEl = document.getElementById("mr-det-title");
  const metaEl = document.getElementById("mr-det-meta");
  const iconEl = document.getElementById("mr-det-icon");
  const sumEl = document.getElementById("mr-det-summary");
  const linksEl = document.getElementById("mr-det-links");
  const galEl = document.getElementById("mr-det-gallery");
  const verEl = document.getElementById("mr-det-versions");

  titleEl.textContent = "Chargement...";
  metaEl.textContent = "";
  sumEl.textContent = "";
  linksEl.innerHTML = "";
  galEl.classList.add("hidden");
  galEl.innerHTML = "";
  verEl.innerHTML = `<div class="muted">Récupération des versions compatibles...</div>`;
  modal.classList.remove("hidden");

  try {
    const inst = getActiveInstance();
    const verChoice = document.getElementById("modrinth-version")?.value || "__instance__";
    const loaderChoice = document.getElementById("modrinth-loader")?.value || "__instance__";
    const mcVer = verChoice === "__instance__" ? (inst ? inst.mc_version : "") : verChoice;
    const loader = loaderChoice === "__instance__" ? (inst ? inst.loader : "") : loaderChoice;

    const d = await api().get_modrinth_project_details(projectId, mcVer, loader, state.modrinthType);
    titleEl.textContent = d.title || projectId;
    metaEl.textContent = `${Number(d.downloads || 0).toLocaleString()} téléchargements · ${Number(d.followers || 0).toLocaleString()} abonnés${d.license ? ` · ${d.license}` : ""}`;
    iconEl.src = d.icon_url || "";
    iconEl.style.visibility = d.icon_url ? "visible" : "hidden";
    sumEl.textContent = d.description || "";

    const links = [];
    if (d.project_url) links.push(`<button class="ghost-btn" onclick="api().open_external_url('${jsArg(d.project_url)}')">Page Modrinth ↗</button>`);
    if (d.source_url) links.push(`<button class="ghost-btn" onclick="api().open_external_url('${jsArg(d.source_url)}')">Code source ↗</button>`);
    if (d.wiki_url) links.push(`<button class="ghost-btn" onclick="api().open_external_url('${jsArg(d.wiki_url)}')">Wiki ↗</button>`);
    linksEl.innerHTML = links.join("");

    if (d.gallery && d.gallery.length) {
      galEl.innerHTML = d.gallery
        .map((g) => `<img src="${escapeHtml(g.url)}" title="${escapeHtml(g.title || "")}" onclick="api().open_external_url('${jsArg(g.url)}')" />`)
        .join("");
      galEl.classList.remove("hidden");
    }

    if (!d.versions || !d.versions.length) {
      verEl.innerHTML = `<div class="muted">Aucune version compatible trouvée pour MC ${escapeHtml(mcVer || "?")} (${escapeHtml(loader || "tout")}).</div>`;
    } else {
      verEl.innerHTML = d.versions
        .map((v) => {
          const vtype = (v.version_type || "release").toLowerCase();
          const btnHtml =
            state.modrinthType === "modpack"
              ? `<button class="primary-btn" onclick="installModpack('${jsArg(d.id)}', '${jsArg(d.title)}', this)">Installer Pack</button>`
              : `<button class="primary-btn" onclick="installModrinthVersion('${jsArg(v.id)}', this)">Installer</button>`;
          return `
            <div class="mr-ver-row">
              <div style="min-width:0;">
                <div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap;">
                  <strong style="font-size:13px;">${escapeHtml(v.version_number || v.name)}</strong>
                  <span class="mr-ver-tag ${escapeHtml(vtype)}">${escapeHtml(vtype)}</span>
                  <span class="muted" style="font-size:11px;">${escapeHtml(v.date_published || "")} · ${v.size_kb || 0} KB</span>
                </div>
                <div class="muted" style="font-size:11px;">${escapeHtml(v.filename || "")}</div>
              </div>
              ${btnHtml}
            </div>`;
        })
        .join("");
    }
  } catch (err) {
    verEl.innerHTML = `<div class="muted">Erreur : ${escapeHtml(err)}</div>`;
  }
};

/** Mods need a loader: offer to switch a Vanilla instance to Fabric. False when the user declines. */
async function ensureModLoader(inst, projectType) {
  if (projectType !== "mod" || inst.loader !== "vanilla") return true;
  const accepted = await askConfirm({
    title: "Passer cette instance en Fabric ?",
    text: `« ${inst.name} » est en Vanilla : les mods n'y fonctionnent pas. Tes mondes et tes réglages sont conservés.`,
    okLabel: "Passer en Fabric et installer",
    danger: false,
  });
  if (!accepted) return false;
  try {
    await api().update_instance(inst.id, { loader: "fabric" });
    state.instances = await api().list_instances();
    renderAll();
    return true;
  } catch (err) {
    showToast(`Passage en Fabric impossible : ${err.message || err}`, "error");
    return false;
  }
}

window.installModrinthVersion = async (versionId, btn) => {
  const inst = getActiveInstance();
  if (!inst) return;
  if (!(await ensureModLoader(inst, state.modrinthType))) return;
  btn.disabled = true;
  btn.textContent = "...";
  try {
    const res = await api().install_modrinth_version(versionId, inst.id, state.modrinthType);
    btn.textContent = "Installé ✓";
    state.instances = await api().list_instances();
    renderAll();
    const depNote = res.dependencies?.length ? ` (+${res.dependencies.length} dép.)` : "";
    showToast(`Installé : ${res.filename}${depNote}`, "success");
  } catch (err) {
    btn.disabled = false;
    btn.textContent = "Installer";
    showToast(`Erreur : ${err}`, "error");
  }
};

window.installModrinth = async (projectId, btn, projectType = state.modrinthType) => {
  const inst = getActiveInstance();
  if (!inst) return;
  if (!(await ensureModLoader(inst, projectType))) return;
  btn.disabled = true;
  btn.textContent = "...";
  try {
    const res = await api().install_modrinth_project(projectId, inst.id, projectType);
    btn.textContent = "Installé ✓";
    state.instances = await api().list_instances();
    renderAll();
    const depNote = res.dependencies?.length ? ` (+${res.dependencies.length} dép.)` : "";
    if (res.security_scan && !res.security_scan.safe) {
      showToast(`Alerte sécurité (${res.filename}) : ${res.security_scan.findings[0]}`, "error");
    } else {
      showToast(`Installé : ${res.filename}${depNote}`, "success");
    }
  } catch (err) {
    btn.disabled = false;
    btn.textContent = "Installer";
    showToast(`Erreur : ${err}`, "error");
  }
};

window.installModpack = async (projectId, title, btn) => {
  btn.disabled = true;
  btn.textContent = "Installation...";
  switchTab("home");
  document.getElementById("launch-progress-wrap").classList.remove("hidden");
  updateGlobalStatus("busy", `Modpack ${title}...`);
  await api().install_modpack_from_modrinth(projectId, title);
};

async function loadScreenshots() {
  const grid = document.getElementById("screenshots-grid");
  grid.innerHTML = `<div class="muted">Scan des captures d'écran...</div>`;
  state.screenshots = await api().list_screenshots();
  const filterSelect = document.getElementById("ss-filter-instance");
  const prevVal = filterSelect.value;
  const uniqueInsts = [...new Map(state.screenshots.map((s) => [s.instance_id, s.instance_name])).entries()];
  filterSelect.innerHTML =
    `<option value="">Toutes les instances (${state.screenshots.length})</option>` +
    uniqueInsts.map(([id, name]) => `<option value="${escapeHtml(id)}">${escapeHtml(name)}</option>`).join("");
  filterSelect.value = prevVal;
  renderFilteredScreenshots();
}

function renderFilteredScreenshots() {
  state.lightboxInstance = "";
  const grid = document.getElementById("screenshots-grid");
  const instFilter = document.getElementById("ss-filter-instance").value;
  const q = document.getElementById("ss-search").value.trim().toLowerCase();
  state.filteredScreenshots = state.screenshots.filter(
    (s) =>
      (!instFilter || s.instance_id === instFilter) &&
      (!q || s.filename.toLowerCase().includes(q) || s.instance_name.toLowerCase().includes(q))
  );
  if (!state.filteredScreenshots.length) {
    grid.innerHTML = `<div class="muted">Aucune capture trouvée. Appuie sur F2 dans Minecraft pour sauvegarder tes captures ici.</div>`;
    return;
  }
  grid.innerHTML = state.filteredScreenshots
    .map(
      (ss, idx) => `
      <div class="screenshot-card" onclick="openLightbox(${idx})">
        <img alt="" />
        <div class="screenshot-overlay">
          <strong>${escapeHtml(ss.instance_name)}</strong><br/>
          <span class="muted">${escapeHtml(ss.filename)} · ${ss.size_kb} KB</span>
        </div>
      </div>`
    )
    .join("");
  loadThumbnails(grid, state.filteredScreenshots);
}

window.openLightbox = (idx) => {
  const list = state.filteredScreenshots;
  if (!list.length) return;
  const safeIdx = ((idx % list.length) + list.length) % list.length;
  const ss = list[safeIdx];
  state.lightboxIdx = safeIdx;
  state.currentLightboxPath = ss.path;
  // The small picture first, then the real one as soon as it is read.
  const img = document.getElementById("lightbox-img");
  img.src = shotThumbs.get(`${ss.path}|${ss.mtime}`) || "";
  api()
    .get_screenshot(ss.path, false)
    .then((url) => {
      if (state.currentLightboxPath === ss.path) img.src = url;
    })
    .catch((err) => showToast(`Erreur : ${err.message || err}`, "error"));
  document.getElementById("lightbox-caption").textContent =
    `${ss.instance_name} — ${ss.filename} (${ss.size_kb} KB) [${safeIdx + 1}/${list.length}]`;
  document.getElementById("modal-lightbox").classList.remove("hidden");
};

function classifyLogLine(text) {
  if (text.startsWith("[KZ-Luncher]") || text.startsWith("[KZ Turbo]")) return "log-aurora";
  if (/ERROR|FATAL|Exception|Caused by:/i.test(text)) return "log-error";
  if (/WARN/i.test(text)) return "log-warn";
  return "log-info";
}

function appendLogBatch(lines) {
  const box = document.getElementById("console-output");
  const filter = document.getElementById("console-filter").value.trim().toLowerCase();
  const frag = document.createDocumentFragment();
  for (const raw of lines) {
    state.allLogs.push(raw);
    if (state.allLogs.length > 2000) state.allLogs.shift();
    if (filter && !raw.toLowerCase().includes(filter)) continue;
    const div = document.createElement("div");
    div.className = `log-line ${classifyLogLine(raw)}`;
    div.textContent = raw;
    frag.appendChild(div);
  }
  box.appendChild(frag);
  while (box.childElementCount > 1500) box.removeChild(box.firstElementChild);
  box.scrollTop = box.scrollHeight;
}

function rerenderConsole() {
  const box = document.getElementById("console-output");
  const filter = document.getElementById("console-filter").value.trim().toLowerCase();
  box.innerHTML = "";
  const frag = document.createDocumentFragment();
  for (const raw of state.allLogs) {
    if (filter && !raw.toLowerCase().includes(filter)) continue;
    const div = document.createElement("div");
    div.className = `log-line ${classifyLogLine(raw)}`;
    div.textContent = raw;
    frag.appendChild(div);
  }
  box.appendChild(frag);
  box.scrollTop = box.scrollHeight;
}

/* ==================== COMMAND PALETTE ==================== */
function getCommands() {
  const cmds = [
    { label: "Lancer l'instance active", cat: "Action", run: () => launchCurrent("") },
    { label: "Optimiser les FPS (KZ Turbo)", cat: "Turbo", run: () => window.openTurboModal(getActiveInstance()?.id) },
    { label: "Rejoindre le Discord K4ZOKU", cat: "Communauté", run: () => api().open_discord_invite() },
    { label: "Importer un modpack (.mrpack)", cat: "Modpacks", run: () => api().import_mrpack_dialog() },
    { label: "Ouvrir le dossier .kz-luncher", cat: "Système", run: () => api().open_folder("") },
    { label: "Aller à : Accueil", cat: "Navigation", run: () => switchTab("home") },
    { label: "Aller à : Instances", cat: "Navigation", run: () => switchTab("instances") },
    { label: "Aller à : Mondes", cat: "Navigation", run: () => switchTab("worlds") },
    { label: "Aller à : Serveurs", cat: "Navigation", run: () => switchTab("servers") },
    { label: "Aller à : Modrinth", cat: "Navigation", run: () => switchTab("mods") },
    { label: "Aller à : Skins 3D", cat: "Navigation", run: () => switchTab("skins") },
    { label: "Aller à : Captures", cat: "Navigation", run: () => switchTab("screenshots") },
    { label: "Aller à : Console", cat: "Navigation", run: () => switchTab("console") },
    { label: "Aller à : Stockage", cat: "Navigation", run: () => switchTab("storage") },
    { label: "Aller à : Paramètres", cat: "Navigation", run: () => switchTab("settings") },
    { label: "Thème : KZ Carbon (Vert)", cat: "Thème", run: () => applyTheme("aurora", true) },
    { label: "Thème : Crimson (Rouge)", cat: "Thème", run: () => applyTheme("crimson", true) },
    { label: "Thème : Cobalt (Bleu)", cat: "Thème", run: () => applyTheme("emerald", true) },
    { label: "Thème : Amber (Or)", cat: "Thème", run: () => applyTheme("nebula", true) },
    { label: "Thème : Monochrome", cat: "Thème", run: () => applyTheme("frost", true) },
  ];
  for (const inst of state.instances) {
    cmds.push({ label: `Sélectionner : ${inst.name} (${inst.mc_version})`, cat: "Instance", run: () => window.selectInstance(inst.id) });
  }
  return cmds;
}

function renderCmdPalette(query = "") {
  const q = query.trim().toLowerCase();
  const items = getCommands().filter((c) => !q || c.label.toLowerCase().includes(q) || c.cat.toLowerCase().includes(q));
  const list = document.getElementById("cmd-list");
  list.innerHTML = "";
  items.slice(0, 14).forEach((item) => {
    const btn = document.createElement("button");
    btn.className = "cmd-item";
    btn.innerHTML = `<span>${escapeHtml(item.label)}</span><span class="cmd-cat">${escapeHtml(item.cat)}</span>`;
    btn.onclick = () => {
      document.getElementById("modal-cmd").classList.add("hidden");
      item.run();
    };
    list.appendChild(btn);
  });
}

/* ==================== BACKEND EVENTS ==================== */
window.onBackendEvent = (eventName, payload) => {
  if (eventName === "progress") {
    const wrap = document.getElementById("launch-progress-wrap");
    wrap.classList.remove("hidden");
    const pct = payload.total > 0 ? Math.round((payload.current / payload.total) * 100) : 0;
    document.getElementById("progress-message").textContent = payload.message;
    document.getElementById("progress-percent").textContent = `${pct}%`;
    document.getElementById("progress-fill").style.width = `${pct}%`;
    updateGlobalStatus("busy", `${pct}%`);
  } else if (eventName === "logs_batch") {
    appendLogBatch(payload.lines || []);
  } else if (eventName === "game_started") {
    state.isLaunching = false;
    state.isGameRunning = true;
    document.body.classList.add("in-game-paused");
    document.getElementById("launch-progress-wrap").classList.add("hidden");
    startPlayTimer();
    renderHome();
    showToast("Minecraft lancé !", "success");
  } else if (eventName === "game_exited") {
    state.isLaunching = false;
    state.isGameRunning = false;
    document.body.classList.remove("in-game-paused");
    stopPlayTimer();
    updateGlobalStatus("idle", state.settings.language === "en" ? "Ready" : "Prêt");
    document.getElementById("launch-progress-wrap").classList.add("hidden");
    if (payload.instances) state.instances = payload.instances;
    if (payload.cosmetics) {
      state.cosmetics = payload.cosmetics;
      syncCosmeticsTo3D();
    }
    renderAll();
    if (payload.diagnosis) {
      state.lastCrashDiagnosis = payload.diagnosis;
      document.getElementById("crash-title").textContent = payload.diagnosis.title;
      document.getElementById("crash-suggestion").textContent = payload.diagnosis.suggestion;
      const actBtn = document.getElementById("btn-crash-action");
      if (payload.diagnosis.action_id && payload.diagnosis.action_label) {
        actBtn.textContent = payload.diagnosis.action_label;
        actBtn.dataset.actionId = payload.diagnosis.action_id;
        actBtn.classList.remove("hidden");
      } else {
        actBtn.classList.add("hidden");
      }
      document.getElementById("crash-banner").classList.remove("hidden");
      document.getElementById("nav-crash-dot").classList.remove("hidden");
      showToast(`Crash détecté : ${payload.diagnosis.title}`, "error");
    } else {
      showToast("Session Minecraft terminée");
    }
  } else if (eventName === "verify_done") {
    document.getElementById("launch-progress-wrap").classList.add("hidden");
    updateGlobalStatus("idle", state.settings.language === "en" ? "Ready" : "Prêt");
    showToast(`Intégrité vérifiée et réparée : ${payload.instance_name || "Instance"} ✓`, "success");
  } else if (eventName === "drag_hover") {
    if (payload.active) api().set_drop_target(openInstanceId());
    const ov = document.getElementById("drop-overlay");
    if (ov) {
      ov.classList.toggle("hidden", !payload.active);
      const sub = document.getElementById("drop-overlay-sub");
      if (sub && payload.count > 0) {
        sub.textContent = `${payload.count} fichier(s) prêt(s) — Mods (.jar), Shaders/Packs (.zip), Modpacks (.mrpack) ou Skins (.png)`;
      }
    }
  } else if (eventName === "files_dropped") {
    if (payload.instances) state.instances = payload.instances;
    if (payload.skins) {
      const known = new Set(state.skins.map((s) => s.id));
      state.skins = payload.skins;
      fitNewSkins(known).then((count) => {
        if (!count) return;
        state.previewSkinId = state.skins[0].id;
        renderSkins();
      });
    }
    renderAll();
    if (state.managedInstanceId) {
      refreshInstanceDetail(state.managedInstanceId);
    }
    const okCount = (payload.imported || []).length;
    if (okCount > 0) {
      const names = payload.imported.map((i) => i.filename).slice(0, 3).join(", ");
      showToast(`Importé (${okCount}) : ${names}`, "success");
    }
    if (payload.notices?.length) {
      showToast(payload.notices[0], "info", 8000);
    }
    if (payload.warnings?.length) {
      showToast(`Alerte sécurité : ${payload.warnings[0]}`, "error");
    }
    if (payload.errors?.length) {
      showToast(payload.errors[0], "error");
    }
  } else if (eventName === "launch_error" || eventName === "error") {
    state.isLaunching = false;
    state.isGameRunning = false;
    document.body.classList.remove("in-game-paused");
    stopPlayTimer();
    updateGlobalStatus("idle", "Prêt");
    document.getElementById("launch-progress-wrap").classList.add("hidden");
    renderHome();
    showToast(`Erreur : ${payload.message}`, "error");
  } else if (eventName === "java_installed") {
    document.getElementById("set-java-path").value = payload.path;
    document.getElementById("launch-progress-wrap").classList.add("hidden");
    updateGlobalStatus("idle", "Prêt");
    showToast(`Java ${payload.major} installé et sélectionné !`, "success");
  } else if (eventName === "fps_boost_done") {
    document.getElementById("launch-progress-wrap").classList.add("hidden");
    updateGlobalStatus("idle", "Prêt");
    if (!state.turboActivatedIds) state.turboActivatedIds = new Set();
    if (payload.instance_id) state.turboActivatedIds.add(payload.instance_id);
    if (payload.instances) state.instances = payload.instances;
    if (payload.settings) state.settings = payload.settings;
    renderAll();
    updateDetailTurboState();
    const conv = payload.upgraded_to_fabric ? " · converti en Fabric" : "";
    showToast(`Optimisation appliquée (${payload.profile} · ${payload.installed.length} mods FPS${conv}) !`, "success");
  } else if (eventName === "mods_updated") {
    document.getElementById("launch-progress-wrap").classList.add("hidden");
    updateGlobalStatus("idle", "Prêt");
    if (payload.instances) state.instances = payload.instances;
    if (payload.cosmetics) {
      state.cosmetics = payload.cosmetics;
      syncCosmeticsTo3D();
    }
    renderAll();
    if (state.managedInstanceId === payload.instance_id) refreshInstanceMods(payload.instance_id);
    const n = (payload.updated || []).length;
    showToast(n > 0 ? `${n} mod(s) mis à jour via Modrinth !` : `Tous tes mods sont déjà à jour (${payload.up_to_date}).`, "success");
  } else if (eventName === "modpack_installed") {
    document.getElementById("launch-progress-wrap").classList.add("hidden");
    updateGlobalStatus("idle", "Prêt");
    state.instances = payload.instances;
    state.settings.active_instance_id = payload.instance.id;
    renderAll();
    showToast(`Modpack "${payload.instance.name}" prêt !`, "success");
    warnAboutPackMods(payload.instance);
  } else if (eventName === "ms_login_success") {
    state.accounts = payload.accounts;
    state.activeAccount = payload.active_account;
    document.getElementById("ms-device-status").classList.add("hidden");
    renderAll();
    renderAccountsModal();
    showToast(`Connecté : ${payload.active_account.username}`, "success");
  } else if (eventName === "ms_login_error") {
    document.getElementById("ms-device-status").textContent = `Erreur : ${payload.message}`;
  }
};

/** A modpack can contain any mod: say which ones look suspicious before the first launch. */
async function warnAboutPackMods(inst) {
  const alerts = inst.security_alerts || [];
  if (!alerts.length) return;
  const shown = alerts.slice(0, 3).map((a) => `${a.filename} (${a.findings[0]})`).join(" ; ");
  const more = alerts.length > 3 ? ` ; et ${alerts.length - 3} autre(s)` : "";
  const openMods = await askConfirm({
    title: `${alerts.length} mod(s) suspect(s) dans « ${inst.name} »`,
    text: `${shown}${more}. Un mod peut agir sur tout ton PC. Ne lance ce modpack que si tu fais confiance à son auteur.`,
    okLabel: "Voir les mods",
    danger: false,
  });
  if (openMods) window.openInstanceMods(inst.id, inst.name);
}

/* ==================== ASYNC INITIAL LOADERS ==================== */
async function refreshServers() {
  const run = ++pingRun;
  pinging = true;
  renderServersPage();
  if (!state.servers.length) document.getElementById("servers-grid").innerHTML = `<div class="muted">Ping des serveurs en cours...</div>`;
  try {
    const list = await api().ping_servers();
    if (run === pingRun) setServers(list);
  } catch {
    if (run !== pingRun) return;
    pinging = false;
    renderServersPage();
    document.getElementById("servers-grid").innerHTML = `<div class="muted">Impossible de ping les serveurs.</div>`;
  }
}

async function loadNews() {
  // Each tab shows up as soon as its own source answers.
  const load = async (tab, request, store) => {
    try {
      store(await request());
    } catch {
      // The tab says that its news are unavailable.
    }
    state.newsReady.add(tab);
    if (state.newsTab === tab) renderNews();
  };
  await Promise.all([
    load("k4zoku", () => api().get_launcher_news(), (r) => {
      state.kzNews = r.items || [];
      state.kzVersion = r.current;
    }),
    load("java", () => api().get_news(), (list) => (state.news = list || [])),
    load("mods", () => api().get_trending_mods_news(), (list) => (state.modNews = list || [])),
    load("videos", () => api().get_youtube_videos(), (list) => (state.ytVideos = list || [])),
  ]);
}

async function loadMcVersionsForModal(includeSnapshots = false) {
  const select = document.getElementById("new-inst-version");
  select.innerHTML = `<option>Chargement...</option>`;
  state.mcVersions = await api().get_mc_versions(includeSnapshots);
  select.innerHTML = state.mcVersions
    .map((v) => `<option value="${escapeHtml(v.id)}">${escapeHtml(v.id)}${v.type === "snapshot" ? " (Snapshot)" : ""}</option>`)
    .join("");
  refreshNewInstanceKzClient();
}

/* ==================== EVENT WIRING ==================== */
function setupEvents() {
  document.addEventListener("click", closeAllInstanceMenus);

  // Endless animations only run while the launcher is the window in use.
  const syncBackground = () => {
    document.body.classList.toggle("in-background", document.hidden || !document.hasFocus());
  };
  window.addEventListener("focus", syncBackground);
  window.addEventListener("blur", () => setTimeout(syncBackground, 0));
  document.addEventListener("visibilitychange", syncBackground);
  syncBackground();

  // Window controls, Fluid Mode & Language toggle
  document.getElementById("btn-minimize").onclick = () => api().minimize_window();
  document.getElementById("btn-maximize").onclick = () => api().toggle_maximize();
  document.getElementById("btn-close").onclick = () => api().close_window();
  document.getElementById("btn-fluid-mode").onclick = () => {
    const next = !state.settings.performance_mode;
    applyFluidMode(next, true);
    showToast(next ? "Mode Fluide activé (0 animation)" : "Animations du launcher réactivées", "info");
  };
  document.getElementById("btn-toggle-lang").onclick = async () => {
    const next = state.settings.language === "en" ? "fr" : "en";
    state.settings = await api().update_settings({ language: next });
    document.getElementById("set-lang").value = next;
    applyLanguage(next);
  };

  // Sidebar & Discord
  document.querySelectorAll(".nav-item").forEach((btn) => {
    btn.onclick = () => {
      if (btn.dataset.tab === "instances") {
        showInstancesGallery();
      }
      switchTab(btn.dataset.tab);
    };
  });
  document.getElementById("btn-join-discord").onclick = () => api().open_discord_invite();

  // Theme switches
  document.querySelectorAll("[data-quick-theme]").forEach((btn) => {
    btn.onclick = () => applyTheme(btn.dataset.quickTheme, true);
  });
  document.querySelectorAll("[data-theme-choice]").forEach((btn) => {
    btn.onclick = () => applyTheme(btn.dataset.themeChoice, true);
  });

  // Home 3-Mode Skin Switch (Corps 3D | Tête 3D | Tête 2D)
  const setHomeSkinMode = (mode) => {
    state.homeSkinMode = mode;
    const is2D = mode === "2d";
    document.getElementById("home-skin-3d").classList.toggle("hidden", is2D);
    document.getElementById("home-skin-2d-wrap").classList.toggle("hidden", !is2D);
    document.getElementById("btn-home-mode-3d").classList.toggle("active", mode === "3d");
    document.getElementById("btn-home-mode-head3d").classList.toggle("active", mode === "head3d");
    document.getElementById("btn-home-mode-2d").classList.toggle("active", mode === "2d");
    if (!is2D && homeSkin3D) {
      homeSkin3D.setHeadOnly(mode === "head3d");
    }
  };
  document.getElementById("btn-home-mode-3d").onclick = () => setHomeSkinMode("3d");
  document.getElementById("btn-home-mode-head3d").onclick = () => setHomeSkinMode("head3d");
  document.getElementById("btn-home-mode-2d").onclick = () => setHomeSkinMode("2d");
  document.getElementById("btn-home-open-skins").onclick = () => switchTab("skins");

  // Home News Source Switcher (K4ZOKU, Java, mods, videos)
  document.querySelectorAll("#news-source-tabs .pill-btn").forEach((btn) => {
    btn.onclick = () => {
      document.querySelectorAll("#news-source-tabs .pill-btn").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      state.newsTab = btn.dataset.newsTab;
      state.carouselIdx = 0;
      renderNews();
    };
  });

  // 3D character of the skin library
  document.querySelectorAll("[data-wpose]").forEach((btn) => {
    btn.onclick = () => {
      document.querySelectorAll("[data-wpose]").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      wardrobeSkin3D.setPose(btn.dataset.wpose);
    };
  });
  document.querySelectorAll("[data-wcam]").forEach((btn) => {
    btn.onclick = () => {
      document.querySelectorAll("[data-wcam]").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      wardrobeSkin3D.setCameraPreset(btn.dataset.wcam);
    };
  });
  document.getElementById("btn-w3d-spin").onclick = (e) => {
    const next = !wardrobeSkin3D.autoRotate;
    wardrobeSkin3D.setAutoRotate(next);
    e.currentTarget.classList.toggle("active", next);
  };
  document.getElementById("btn-w3d-overlay").onclick = (e) => {
    const next = !wardrobeSkin3D.overlayVisible;
    wardrobeSkin3D.setOverlayVisible(next);
    e.currentTarget.classList.toggle("active", next);
  };
  document.getElementById("btn-w3d-bg").onclick = (e) => {
    const bgs = [
      { cls: "", label: "Fond : Sombre" },
      { cls: "bg-grid", label: "Fond : Grille" },
      { cls: "bg-sky", label: "Fond : Ciel" },
    ];
    state.w3dBgIndex = (state.w3dBgIndex + 1) % bgs.length;
    const el = document.getElementById("wardrobe-skin-3d");
    el.classList.remove("bg-grid", "bg-sky");
    if (bgs[state.w3dBgIndex].cls) el.classList.add(bgs[state.w3dBgIndex].cls);
    e.currentTarget.title = bgs[state.w3dBgIndex].label;
  };
  setupSkinLibrary();

  // Home launch & quick buttons
  document.getElementById("home-instance-select").onchange = (e) => window.selectInstance(e.target.value);
  document.getElementById("btn-play").onclick = () => launchCurrent("");
  document.getElementById("btn-stop-game").onclick = async (e) => {
    const btn = e.currentTarget;
    btn.disabled = true;
    showToast("Fermeture de Minecraft...");
    try {
      const res = await api().stop_game();
      if (!res.stopped) showToast("Minecraft n'a pas pu être arrêté.", "error");
    } finally {
      btn.disabled = false;
    }
  };
  document.getElementById("btn-hero-fps-boost").onclick = () => {
    const inst = getActiveInstance();
    if (inst) window.openTurboModal(inst.id);
  };
  document.getElementById("btn-hero-options").onclick = async () => {
    const inst = getActiveInstance();
    if (!inst) return;
    await window.openInstanceMods(inst.id, inst.name);
    switchInstanceMgrTab("options");
  };
  document.getElementById("btn-hero-manage").onclick = async () => {
    const inst = getActiveInstance();
    if (inst) await window.openInstanceMods(inst.id, inst.name);
  };
  document.getElementById("btn-open-root").onclick = () => {
    const inst = getActiveInstance();
    api().open_folder(inst ? `instances/${inst.id}` : "");
  };

  // Turbo Modal
  document.querySelectorAll("[data-turbo-profile]").forEach((row) => {
    row.onclick = () => {
      document.querySelectorAll("[data-turbo-profile]").forEach((r) => r.classList.remove("active"));
      row.classList.add("active");
      state.selectedTurboProfile = row.dataset.turboProfile;
    };
  });
  document.getElementById("btn-run-turbo").onclick = async () => {
    const instId = document.getElementById("turbo-instance-id").value;
    const installMods = document.getElementById("turbo-install-mods").checked;
    document.getElementById("modal-turbo").classList.add("hidden");
    switchTab("home");
    document.getElementById("launch-progress-wrap").classList.remove("hidden");
    updateGlobalStatus("busy", "Optimisation...");
    await api().optimize_instance(instId, state.selectedTurboProfile, installMods);
  };

  // Servers
  document.getElementById("btn-refresh-servers").onclick = refreshServers;
  document.getElementById("btn-servers-refresh").onclick = refreshServers;
  document.getElementById("btn-open-add-server").onclick = () => openServerForm();
  document.getElementById("btn-servers-add").onclick = () => openServerForm();
  document.getElementById("btn-save-server").onclick = saveServerForm;
  document.getElementById("servers-instance").onchange = async (e) => {
    const id = e.target.value;
    await api().select_instance(id);
    state.settings.active_instance_id = id;
    renderAll();
    renderServersPage();
  };

  // Modals close & Keyboard shortcuts
  document.querySelectorAll("[data-close-modal]").forEach((btn) => {
    btn.onclick = () => closeModal(document.getElementById(btn.dataset.closeModal));
  });
  document.getElementById("btn-confirm-ok").onclick = () => {
    document.getElementById("modal-confirm").classList.add("hidden");
    settleConfirm(true);
  };
  document.querySelectorAll(".modal-backdrop").forEach((bg) => {
    bg.addEventListener("click", (e) => {
      if (e.target === bg) closeModal(bg);
    });
  });

  const openCmd = () => {
    document.getElementById("modal-cmd").classList.remove("hidden");
    const input = document.getElementById("cmd-input");
    input.value = "";
    renderCmdPalette("");
    setTimeout(() => input.focus(), 20);
  };
  document.getElementById("btn-open-cmd").onclick = openCmd;
  document.getElementById("cmd-input").oninput = (e) => renderCmdPalette(e.target.value);
  window.addEventListener("keydown", (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      openCmd();
    } else if (e.key === "Escape") {
      const question = document.getElementById("modal-confirm");
      if (!question.classList.contains("hidden")) {
        closeModal(question);
        return;
      }
      document.querySelectorAll(".modal-backdrop").forEach(closeModal);
      closeAllInstanceMenus();
    }
  });

  // Create & Edit Instance Modals
  document.getElementById("btn-import-mrpack").onclick = () => api().import_mrpack_dialog();
  document.getElementById("btn-new-instance").onclick = async () => {
    state.selectedIcon = "cube";
    state.newInstKzClient = true;
    renderIconPicker("new-inst-icons", state.selectedIcon, (key) => {
      state.selectedIcon = key;
    });
    document.getElementById("modal-new-instance").classList.remove("hidden");
    await loadMcVersionsForModal(document.getElementById("new-inst-snapshots").checked);
  };
  document.getElementById("new-inst-snapshots").onchange = (e) => loadMcVersionsForModal(e.target.checked);
  document.getElementById("new-inst-version").onchange = refreshNewInstanceKzClient;
  document.getElementById("new-inst-loader").onchange = refreshNewInstanceKzClient;
  document.getElementById("new-inst-kz").onchange = (e) => {
    state.newInstKzClient = e.target.checked;
  };
  document.getElementById("detail-kz").onchange = async (e) => {
    const id = state.managedInstanceId;
    const enabled = e.target.checked;
    try {
      state.instances = await api().update_instance(id, { kz_client: enabled });
      showToast(enabled ? "KZ-Client activé pour cette instance" : "KZ-Client désactivé pour cette instance", "success");
    } catch (err) {
      showToast(`${err.message || err}`, "error");
    }
    refreshInstanceDetail(id);
  };
  document.querySelectorAll("#new-inst-accents .accent-dot").forEach((dot) => {
    dot.onclick = () => {
      document.querySelectorAll("#new-inst-accents .accent-dot").forEach((d) => d.classList.remove("active"));
      dot.classList.add("active");
      state.selectedAccent = dot.dataset.accent;
    };
  });
  document.getElementById("btn-create-instance").onclick = async () => {
    const name = document.getElementById("new-inst-name").value.trim() || "Nouvelle Instance";
    const version = document.getElementById("new-inst-version").value;
    const loader = document.getElementById("new-inst-loader").value;
    try {
      const created = await api().create_instance(
        name, version, loader, state.selectedIcon, state.selectedAccent, state.newInstKzClient !== false
      );
      state.instances = await api().list_instances();
      state.settings.active_instance_id = created.id;
      document.getElementById("modal-new-instance").classList.add("hidden");
      document.getElementById("new-inst-name").value = "";
      renderAll();
      showToast(`Instance "${created.name}" créée !`, "success");
    } catch (err) {
      showToast(`Erreur : ${err}`, "error");
    }
  };

  document.querySelectorAll("[data-edit-accent]").forEach((dot) => {
    dot.onclick = () => {
      document.querySelectorAll("[data-edit-accent]").forEach((d) => d.classList.remove("active"));
      dot.classList.add("active");
      state.editAccent = dot.dataset.editAccent;
    };
  });
  document.getElementById("btn-edit-import-logo").onclick = async () => {
    const id = document.getElementById("edit-inst-id").value;
    try {
      const res = await api().set_instance_icon_dialog(id);
      if (res && res.updated) {
        state.instances = res.instances;
        const fresh = state.instances.find((i) => i.id === id);
        if (fresh) state.editIcon = fresh.icon;
        renderAll();
        showToast("Logo personnalisé importé !", "success");
      }
    } catch (err) {
      showToast(`Erreur image : ${err}`, "error");
    }
  };
  document.getElementById("btn-save-edit-instance").onclick = async () => {
    const id = document.getElementById("edit-inst-id").value;
    const name = document.getElementById("edit-inst-name").value.trim();
    const ram_mb = Number(document.getElementById("edit-inst-ram").value) || 0;
    const group = document.getElementById("edit-inst-group").value;
    const mc_version = document.getElementById("edit-inst-version").value.trim();
    const loader = document.getElementById("edit-inst-loader").value;
    try {
      state.instances = await api().update_instance(id, {
        name,
        ram_mb,
        group,
        mc_version,
        loader,
        icon: state.editIcon,
        accent: state.editAccent,
      });
      document.getElementById("modal-edit-instance").classList.add("hidden");
      renderAll();
      showToast("Instance mise à jour", "success");
    } catch (err) {
      showToast(err.message, "error", 6000);
    }
  };
  document.getElementById("btn-edit-copy-keybinds").onclick = async () => {
    const targetId = document.getElementById("edit-inst-id").value;
    const sourceId = document.getElementById("edit-inst-copy-from").value;
    if (!sourceId || !targetId) return;
    try {
      const res = await api().copy_instance_keybinds(sourceId, targetId);
      showToast(`Copié : ${(res.copied || []).join(", ")} ✓`, "success");
    } catch (err) {
      showToast(`Erreur : ${err}`, "error");
    }
  };
  document.getElementById("btn-import-external").onclick = async () => {
    try {
      const res = await api().import_external_instance_dialog();
      if (res && res.imported) {
        state.instances = res.instances || (await api().list_instances());
        renderAll();
        showToast(`Instance importée : ${res.instance?.name || "OK"} !`, "success");
      }
    } catch (err) {
      showToast(`Erreur import : ${err}`, "error");
    }
  };
  document.addEventListener("click", () => hideInstanceContextMenu());
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") hideInstanceContextMenu();
  });

  // Instances Gallery Toolbar (Search, Filter, Sort, Grid/List)
  document.getElementById("instances-search").oninput = renderInstances;
  document.getElementById("instances-loader-filter").onchange = renderInstances;
  document.getElementById("instances-sort").onchange = renderInstances;
  document.getElementById("btn-instances-view-grid").onclick = () => {
    state.instancesView = "grid";
    document.getElementById("btn-instances-view-grid").classList.add("active");
    document.getElementById("btn-instances-view-list").classList.remove("active");
    renderInstances();
  };
  document.getElementById("btn-instances-view-list").onclick = () => {
    state.instancesView = "list";
    document.getElementById("btn-instances-view-list").classList.add("active");
    document.getElementById("btn-instances-view-grid").classList.remove("active");
    renderInstances();
  };

  // Full-Page Instance Detail Workspace Controls
  document.getElementById("btn-inst-back").onclick = showInstancesGallery;
  document.getElementById("detail-inst-cover").onclick = () => {
    if (state.managedInstanceId) window.openEditInstance(state.managedInstanceId);
  };
  document.getElementById("btn-detail-edit").onclick = () => {
    if (state.managedInstanceId) window.openEditInstance(state.managedInstanceId);
  };
  document.getElementById("btn-detail-folder").onclick = () => {
    if (state.managedInstanceId) window.openInstanceFolder(state.managedInstanceId);
  };
  document.getElementById("btn-detail-export").onclick = () => {
    if (state.managedInstanceId) window.exportInstancePack(state.managedInstanceId);
  };
  document.getElementById("btn-detail-shortcut").onclick = () => {
    if (state.managedInstanceId) window.createShortcut(state.managedInstanceId);
  };
  document.getElementById("btn-detail-duplicate").onclick = () => {
    if (state.managedInstanceId) window.duplicateInstance(state.managedInstanceId);
  };
  document.getElementById("btn-detail-delete").onclick = async () => {
    if (!state.managedInstanceId) return;
    if (await window.deleteInstance(state.managedInstanceId)) showInstancesGallery();
  };
  document.getElementById("btn-detail-play").onclick = () => {
    if (state.managedInstanceId) window.playSpecificInstance(state.managedInstanceId);
  };
  document.getElementById("btn-detail-turbo").onclick = (e) => {
    const btn = e.currentTarget;
    btn.classList.remove("is-clicking");
    void btn.offsetWidth;
    btn.classList.add("is-clicking");
    setTimeout(() => btn.classList.remove("is-clicking"), 550);
    if (state.managedInstanceId) window.openTurboModal(state.managedInstanceId);
  };
  document.getElementById("btn-detail-verify").onclick = async () => {
    if (!state.managedInstanceId) return;
    document.getElementById("launch-progress-wrap").classList.remove("hidden");
    updateGlobalStatus("busy", "Vérification SHA-1...");
    await api().verify_instance_files(state.managedInstanceId);
  };
  document.getElementById("btn-crash-action").onclick = async () => {
    const actionId = document.getElementById("btn-crash-action").dataset.actionId || "";
    const inst = getActiveInstance();
    if (actionId === "bump_ram") {
      const maxAlloc = state.systemInfo?.max_alloc_mb || 8192;
      const targetRam = Math.min(maxAlloc, 6144);
      state.settings = await api().update_settings({ ram_mb: targetRam });
      renderSettings();
      showToast(`RAM augmentée à ${targetRam} MB ! Relance le jeu.`, "success");
    } else if (actionId === "install_java21") {
      document.getElementById("launch-progress-wrap").classList.remove("hidden");
      updateGlobalStatus("busy", "Installation Java 21...");
      await api().install_java(21);
    } else if (actionId === "install_fabric_api" && inst) {
      try {
        const res = await api().install_modrinth_project("fabric-api", inst.id, "mod");
        state.instances = await api().list_instances();
        renderAll();
        showToast(`Fabric API installé (${res.filename}) !`, "success");
      } catch (err) {
        showToast(`Erreur Fabric API : ${err}`, "error");
      }
    } else if (actionId === "apply_stream_profile" && inst) {
      document.getElementById("launch-progress-wrap").classList.remove("hidden");
      await api().optimize_instance(inst.id, "stream", false);
    } else if (actionId === "open_mods" && inst) {
      openInstanceMods(inst.id);
    } else if (actionId === "verify_files" && inst) {
      document.getElementById("launch-progress-wrap").classList.remove("hidden");
      updateGlobalStatus("busy", "Vérification SHA-1...");
      await api().verify_instance_files(inst.id);
    }
  };
  document.getElementById("btn-crash-copy-discord").onclick = () => {
    const inst = getActiveInstance();
    const diag = state.lastCrashDiagnosis || {};
    const tail = state.allLogs.slice(-30).join("\n");
    const report = [
      `**Rapport de Crash KZ-Luncher v2.3**`,
      `- Instance : ${inst?.name || "?"} (MC ${inst?.mc_version || "?"} / ${inst?.loader || "?"})`,
      `- Diagnostic : ${diag.title || "Inconnu"} (code ${diag.exit_code ?? "?"})`,
      `- RAM allouée : ${state.settings.ram_mb || 4096} MB`,
      "```log",
      tail || "(aucun log)",
      "```",
    ].join("\n");
    navigator.clipboard?.writeText(report);
    showToast("Rapport de crash copié (prêt à coller sur Discord) !", "success");
  };

  document.querySelectorAll("#detail-main-tabs .cf-ptab").forEach((btn) => {
    btn.onclick = () => switchDetailMainTab(btn.dataset.dtab);
  });
  document.querySelectorAll("#detail-content-tabs .cf-stab").forEach((btn) => {
    btn.onclick = () => switchDetailContentTab(btn.dataset.ctab);
  });

  const browseModrinthForManaged = async (ptype) => {
    if (state.managedInstanceId) {
      await window.selectInstance(state.managedInstanceId);
    }
    state.modrinthType = ptype;
    document.querySelectorAll("#tab-mods .pill-btn").forEach((b) => {
      b.classList.toggle("active", b.dataset.ptype === ptype);
    });
    switchTab("mods");
    runModrinthSearch();
  };
  document.getElementById("btn-im-browse-mods").onclick = () => {
    const map = { resourcepacks: "resourcepack", shaders: "shader" };
    browseModrinthForManaged(map[state.detailContentTab] || "mod");
  };
  document.getElementById("btn-detail-browse-rp").onclick = () => browseModrinthForManaged("resourcepack");
  document.getElementById("btn-detail-browse-sh").onclick = () => browseModrinthForManaged("shader");

  document.getElementById("detail-mods-search").oninput = renderDetailModsTable;
  document.getElementById("detail-mods-filter").onchange = renderDetailModsTable;
  document.getElementById("detail-mods-sort").onchange = renderDetailModsTable;
  document.getElementById("btn-detail-open-mods").onclick = () => {
    if (state.managedInstanceId) api().open_folder(`instances/${state.managedInstanceId}/mods`);
  };
  document.getElementById("btn-detail-open-dp").onclick = () => {
    if (state.managedInstanceId) api().open_folder(`instances/${state.managedInstanceId}/datapacks`);
  };
  document.getElementById("btn-detail-open-rp").onclick = () => {
    if (state.managedInstanceId) api().open_folder(`instances/${state.managedInstanceId}/resourcepacks`);
  };
  document.getElementById("btn-detail-open-sh").onclick = () => {
    if (state.managedInstanceId) api().open_folder(`instances/${state.managedInstanceId}/shaderpacks`);
  };
  document.getElementById("btn-backup-all").onclick = backupAllWorlds;
  document.getElementById("btn-detail-open-saves").onclick = () => {
    if (state.managedInstanceId) api().open_folder(`instances/${state.managedInstanceId}/saves`);
  };
  document.getElementById("btn-detail-open-backups").onclick = () => {
    if (state.managedInstanceId) api().open_folder(`instances/${state.managedInstanceId}/backups`);
  };
  document.getElementById("btn-detail-refresh-log").onclick = () => {
    if (state.managedInstanceId) refreshInstanceLogs(state.managedInstanceId);
  };
  document.getElementById("btn-detail-open-logs").onclick = () => {
    if (state.managedInstanceId) api().open_folder(`instances/${state.managedInstanceId}/logs`);
  };
  document.getElementById("btn-detail-refresh-shots").onclick = () => {
    if (state.managedInstanceId) refreshInstanceShots(state.managedInstanceId);
  };
  document.getElementById("btn-detail-open-shots").onclick = () => {
    if (state.managedInstanceId) api().open_folder(`instances/${state.managedInstanceId}/screenshots`);
  };

  document.getElementById("btn-update-mods").onclick = async () => {
    if (!state.managedInstanceId) return;
    document.getElementById("launch-progress-wrap").classList.remove("hidden");
    updateGlobalStatus("busy", "MàJ Mods...");
    await api().update_instance_mods(state.managedInstanceId);
  };
  document.getElementById("btn-scan-mods").onclick = async () => {
    if (!state.managedInstanceId) return;
    const results = await api().scan_instance_mods(state.managedInstanceId);
    const alerts = results.filter((r) => !r.safe);
    showToast(
      alerts.length ? `Alerte sur ${alerts[0].filename} : ${alerts[0].findings[0]}` : `Scan propre : ${results.length} mod(s) vérifié(s).`,
      alerts.length ? "error" : "success"
    );
  };
  const conflictsBtn = document.getElementById("btn-check-conflicts");
  if (conflictsBtn) {
    conflictsBtn.onclick = async () => {
      if (!state.managedInstanceId) return;
      try {
        const list = await api().check_instance_conflicts(state.managedInstanceId);
        if (!Array.isArray(list) || !list.length) {
          showToast("Aucun conflit ni doublon détecté !", "success");
          return;
        }
        const summary = list.map((c) => `• ${c.title}\n  ${c.detail}`).join("\n");
        if (confirm(`${list.length} conflit(s) détecté(s) :\n\n${summary}\n\nDésactiver automatiquement les fichiers en conflit ?`)) {
          const res = await api().fix_instance_conflicts(state.managedInstanceId);
          const count = (res.disabled || []).length;
          showToast(`${count} mod(s) en conflit désactivé(s) !`, "success");
          if (typeof refreshInstanceMods === "function") await refreshInstanceMods(state.managedInstanceId);
        }
      } catch (err) {
        showToast(`Erreur conflits : ${err}`, "error");
      }
    };
  }

  // Quick Options sliders & save
  document.getElementById("qopt-render").oninput = (e) => (document.getElementById("qopt-render-val").textContent = e.target.value);
  document.getElementById("qopt-sim").oninput = (e) => (document.getElementById("qopt-sim-val").textContent = e.target.value);
  document.getElementById("qopt-fov").oninput = (e) => (document.getElementById("qopt-fov-val").textContent = `${e.target.value}°`);
  document.getElementById("qopt-sens").oninput = (e) => (document.getElementById("qopt-sens-val").textContent = `${e.target.value}%`);
  document.getElementById("btn-save-qopts").onclick = async () => {
    if (!state.managedInstanceId) return;
    const fovFloat = ((Number(document.getElementById("qopt-fov").value) - 70) / 40).toFixed(2);
    const sensFloat = (Number(document.getElementById("qopt-sens").value) / 200).toFixed(2);
    await api().save_quick_options(state.managedInstanceId, {
      renderDistance: document.getElementById("qopt-render").value,
      simulationDistance: document.getElementById("qopt-sim").value,
      maxFps: document.getElementById("qopt-fps").value,
      lang: document.getElementById("qopt-lang").value,
      fov: fovFloat,
      mouseSensitivity: sensFloat,
      enableVsync: document.getElementById("qopt-vsync").checked ? "true" : "false",
      autoJump: document.getElementById("qopt-autojump").checked ? "true" : "false",
      rawMouseInput: document.getElementById("qopt-rawmouse").checked ? "true" : "false",
    });
    showToast("options.txt sauvegardé !", "success");
  };

  // Singleplayer World Cheats Modal (level.dat NBT)
  const applyWorldCheatAction = async (extraUpdates, toastMsg, { preserveForm = false } = {}) => {
    const instId = document.getElementById("wc-instance-id").value;
    const folder = document.getElementById("wc-world-folder").value;
    if (!instId || !folder) return;
    try {
      const updated = await api().save_world_cheats(instId, folder, extraUpdates);
      populateWorldCheatsModal(updated, { preserveForm });
      showToast(toastMsg, "success");
    } catch (err) {
      showToast(`Erreur : ${err}`, "error");
    }
  };
  document.getElementById("btn-wc-refresh").onclick = async () => {
    const instId = document.getElementById("wc-instance-id").value;
    const folder = document.getElementById("wc-world-folder").value;
    if (!instId || !folder) return;
    try {
      const data = await api().get_world_cheats(instId, folder);
      populateWorldCheatsModal(data);
    } catch (err) {
      showToast(`Erreur : ${err}`, "error");
    }
  };
  document.getElementById("btn-wc-day").onclick = () => applyWorldCheatAction({ day_time: 1000 }, "Heure réglée sur le Jour !", { preserveForm: true });
  document.getElementById("btn-wc-night").onclick = () => applyWorldCheatAction({ day_time: 13000 }, "Heure réglée sur la Nuit !", { preserveForm: true });
  document.getElementById("btn-wc-clear-weather").onclick = () => applyWorldCheatAction({ clear_weather: true }, "Météo remise au clair !", { preserveForm: true });
  document.getElementById("btn-wc-heal").onclick = () => applyWorldCheatAction({ heal_player: true }, "Joueur soigné (20❤ + Faim) !", { preserveForm: true });
  document.getElementById("btn-wc-xp").onclick = () => applyWorldCheatAction({ add_xp_levels: 30 }, "+30 niveaux d'XP ajoutés !", { preserveForm: true });
  document.getElementById("btn-save-world-cheats").onclick = () =>
    applyWorldCheatAction(
      {
        game_type: Number(document.getElementById("wc-gametype").value),
        allow_commands: document.getElementById("wc-allow-commands").checked,
        keep_inventory: document.getElementById("wc-keep-inv").checked,
        mob_griefing: document.getElementById("wc-mob-grief").checked,
        daylight_cycle: document.getElementById("wc-daylight").checked,
        weather_cycle: document.getElementById("wc-weather").checked,
        fire_tick: document.getElementById("wc-fire").checked,
      },
      "Commandes & règles appliquées sur le monde !"
    );

  // Skins / K4ZOKU Cosmetic Locker Mode & Controls
  document.querySelectorAll("#skins-mode-tabs .pill-btn").forEach((btn) => {
    btn.onclick = () => {
      state.skinsMode = btn.dataset.smode;
      document.getElementById("skins-layout").dataset.mode = state.skinsMode;
      document.querySelectorAll("#skins-mode-tabs .pill-btn").forEach((b) => b.classList.toggle("active", b === btn));
      document.getElementById("skins-wardrobe-pane").classList.toggle("hidden", state.skinsMode !== "wardrobe");
      document.getElementById("skins-locker-pane").classList.toggle("hidden", state.skinsMode !== "locker");
      if (state.skinsMode === "locker") renderLocker();
    };
  });
  document.querySelectorAll("#locker-cat-tabs .locker-rail-btn").forEach((btn) => {
    btn.onclick = () => {
      state.lockerCategory = btn.dataset.lcat;
      document.querySelectorAll("#locker-cat-tabs .locker-rail-btn").forEach((b) => b.classList.toggle("active", b === btn));
      renderLocker();
    };
  });
  document.getElementById("locker-search").oninput = renderLocker;
  document.getElementById("locker-rarity-filter").onchange = renderLocker;
  document.getElementById("btn-locker-only-equipped").onclick = (e) => {
    state.lockerOnlyEquipped = !state.lockerOnlyEquipped;
    e.currentTarget.classList.toggle("active", state.lockerOnlyEquipped);
    renderLocker();
  };
  document.querySelectorAll("#locker-color-swatches .locker-swatch").forEach((sw) => {
    sw.onclick = async () => {
      state.cosmetics = await api().set_cosmetics_color(sw.dataset.lcolor);
      syncCosmeticsTo3D();
      renderLocker();
    };
  });
  document.getElementById("locker-color-input").onchange = async (e) => {
    state.cosmetics = await api().set_cosmetics_color(e.target.value);
    syncCosmeticsTo3D();
    renderLocker();
  };
  document.getElementById("btn-locker-clear").onclick = async () => {
    state.cosmetics = await api().clear_cosmetics();
    syncCosmeticsTo3D();
    renderLocker();
    showToast("Tous les cosmétiques ont été retirés");
  };
  document.getElementById("btn-locker-save-preset").onclick = async () => {
    const input = document.getElementById("locker-preset-name");
    const name = input.value.trim() || `Tenue K4ZOKU`;
    state.cosmetics = await api().save_cosmetics_preset(name);
    input.value = "";
    renderLocker();
    showToast(`Preset "${name}" sauvegardé !`, "success");
  };

  // Modrinth
  document.querySelectorAll("#tab-mods .pill-btn").forEach((btn) => {
    btn.onclick = () => {
      document.querySelectorAll("#tab-mods .pill-btn").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      state.modrinthType = btn.dataset.ptype;
      runModrinthSearch();
    };
  });
  document.getElementById("btn-search-modrinth").onclick = runModrinthSearch;
  document.getElementById("modrinth-version").onchange = runModrinthSearch;
  document.getElementById("modrinth-loader").onchange = runModrinthSearch;
  document.getElementById("modrinth-category").onchange = runModrinthSearch;
  document.getElementById("modrinth-sort").onchange = runModrinthSearch;
  document.getElementById("modrinth-query").addEventListener("keydown", (e) => {
    if (e.key === "Enter") runModrinthSearch();
  });

  // Screenshots & Upgraded Lightbox
  document.getElementById("btn-refresh-screenshots").onclick = loadScreenshots;
  document.getElementById("ss-filter-instance").onchange = renderFilteredScreenshots;
  document.getElementById("ss-search").oninput = renderFilteredScreenshots;
  document.getElementById("btn-lightbox-prev").onclick = () => window.openLightbox(state.lightboxIdx - 1);
  document.getElementById("btn-lightbox-next").onclick = () => window.openLightbox(state.lightboxIdx + 1);
  document.getElementById("btn-lightbox-copy").onclick = async () => {
    if (!state.currentLightboxPath) return;
    try {
      await api().copy_screenshot_clipboard(state.currentLightboxPath);
      showToast("Capture copiée ! Colle-la directement sur Discord (Ctrl+V).", "success");
    } catch (err) {
      showToast(`Copie impossible : ${err.message || err}`, "error");
    }
  };
  document.getElementById("btn-lightbox-rename").onclick = async () => {
    const ss = state.filteredScreenshots[state.lightboxIdx];
    if (!ss) return;
    const nextName = window.prompt("Nouveau nom de la capture :", ss.filename);
    if (!nextName || nextName.trim() === ss.filename) return;
    try {
      state.screenshots = await api().rename_screenshot(ss.path, nextName.trim());
      await refreshShotsPage();
      showToast("Capture renommée !", "success");
    } catch (err) {
      showToast(`Erreur : ${err.message || err}`, "error");
    }
  };
  document.getElementById("btn-lightbox-delete").onclick = async () => {
    const path = state.currentLightboxPath;
    if (!path) return;
    const accepted = await askConfirm({
      title: "Supprimer cette capture ?",
      text: "L'image sera supprimée définitivement.",
    });
    if (!accepted) return;
    try {
      state.screenshots = await api().delete_screenshot(path);
      await refreshShotsPage();
      showToast("Capture supprimée");
    } catch (err) {
      showToast(`Suppression impossible : ${err.message || err}`, "error");
    }
  };
  document.getElementById("btn-lightbox-folder").onclick = () => {
    if (state.currentLightboxPath) api().open_file_location(state.currentLightboxPath);
  };

  // Console
  document.getElementById("console-filter").oninput = rerenderConsole;
  document.getElementById("btn-clear-logs").onclick = () => {
    state.allLogs = [];
    document.getElementById("console-output").innerHTML = "";
  };
  document.getElementById("btn-copy-logs").onclick = () => {
    navigator.clipboard?.writeText(state.allLogs.join("\n"));
    showToast("Logs copiés", "success");
  };
  document.getElementById("btn-dismiss-crash").onclick = () => {
    document.getElementById("crash-banner").classList.add("hidden");
  };

  // Storage & System
  document.getElementById("btn-refresh-storage").onclick = loadStorage;
  document.getElementById("btn-clear-cache").onclick = async () => {
    await api().clear_launcher_cache();
    await loadStorage();
    showToast("Cache temporaire vidé !", "success");
  };
  document.querySelectorAll("[data-open-sub]").forEach((btn) => {
    btn.onclick = () => api().open_folder(btn.dataset.openSub);
  });

  // Settings Left Sub-navigation
  document.querySelectorAll("#settings-subnav .snav-item").forEach((btn) => {
    btn.onclick = () => {
      document.querySelectorAll("#settings-subnav .snav-item").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      document.querySelectorAll(".settings-pane").forEach((p) => p.classList.add("hidden"));
      document.getElementById(`spane-${btn.dataset.spane}`).classList.remove("hidden");
    };
  });

  // Settings controls
  document.getElementById("set-ram").oninput = (e) => {
    document.getElementById("ram-label").textContent = `${e.target.value} MB`;
  };
  document.querySelectorAll("[data-jvm-preset]").forEach((btn) => {
    btn.onclick = () => {
      const val = state.jvmPresets[btn.dataset.jvmPreset];
      if (val) document.getElementById("set-jvm-args").value = val;
    };
  });
  document.querySelectorAll("[data-res]").forEach((btn) => {
    btn.onclick = () => {
      const [w, h] = btn.dataset.res.split("x");
      document.getElementById("set-width").value = w;
      document.getElementById("set-height").value = h;
    };
  });
  document.getElementById("set-perf-mode").onchange = (e) => applyFluidMode(e.target.checked, true);
  document.getElementById("btn-redeem-code").onclick = async () => {
    const input = document.getElementById("secret-code-input");
    const code = input.value.trim();
    if (!code) return;
    const res = await api().redeem_secret_code(code);
    if (res.unlocked) {
      input.value = "";
      state.settings.cozy_unlocked = true;
      applyTheme("cozy", false);
      showToast(res.message, "success");
    } else {
      showToast(res.message, "error");
    }
  };
  document.getElementById("secret-code-input").addEventListener("keydown", (e) => {
    if (e.key === "Enter") document.getElementById("btn-redeem-code").click();
  });
  document.getElementById("btn-save-settings").onclick = async () => {
    const updates = {
      ram_mb: Number(document.getElementById("set-ram").value),
      resolution_width: Number(document.getElementById("set-width").value),
      resolution_height: Number(document.getElementById("set-height").value),
      fullscreen: document.getElementById("set-fullscreen").checked,
      performance_mode: document.getElementById("set-perf-mode").checked,
      companion_mod: document.getElementById("set-companion-mod")?.checked ?? true,
      minimize_on_launch: document.getElementById("set-minimize-launch").checked,
      auto_backup_worlds: Boolean(document.getElementById("set-auto-backup-worlds")?.checked),
      sync_global_options: Boolean(document.getElementById("set-sync-global-options")?.checked),
      auto_jvm_tuning: document.getElementById("set-auto-jvm").checked,
      high_priority: document.getElementById("set-high-priority").checked,
      gpu_choice: document.getElementById("set-fast-gpu").checked ? "on" : state.settings.gpu_choice && "off",
      native_window_frame: document.getElementById("set-native-frame").checked,
      language: document.getElementById("set-lang").value,
      discord_rpc: document.getElementById("set-discord-rpc").checked,
      discord_app_id: document.getElementById("set-discord-app-id").value.trim(),
      github_repo: document.getElementById("set-github-repo").value.trim(),
      cosmetics_api_url: document.getElementById("set-cosmetics-api-url")?.value.trim() || "",
      jvm_args: document.getElementById("set-jvm-args").value,
      java_path: document.getElementById("set-java-path").value.trim(),
      azure_client_id: document.getElementById("set-azure-id").value.trim(),
    };
    state.settings = await api().update_settings(updates);
    renderAll();
    showToast("Paramètres enregistrés !", "success");
  };
  document.getElementById("btn-browse-java").onclick = async () => {
    const picked = await api().browse_java_dialog();
    if (picked) document.getElementById("set-java-path").value = picked;
  };
  document.getElementById("btn-detect-java").onclick = async () => {
    const found = await api().detect_java();
    const list = document.getElementById("java-list");
    if (!found.length) {
      list.innerHTML = `<div class="muted">Aucun Java détecté. Utilise les boutons Installer Java ci-dessus.</div>`;
      return;
    }
    list.innerHTML = found
      .map(
        (j) =>
          `<div class="java-item" onclick="document.getElementById('set-java-path').value='${jsArg(j.path)}'"><strong>Java ${j.major}</strong> — ${escapeHtml(j.path)}</div>`
      )
      .join("");
  };
  document.getElementById("btn-install-java21").onclick = () => api().install_java(21);
  document.getElementById("btn-install-java17").onclick = () => api().install_java(17);
  document.getElementById("btn-install-java8").onclick = () => api().install_java(8);
  const expProfBtn = document.getElementById("btn-export-kz-profile");
  if (expProfBtn) {
    expProfBtn.onclick = async () => {
      try {
        const res = await api().export_kz_profile();
        if (res && !res.cancelled) {
          showToast(`Profil exporté (${res.files} fichiers) !`, "success");
        }
      } catch (err) {
        showToast(`Erreur export profil : ${err}`, "error");
      }
    };
  }
  const impProfBtn = document.getElementById("btn-import-kz-profile");
  if (impProfBtn) {
    impProfBtn.onclick = async () => {
      try {
        const res = await api().import_kz_profile();
        if (res && !res.cancelled) {
          const fresh = await api().get_initial_state();
          state.settings = fresh.settings;
          state.skins = fresh.skins || [];
          state.activeSkin = fresh.active_skin || null;
          state.cosmetics = fresh.cosmetics || state.cosmetics;
          state.profile = fresh.profile || state.profile;
          renderAll();
          syncCosmeticsTo3D();
          showToast(`Profil importé (${res.restored} fichiers) !`, "success");
        }
      } catch (err) {
        showToast(`Erreur import profil : ${err}`, "error");
      }
    };
  }
  document.getElementById("btn-check-update").onclick = async () => {
    const repo = document.getElementById("set-github-repo").value.trim();
    if (repo) await api().update_settings({ github_repo: repo });
    const res = await api().check_launcher_update();
    if (res.update_available) {
      if (res.download_url && confirm(`Nouvelle version v${res.latest_version} disponible !\n\nTélécharger, installer et redémarrer KZ-Luncher automatiquement ?`)) {
        await installUpdate(res);
      } else if (res.release_url) {
        showToast(`Nouvelle version v${res.latest_version} disponible !`, "success");
        api().open_external_url(res.release_url);
      }
    } else {
      showToast(`KZ-Luncher est à jour (v${res.current_version}).`, "info");
    }
  };

  // Discord-style Bottom-Left Profile Popout & Account Modal
  document.getElementById("btn-open-accounts").onclick = (e) => {
    e.stopPropagation();
    const pop = document.getElementById("profile-popout");
    const willShow = pop.classList.contains("hidden");
    closeAllInstanceMenus();
    if (willShow) {
      renderProfilePopout();
      pop.classList.remove("hidden");
    } else {
      pop.classList.add("hidden");
    }
  };
  document.getElementById("profile-popout").onclick = (e) => e.stopPropagation();
  document.addEventListener("click", () => {
    document.getElementById("profile-popout")?.classList.add("hidden");
  });
  document.getElementById("btn-pp-edit-profile").onclick = openEditProfileModal;
  document.getElementById("btn-pp-edit-avatar").onclick = async () => {
    try {
      const res = await api().pick_profile_image_dialog("avatar");
      if (res && res.updated) {
        state.profile = res.profile;
        renderProfilePopout();
        showToast("Avatar local importé !", "success");
      }
    } catch (err) {
      showToast(`Erreur image : ${err}`, "error");
    }
  };
  document.getElementById("btn-pp-edit-banner").onclick = async () => {
    try {
      const res = await api().pick_profile_image_dialog("banner");
      if (res && res.updated) {
        state.profile = res.profile;
        renderProfilePopout();
        showToast("Bannière locale importée !", "success");
      }
    } catch (err) {
      showToast(`Erreur image : ${err}`, "error");
    }
  };
  document.querySelectorAll("#pp-status-picker .pp-sdot").forEach((btn) => {
    btn.onclick = async () => {
      state.profile = await api().update_user_profile({ status: btn.dataset.pstatus });
      renderProfilePopout();
    };
  });
  const openAccounts = () => {
    document.getElementById("profile-popout").classList.add("hidden");
    renderAccountsModal();
    document.getElementById("modal-accounts").classList.remove("hidden");
  };
  document.getElementById("btn-pp-switch-account").onclick = openAccounts;
  document.getElementById("btn-add-account").onclick = openAccounts;
  document.getElementById("btn-pp-copy-id").onclick = () => {
    const acc = state.activeAccount;
    if (acc) {
      navigator.clipboard?.writeText(`${acc.username} (${acc.uuid})`);
      showToast(`Identifiant copié : ${acc.username}`, "success");
    }
    document.getElementById("profile-popout").classList.add("hidden");
  };

  // Edit Profile Modal Controls
  document.getElementById("btn-prof-pick-avatar").onclick = async () => {
    try {
      const res = await api().pick_profile_image_dialog("avatar");
      if (res && res.updated) {
        state.profile = res.profile;
        renderProfilePopout();
        showToast("Avatar importé !", "success");
      }
    } catch (err) {
      showToast(`Erreur image : ${err}`, "error");
    }
  };
  document.getElementById("btn-prof-reset-avatar").onclick = async () => {
    state.profile = await api().clear_profile_image("avatar");
    renderProfilePopout();
    showToast("Avatar réinitialisé sur le skin Minecraft");
  };
  document.getElementById("btn-prof-pick-banner").onclick = async () => {
    try {
      const res = await api().pick_profile_image_dialog("banner");
      if (res && res.updated) {
        state.profile = res.profile;
        renderProfilePopout();
        showToast("Bannière importée !", "success");
      }
    } catch (err) {
      showToast(`Erreur image : ${err}`, "error");
    }
  };
  document.getElementById("btn-prof-reset-banner").onclick = async () => {
    state.profile = await api().clear_profile_image("banner");
    renderProfilePopout();
    showToast("Bannière retirée");
  };
  document.getElementById("btn-save-profile").onclick = async () => {
    state.profile = await api().update_user_profile({
      display_name: document.getElementById("prof-display-name").value.trim(),
      guild_tag: document.getElementById("prof-guild-tag").value.trim(),
      custom_status: document.getElementById("prof-custom-status").value.trim(),
      banner_color: document.getElementById("prof-banner-color").value,
      bio: document.getElementById("prof-bio").value.trim(),
    });
    document.getElementById("modal-edit-profile").classList.add("hidden");
    renderProfilePopout();
    showToast("Profil mis à jour !", "success");
  };
  document.getElementById("btn-add-offline").onclick = async () => {
    const username = document.getElementById("offline-username").value.trim();
    if (!username) return;
    let res;
    try {
      res = await api().add_offline_account(username);
    } catch (err) {
      showToast(err.message, "error", 6000);
      return;
    }
    state.accounts = res.accounts;
    state.activeAccount = res.active_account;
    document.getElementById("offline-username").value = "";
    renderAll();
    renderAccountsModal();
    showToast(`Profil "${username}" activé !`, "success");
  };
  document.getElementById("btn-ms-login").onclick = async () => {
    const box = document.getElementById("ms-device-status");
    try {
      const flow = await api().start_microsoft_login();
      box.classList.remove("hidden");
      box.innerHTML = `Ouvre <strong>${escapeHtml(flow.verification_uri)}</strong> et entre le code : <strong style="font-size:15px;color:var(--accent);">${escapeHtml(flow.user_code)}</strong>`;
      api().open_external_url(flow.verification_uri);
    } catch (err) {
      box.classList.remove("hidden");
      box.textContent = String(err);
    }
  };
}

window.addEventListener("pywebviewready", async () => {
  const initial = await api().get_initial_state();
  if (initial.config_warning) showToast(initial.config_warning, "error", 15000);
  state.settings = initial.settings;
  state.systemInfo = initial.system_info || {};
  state.jvmPresets = initial.jvm_presets || {};
  state.accounts = initial.accounts;
  state.activeAccount = initial.active_account;
  state.instances = initial.instances;
  state.skins = initial.skins || [];
  state.activeSkin = initial.active_skin || null;
  state.cosmetics = initial.cosmetics || { catalog: [], equipped: {}, color: "#22c55e", presets: [] };
  state.profile = initial.profile || state.profile;
  state.isLaunching = initial.is_launching;
  state.isGameRunning = initial.is_game_running;

  homeSkin3D = new window.MinecraftSkin3D(document.getElementById("home-skin-3d"), {
    unit: 4.5,
    autoRotate: !state.settings.performance_mode,
    walking: true,
  });
  wardrobeSkin3D = new window.MinecraftSkin3D(document.getElementById("wardrobe-skin-3d"), {
    unit: 6.2,
    autoRotate: true,
    walking: true,
  });
  syncCosmeticsTo3D();

  setupEvents();
  renderAll();
  loadAnnouncementBanner().then(announceUpdate);
  refreshServers();
  loadNews();
  if (initial.auto_launch_instance) {
    await window.playSpecificInstance(initial.auto_launch_instance);
  }
});
