/* ==========================================================================
   InterviewIQ — Journey-First SPA Controller (Prepare · Run · Decide)
   Focus Cockpit (Option A + Guided Next) · Separate Candidate Window · RTL/LTR
   ========================================================================== */

const state = {
  // Single unified language mode: 'en' (LTR), 'both' (LTR UI + EN/AR split), 'ar' (RTL)
  langMode: localStorage.getItem("iq_lang_mode") || "both",
  theme: localStorage.getItem("iq_theme") || "dark",
  token: localStorage.getItem("iq_auth_token") || null,
  user: null,
  activeCompanyId: localStorage.getItem("iq_active_company_id") || null,
  dashboardCompanyFilter: "all",
  dashboardTab: "overview", // overview | calibration
  selectedPanelId: null,
  settingsTab: "thresholds", // thresholds | iam
  currentView: "dashboard",
  activeSessionId: localStorage.getItem("iq_active_session") || null,
  isLiveRunning: false,
  timerPaused: false,
  compactMode: false,
  sessionDetail: null,
  activeSqIndex: -1,
  topics: [],
  templates: [],
  domains: [],
  timerHandle: null,
  autosaveHandle: null,
  evalDraft: null,
  cockpitPromptLang: null, // 'en' | 'ar' (one language at a time for interviewer)
  zenDrawer: null, // null | 'answer' | 'hints'
  selectedLibraryId: null,
  interviewsTab: "candidates", // candidates | reports
  selectedCandidateId: null,
  selectedReportSessionId: null,
  openMenuId: null,
};

function can(perm) {
  return Boolean(state.user && Array.isArray(state.user.permissions) && state.user.permissions.includes(perm));
}

const candChannel = "BroadcastChannel" in window ? new BroadcastChannel("interviewiq-candidate") : null;

function isArUi() {
  return state.langMode === "ar";
}

function uiLang() {
  return isArUi() ? "ar" : "en";
}

function t(key) {
  const l = uiLang();
  return (window.I18N[l] && window.I18N[l][key]) || key;
}

function esc(s) {
  if (s === null || s === undefined) return "";
  return String(s)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function formatCodeInline(text) {
  const safe = esc(text);
  return safe
    .replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>")
    .replace(/`([^`]+)`/g, "<code dir='ltr'>$1</code>");
}

function fmtClock(sec) {
  const s = Math.max(0, Number(sec || 0));
  const m = Math.floor(s / 60);
  const r = s % 60;
  return `${String(m).padStart(2, "0")}:${String(r).padStart(2, "0")}`;
}

async function api(path, opts = {}) {
  const headers = Object.assign({ "Content-Type": "application/json" }, opts.headers || {});
  if (state.token && !opts.noAuth) {
    headers["Authorization"] = `Bearer ${state.token}`;
  }
  if (state.activeCompanyId && state.activeCompanyId !== "all" && !opts.noAuth) {
    headers["X-Company-Id"] = state.activeCompanyId;
  }
  const res = await fetch(path, Object.assign({}, opts, { headers }));
  if (res.status === 401 && !opts.noAuth) {
    state.token = null;
    state.user = null;
    localStorage.removeItem("iq_auth_token");
    showAuthOverlay("Session expired. Please sign in again.");
    throw new Error("Unauthorized");
  }
  if (!res.ok) {
    let msg = `HTTP ${res.status}`;
    try {
      const err = await res.json();
      if (err.error) msg = err.error;
    } catch (_) {}
    throw new Error(msg);
  }
  const ct = res.headers.get("content-type") || "";
  if (ct.includes("application/json")) return res.json();
  return res.text();
}

function toast(msg) {
  const stack = document.getElementById("toastStack");
  const el = document.createElement("div");
  el.className = "toast";
  el.textContent = msg;
  stack.appendChild(el);
  setTimeout(() => el.remove(), 3200);
}

function broadcastCandidateSync() {
  if (candChannel && state.sessionDetail) {
    candChannel.postMessage({
      sessionId: state.sessionDetail.session.id,
      idx: state.activeSqIndex,
    });
  }
}

function applyLocaleAndTheme() {
  const html = document.documentElement;
  html.setAttribute("lang", uiLang());
  html.setAttribute("dir", isArUi() ? "rtl" : "ltr");
  html.setAttribute("data-theme", state.theme);

  document.getElementById("themeToggle").textContent = state.theme === "dark" ? "☀" : "☾";

  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const k = el.getAttribute("data-i18n");
    el.textContent = t(k);
  });

  document.querySelectorAll("[data-langmode]").forEach((btn) => {
    btn.classList.toggle("active", btn.getAttribute("data-langmode") === state.langMode);
  });

  // Show LIVE nav shortcut ONLY when an interview is genuinely running
  const liveNav = document.getElementById("navLiveCockpit");
  if (liveNav) {
    liveNav.classList.toggle("hidden", !state.isLiveRunning);
  }
}

function renderIamIdentityCard() {
  const coEl = document.getElementById("iamCompanyName");
  const roleEl = document.getElementById("iamRoleBadge");
  const nameEl = document.getElementById("iamUserName");
  const emailEl = document.getElementById("iamUserEmail");
  const iamBtn = document.getElementById("btnQuickIam");
  const swWrap = document.getElementById("companySwitcherWrap");
  const swSel = document.getElementById("activeCompanySelect");
  if (!state.user) return;
  if (coEl) coEl.textContent = `🏢 ${state.user.company_name}`;
  if (roleEl) {
    roleEl.textContent = state.user.role.toUpperCase();
    roleEl.className = `badge ${state.user.role === "admin" ? "badge-accent" : state.user.role === "interviewer" ? "badge-emerald" : "badge-amber"}`;
  }
  if (nameEl) nameEl.textContent = state.user.name;
  if (emailEl) emailEl.textContent = state.user.email;
  if (iamBtn) iamBtn.style.display = can("iam:manage") ? "inline-flex" : "none";

  const allowed = state.user.allowed_companies || [];
  if (swWrap && swSel) {
    if (allowed.length > 1) {
      swWrap.classList.remove("hidden");
      swSel.innerHTML = allowed
        .map(
          (c) =>
            `<option value="${esc(c.company_id)}" ${c.company_id === state.user.company_id ? "selected" : ""}>🏢 ${esc(c.company_name)} (${esc(c.role)})</option>`
        )
        .join("");
    } else {
      swWrap.classList.add("hidden");
    }
  }
}

window.switchActiveCompany = async function (companyId) {
  state.activeCompanyId = companyId;
  localStorage.setItem("iq_active_company_id", companyId);
  try {
    const res = await api("/api/auth/me");
    state.user = res.user;
    state.activeSessionId = null;
    state.isLiveRunning = false;
    state.selectedCandidateId = null;
    state.selectedReportSessionId = null;
    if (state.dashboardCompanyFilter !== "all") {
      state.dashboardCompanyFilter = companyId;
    }
    renderIamIdentityCard();
    applyLocaleAndTheme();
    toast(`Switched workspace to ${state.user.company_name} ✓`);
    navigate(state.currentView);
  } catch (err) {
    toast(err.message);
  }
};

window.openCreateCompanyModal = function () {
  openModal(
    "Create New Company Workspace",
    `
    <div class="form-group">
      <label class="form-label">Company Name</label>
      <input class="input" id="newDashCoName" placeholder="e.g. Quantum Pay" />
    </div>
    <div class="form-group">
      <label class="form-label">Plan</label>
      <select class="select" id="newDashCoPlan">
        <option value="pro">Pro</option>
        <option value="enterprise">Enterprise</option>
        <option value="starter">Starter</option>
      </select>
    </div>
    <button class="btn btn-primary" id="newDashCoSubmit">Create Workspace</button>
    `
  );
  document.getElementById("newDashCoSubmit").addEventListener("click", async () => {
    try {
      const created = await api("/api/companies", {
        method: "POST",
        body: JSON.stringify({
          name: document.getElementById("newDashCoName").value.trim(),
          plan: document.getElementById("newDashCoPlan").value,
        }),
      });
      const me = await api("/api/auth/me");
      state.user = me.user;
      renderIamIdentityCard();
      closeModal();
      toast(`Created workspace "${created.name}" ✓`);
      navigate("dashboard");
    } catch (err) {
      toast(err.message);
    }
  });
};

function showAuthOverlay(errMsg) {
  document.body.classList.remove("zen-interview");
  const ov = document.getElementById("authOverlay");
  if (ov) ov.classList.remove("hidden");
  const box = document.getElementById("authErrorBox");
  if (box) {
    if (errMsg) {
      box.textContent = errMsg;
      box.classList.remove("hidden");
    } else {
      box.classList.add("hidden");
    }
  }
}

function hideAuthOverlay() {
  const ov = document.getElementById("authOverlay");
  if (ov) ov.classList.add("hidden");
}

window.switchAuthTab = function (tab) {
  document.getElementById("authTabLogin").classList.toggle("active", tab === "login");
  document.getElementById("authTabRegister").classList.toggle("active", tab === "register");
  document.getElementById("authLoginForm").classList.toggle("hidden", tab !== "login");
  document.getElementById("authRegisterForm").classList.toggle("hidden", tab !== "register");
  document.getElementById("authErrorBox").classList.add("hidden");
};

window.quickDemoLogin = async function (email, password) {
  document.getElementById("loginEmail").value = email;
  document.getElementById("loginPassword").value = password;
  await performLogin(email, password);
};

window.submitLogin = async function (e) {
  e.preventDefault();
  const email = document.getElementById("loginEmail").value.trim();
  const password = document.getElementById("loginPassword").value;
  await performLogin(email, password);
};

async function performLogin(email, password) {
  try {
    const res = await api("/api/auth/login", {
      method: "POST",
      noAuth: true,
      body: JSON.stringify({ email, password }),
    });
    completeAuthSuccess(res);
  } catch (err) {
    showAuthOverlay(err.message);
  }
}

window.submitRegister = async function (e) {
  e.preventDefault();
  try {
    const res = await api("/api/auth/register", {
      method: "POST",
      noAuth: true,
      body: JSON.stringify({
        company_name: document.getElementById("regCompanyName").value.trim(),
        plan: document.getElementById("regPlan").value,
        admin_name: document.getElementById("regAdminName").value.trim(),
        email: document.getElementById("regEmail").value.trim(),
        password: document.getElementById("regPassword").value,
      }),
    });
    completeAuthSuccess(res);
    toast(`Workspace "${res.user.company_name}" created ✓`);
  } catch (err) {
    showAuthOverlay(err.message);
  }
};

async function completeAuthSuccess(res) {
  state.token = res.token;
  state.user = res.user;
  state.activeCompanyId = res.user.company_id;
  state.dashboardCompanyFilter = (res.user.allowed_companies || []).length > 1 ? "all" : res.user.company_id;
  localStorage.setItem("iq_auth_token", res.token);
  localStorage.setItem("iq_active_company_id", res.user.company_id);
  state.activeSessionId = null;
  state.isLiveRunning = false;
  state.selectedCandidateId = null;
  state.selectedReportSessionId = null;
  renderIamIdentityCard();
  hideAuthOverlay();
  await bootstrapReferenceData();
  applyLocaleAndTheme();
  navigate("dashboard");
}

window.signOut = async function () {
  try {
    await api("/api/auth/logout", { method: "POST" });
  } catch (_) {}
  state.token = null;
  state.user = null;
  state.activeCompanyId = null;
  state.activeSessionId = null;
  state.isLiveRunning = false;
  state.selectedCandidateId = null;
  state.selectedReportSessionId = null;
  localStorage.removeItem("iq_auth_token");
  localStorage.removeItem("iq_active_company_id");
  localStorage.removeItem("iq_active_session");
  showAuthOverlay("");
  toast("Signed out");
};

window.openIamConsole = function () {
  state.settingsTab = "iam";
  navigate("settings");
};

async function restoreAuthSession() {
  if (!state.token) {
    showAuthOverlay("");
    return false;
  }
  try {
    const res = await api("/api/auth/me");
    state.user = res.user;
    state.activeCompanyId = res.user.company_id;
    state.dashboardCompanyFilter = (res.user.allowed_companies || []).length > 1 ? "all" : res.user.company_id;
    renderIamIdentityCard();
    hideAuthOverlay();
    return true;
  } catch (_) {
    state.token = null;
    state.user = null;
    state.activeCompanyId = null;
    localStorage.removeItem("iq_auth_token");
    localStorage.removeItem("iq_active_company_id");
    showAuthOverlay("");
    return false;
  }
}

async function bootstrapReferenceData() {
  const [topics, templates, domains] = await Promise.all([
    api("/api/topics"),
    api("/api/templates"),
    api("/api/domains"),
  ]);
  state.topics = topics;
  state.templates = templates;
  state.domains = domains;
}

window.toggleMenu = function (menuId, ev) {
  if (ev) ev.stopPropagation();
  state.openMenuId = state.openMenuId === menuId ? null : menuId;
  document.querySelectorAll(".dropdown-panel").forEach((el) => {
    el.classList.toggle("hidden", el.id !== state.openMenuId);
  });
};

function closeAllMenus() {
  state.openMenuId = null;
  document.querySelectorAll(".dropdown-panel").forEach((el) => el.classList.add("hidden"));
}

function navigate(view, params = {}) {
  closeAllMenus();
  state.currentView = view;
  document.body.classList.toggle("zen-interview", view === "active");
  document.querySelectorAll(".nav-item").forEach((b) => {
    b.classList.toggle("active", b.getAttribute("data-view") === view);
  });
  document.getElementById("sidebar").classList.remove("open");

  const titles = {
    dashboard: isArUi() ? "لوحة التحكم والتحليلات" : "Executive Dashboard",
    today: t("nav_today"),
    start: t("btn_new_interview"),
    active: t("nav_active"),
    interviews: t("nav_interviews"),
    library: t("nav_library"),
    settings: t("nav_settings"),
  };
  document.getElementById("pageTitle").textContent = titles[view] || "InterviewIQ";

  if (view === "dashboard") renderDashboardAnalytics();
  else if (view === "today") renderToday();
  else if (view === "start") renderStartInterview();
  else if (view === "active") renderFocusCockpit(params.sessionId || state.activeSessionId);
  else if (view === "interviews") renderInterviewsWorkspace(params);
  else if (view === "library") renderQuestionLibrary(params);
  else if (view === "settings") renderSettingsScreen();
}

/* ==========================================================================
   0. EXECUTIVE DASHBOARD (KPIs · Multi-Company Filter · Category & Hiring Analytics)
   ========================================================================== */
window.setDashboardCompanyFilter = function (companyId) {
  state.dashboardCompanyFilter = companyId;
  renderDashboardAnalytics();
};

window.switchDashboardTab = function (tab) {
  state.dashboardTab = tab;
  renderDashboardAnalytics();
};

async function renderCalibrationView(box, filterHtml, tabBar, ar) {
  const filterParam = encodeURIComponent(state.dashboardCompanyFilter || state.activeCompanyId || "all");
  const cal = await api(`/api/analytics/calibration?company_id=${filterParam}`);

  const ivRows = (cal.interviewers || [])
    .map((iv) => {
      const badgeCls =
        iv.tendency === "Strict"
          ? "badge-amber"
          : iv.tendency === "Lenient"
            ? "badge-accent"
            : iv.tendency === "Balanced"
              ? "badge-emerald"
              : "";
      const sign = iv.delta_from_mean > 0 ? "+" : "";
      return `
        <tr>
          <td><strong>👤 ${esc(iv.interviewer_name)}</strong></td>
          <td style="font-size:12px;color:var(--text-muted);">🏢 ${esc(iv.company_name)}</td>
          <td>${iv.sessions_count}</td>
          <td>${iv.evaluated_count}</td>
          <td><strong>${iv.mean_score.toFixed(2)} / 6</strong></td>
          <td style="font-weight:700;color:${Math.abs(iv.delta_from_mean) >= 0.45 ? "var(--amber)" : "var(--emerald)"};">${sign}${iv.delta_from_mean.toFixed(2)}</td>
          <td>±${iv.std_dev.toFixed(2)}</td>
          <td><span class="badge ${badgeCls}">${esc(iv.tendency)}</span></td>
          <td>${iv.memorization_catches}</td>
        </tr>`;
    })
    .join("");

  const topicRows = (cal.topic_consistency || [])
    .map((tp) => {
      const chips = (tp.breakdown || [])
        .map((b) => `<span class="badge" style="font-size:11px;margin-inline-end:4px;">${esc(b.interviewer)}: <strong>${b.mean.toFixed(2)}</strong></span>`)
        .join("");
      return `
        <tr>
          <td><strong>${esc(tp.topic_name)}</strong></td>
          <td>${tp.interviewer_count}</td>
          <td><strong>${tp.spread.toFixed(2)}</strong></td>
          <td>${tp.needs_calibration ? `<span class="badge badge-amber">⚠ Calibration Recommended</span>` : `<span class="badge badge-emerald">✓ Aligned</span>`}</td>
          <td>${chips}</td>
        </tr>`;
    })
    .join("");

  box.innerHTML = `
    <div style="display:flex;justify-content:space-between;align-items:center;gap:12px;flex-wrap:wrap;margin-bottom:14px;">
      ${filterHtml}
      <div style="display:flex;gap:8px;">
        ${can("interviews:conduct") ? `<button class="btn btn-secondary btn-sm" onclick="openJdBlueprintModal()">📄 JD Blueprint</button>` : ""}
        ${can("interviews:conduct") ? `<button class="btn btn-primary btn-sm" onclick="navigate('start')">▶ ${esc(t("btn_new_interview"))}</button>` : ""}
      </div>
    </div>
    ${tabBar}
    <div class="alert-banner" style="margin-bottom:16px;">
      ⚖ <strong>${ar ? "ملاحظة المعايرة:" : "Calibration Principle:"}</strong> ${esc(cal.guidance)}
    </div>

    <div style="display:grid;grid-template-columns:repeat(auto-fit, minmax(200px, 1fr));gap:12px;margin-bottom:18px;">
      <div class="panel" style="padding:14px 16px;">
        <div style="font-size:11px;font-weight:800;text-transform:uppercase;color:var(--text-muted);">Benchmark Mean Score</div>
        <div style="font-size:26px;font-weight:900;margin:4px 0;color:var(--accent);">${Number(cal.company_mean || 0).toFixed(2)} <span style="font-size:13px;color:var(--text-muted);">/ 6</span></div>
        <div style="font-size:12px;color:var(--text-secondary);">Across ${cal.total_evaluated_answers} scored answers</div>
      </div>
      <div class="panel" style="padding:14px 16px;">
        <div style="font-size:11px;font-weight:800;text-transform:uppercase;color:var(--text-muted);">Calibrated Interviewers</div>
        <div style="font-size:26px;font-weight:900;margin:4px 0;">${(cal.interviewers || []).length}</div>
        <div style="font-size:12px;color:var(--text-secondary);">With evaluated answers in scope</div>
      </div>
      <div class="panel" style="padding:14px 16px;">
        <div style="font-size:11px;font-weight:800;text-transform:uppercase;color:var(--text-muted);">Topics Needing Alignment</div>
        <div style="font-size:26px;font-weight:900;margin:4px 0;color:var(--amber);">${(cal.topic_consistency || []).filter((x) => x.needs_calibration).length}</div>
        <div style="font-size:12px;color:var(--text-secondary);">Interviewer spread ≥ 1.00 pts</div>
      </div>
    </div>

    <div class="panel" style="margin-bottom:18px;">
      <div class="panel-header"><h3 class="panel-title">⚖ ${ar ? "مقارنة تقييمات المحاورين (Strict vs Lenient)" : "Interviewer Scoring Tendencies (Strict · Balanced · Lenient)"}</h3></div>
      <div style="overflow-x:auto;">
        <table class="data-table">
          <thead><tr><th>Interviewer</th><th>Company</th><th>Sessions</th><th>Answers</th><th>Mean Score</th><th>Δ vs Mean</th><th>Spread (σ)</th><th>Tendency</th><th>Memo Catches</th></tr></thead>
          <tbody>${ivRows || `<tr><td colspan="9" style="color:var(--text-muted);">Score answers across interviews to generate calibration insights.</td></tr>`}</tbody>
        </table>
      </div>
    </div>

    <div class="panel">
      <div class="panel-header"><h3 class="panel-title">📐 ${ar ? "اتساق التقييم حسب التصنيف" : "Competency Scoring Consistency Across Interviewers"}</h3></div>
      <div style="overflow-x:auto;">
        <table class="data-table">
          <thead><tr><th>Category</th><th>Interviewers</th><th>Spread</th><th>Status</th><th>Per-Interviewer Means</th></tr></thead>
          <tbody>${topicRows || `<tr><td colspan="5" style="color:var(--text-muted);">No multi-interviewer topic data yet.</td></tr>`}</tbody>
        </table>
      </div>
    </div>
  `;
}

window.openSessionFromDashboard = async function (sessionId, companyId, isCompleted) {
  if (companyId && companyId !== state.activeCompanyId) {
    state.activeCompanyId = companyId;
    localStorage.setItem("iq_active_company_id", companyId);
    const me = await api("/api/auth/me");
    state.user = me.user;
    renderIamIdentityCard();
  }
  if (isCompleted) {
    state.interviewsTab = "reports";
    state.selectedReportSessionId = sessionId;
    navigate("interviews");
  } else {
    state.activeSessionId = sessionId;
    navigate("active", { sessionId });
  }
};

async function renderDashboardAnalytics() {
  const box = document.getElementById("viewContainer");
  const ar = isArUi();
  const filterParam = encodeURIComponent(state.dashboardCompanyFilter || state.activeCompanyId || "all");
  const data = await api(`/api/dashboard/analytics?company_id=${filterParam}`);
  const k = data.kpis;
  const multi = Boolean(data.multi_company_enabled);
  const allowed = data.allowed_companies || [];

  const filterHtml = multi
    ? `
      <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
        <label style="font-size:12px;font-weight:800;color:var(--text-secondary);">🏢 ${ar ? "تصفية حسب الشركة:" : "Company Filter:"}</label>
        <select class="select" id="dashCompanyFilter" style="width:auto;min-width:230px;padding:6px 10px;font-size:13px;" onchange="setDashboardCompanyFilter(this.value)">
          <option value="all" ${data.selected_company_id === "all" ? "selected" : ""}>🌐 All My Companies (${allowed.length})</option>
          ${allowed
            .map(
              (c) =>
                `<option value="${esc(c.company_id)}" ${data.selected_company_id === c.company_id ? "selected" : ""}>🏢 ${esc(c.company_name)} · ${esc(c.role.toUpperCase())}</option>`
            )
            .join("")}
        </select>
        ${can("iam:manage") ? `<button class="btn btn-sm btn-secondary" onclick="openCreateCompanyModal()">+ New Company</button>` : ""}
      </div>`
    : `
      <div style="display:flex;align-items:center;gap:8px;">
        <span class="badge badge-accent" style="font-size:12px;padding:5px 10px;">🏢 ${esc(state.user?.company_name || "Workspace")}</span>
        ${can("iam:manage") ? `<button class="btn btn-sm btn-secondary" onclick="openCreateCompanyModal()">+ New Company</button>` : ""}
      </div>`;

  const tabBar = `
    <div style="display:flex;gap:8px;margin-bottom:16px;border-bottom:1px solid var(--border-subtle);padding-bottom:10px;">
      <button class="btn btn-sm ${state.dashboardTab !== "calibration" ? "btn-primary" : "btn-secondary"}" onclick="switchDashboardTab('overview')">📊 ${ar ? "نظرة عامة ومؤشرات الأداء" : "Overview & KPIs"}</button>
      <button class="btn btn-sm ${state.dashboardTab === "calibration" ? "btn-primary" : "btn-secondary"}" onclick="switchDashboardTab('calibration')">⚖ ${ar ? "معايرة المحاورين (Calibration)" : "Interviewer Calibration"}</button>
    </div>`;

  if (state.dashboardTab === "calibration") {
    await renderCalibrationView(box, filterHtml, tabBar, ar);
    return;
  }

  // Category performance bars
  const catRows = (data.category_performance || [])
    .map((c) => {
      const pct = Math.min(100, Math.round((c.avg_score / 6) * 100));
      const color = c.avg_score >= 4.5 ? "var(--emerald)" : c.avg_score >= 3.2 ? "var(--accent)" : "var(--amber)";
      return `
        <div style="margin-bottom:12px;">
          <div style="display:flex;justify-content:space-between;font-size:13px;margin-bottom:4px;">
            <span><strong>${esc(ar ? c.topic_name_ar : c.topic_name_en)}</strong> <span style="color:var(--text-muted);font-size:11.5px;">(${c.evaluated_count} scored)</span></span>
            <span style="font-weight:800;color:${color};">${c.avg_score.toFixed(2)} / 6</span>
          </div>
          <div style="height:8px;border-radius:99px;background:var(--bg-elevated);overflow:hidden;">
            <div style="height:100%;width:${pct}%;background:${color};border-radius:99px;"></div>
          </div>
        </div>`;
    })
    .join("");

  // Decision breakdown bars
  const decEntries = [
    ["STRONG_HIRE", "Strong Hire", "var(--emerald)"],
    ["HIRE", "Hire", "var(--accent)"],
    ["LEAN_HIRE", "Lean Hire", "var(--amber)"],
    ["NO_HIRE", "No Hire", "var(--rose)"],
    ["PENDING", "In Progress / Pending", "var(--text-muted)"],
  ];
  const decTotal = Math.max(1, k.total_sessions);
  const decHtml = decEntries
    .map(([key, label, color]) => {
      const cnt = (data.decision_breakdown && data.decision_breakdown[key]) || 0;
      const pct = Math.round((cnt / decTotal) * 100);
      return `
        <div style="margin-bottom:10px;">
          <div style="display:flex;justify-content:space-between;font-size:12.5px;margin-bottom:3px;">
            <span>${label}</span>
            <strong>${cnt} (${pct}%)</strong>
          </div>
          <div style="height:7px;border-radius:99px;background:var(--bg-elevated);overflow:hidden;">
            <div style="height:100%;width:${pct}%;background:${color};border-radius:99px;"></div>
          </div>
        </div>`;
    })
    .join("");

  // Multi-company breakdown table (when multi-company user)
  const companyTableHtml = multi
    ? `
      <div class="panel" style="margin-bottom:18px;">
        <div class="panel-header" style="display:flex;justify-content:space-between;align-items:center;">
          <h3 class="panel-title">🏢 ${ar ? "ملخص الشركات المصرح بها" : "Authorized Companies Overview"} (${(data.company_breakdown || []).length})</h3>
          ${data.selected_company_id !== "all" ? `<button class="btn btn-sm btn-ghost" onclick="setDashboardCompanyFilter('all')">Show All Companies</button>` : ""}
        </div>
        <div style="overflow-x:auto;">
          <table class="data-table">
            <thead>
              <tr><th>Company</th><th>Your Role</th><th>Candidates</th><th>Active</th><th>Completed</th><th>Avg Tech Score</th><th>Hire Rate</th><th></th></tr>
            </thead>
            <tbody>
              ${(data.company_breakdown || [])
                .map(
                  (co) => `
                <tr ${data.selected_company_id === co.company_id ? 'style="background:rgba(56,189,248,0.08);"' : ""}>
                  <td><strong>${esc(co.company_name)}</strong> <span class="badge" style="font-size:10px;">${esc(co.company_plan.toUpperCase())}</span></td>
                  <td><span class="badge badge-accent" style="font-size:10.5px;">${esc(co.role.toUpperCase())}</span></td>
                  <td>${co.candidates}</td>
                  <td>${co.active_sessions}</td>
                  <td>${co.completed_sessions}</td>
                  <td><strong>${co.avg_score !== null && co.avg_score !== undefined ? `${Number(co.avg_score).toFixed(2)} / 6` : "—"}</strong></td>
                  <td>${co.hire_rate_pct}%</td>
                  <td><button class="btn btn-sm btn-secondary" onclick="setDashboardCompanyFilter('${esc(co.company_id)}')">Filter →</button></td>
                </tr>`
                )
                .join("")}
            </tbody>
          </table>
        </div>
      </div>`
    : "";

  const ivRows = (data.interviewer_leaderboard || [])
    .map(
      (iv) => `
      <tr>
        <td><strong>👤 ${esc(iv.interviewer_name)}</strong></td>
        <td style="font-size:12px;color:var(--text-muted);">${esc(iv.company_name)}</td>
        <td>${iv.session_count} (${iv.completed_count} done)</td>
        <td><strong>${iv.avg_score !== null && iv.avg_score !== undefined ? `${Number(iv.avg_score).toFixed(2)} / 6` : "—"}</strong></td>
      </tr>`
    )
    .join("");

  const recentRows = (data.recent_sessions || [])
    .map(
      (s) => `
      <tr>
        <td><strong>${esc(s.candidate_name)}</strong> <span class="badge" style="font-size:10px;">${esc(s.target_role.toUpperCase())}</span></td>
        <td><span class="badge" style="font-size:10.5px;">🏢 ${esc(s.company_name)}</span></td>
        <td style="font-size:12.5px;">👤 ${esc(s.interviewer_name)}</td>
        <td style="font-size:12.5px;">${s.evaluated_count} / ${s.asked_count} scored</td>
        <td>
          ${s.status === "completed"
            ? `<span class="badge badge-emerald">${esc(s.final_recommendation || "COMPLETED")}</span>`
            : `<span class="badge badge-amber">ACTIVE</span>`}
        </td>
        <td>
          <button class="btn btn-sm ${s.status === "completed" ? "btn-secondary" : "btn-primary"}"
            onclick="openSessionFromDashboard('${esc(s.id)}', '${esc(s.company_id)}', ${s.status === "completed"})">
            ${s.status === "completed" ? "View Report" : "Resume"}
          </button>
        </td>
      </tr>`
    )
    .join("");

  box.innerHTML = `
    <div style="display:flex;justify-content:space-between;align-items:center;gap:12px;flex-wrap:wrap;margin-bottom:14px;">
      ${filterHtml}
      <div style="display:flex;gap:8px;">
        ${can("interviews:conduct") ? `<button class="btn btn-secondary btn-sm" onclick="openJdBlueprintModal()">📄 JD Blueprint</button>` : ""}
        ${can("interviews:conduct") ? `<button class="btn btn-primary btn-sm" onclick="navigate('start')">▶ ${esc(t("btn_new_interview"))}</button>` : ""}
      </div>
    </div>
    ${tabBar}

    <div style="display:grid;grid-template-columns:repeat(auto-fit, minmax(180px, 1fr));gap:12px;margin-bottom:18px;">
      <div class="panel" style="padding:14px 16px;">
        <div style="font-size:11px;font-weight:800;text-transform:uppercase;color:var(--text-muted);">Total Interviews</div>
        <div style="font-size:26px;font-weight:900;margin:4px 0;">${k.total_sessions}</div>
        <div style="font-size:12px;color:var(--text-secondary);">${k.active_sessions} active · ${k.completed_sessions} completed</div>
      </div>
      <div class="panel" style="padding:14px 16px;">
        <div style="font-size:11px;font-weight:800;text-transform:uppercase;color:var(--text-muted);">Candidates</div>
        <div style="font-size:26px;font-weight:900;margin:4px 0;">${k.total_candidates}</div>
        <div style="font-size:12px;color:var(--text-secondary);">${k.active_interviewers} active interviewers</div>
      </div>
      <div class="panel" style="padding:14px 16px;">
        <div style="font-size:11px;font-weight:800;text-transform:uppercase;color:var(--text-muted);">Avg Technical Score</div>
        <div style="font-size:26px;font-weight:900;margin:4px 0;color:var(--accent);">${k.avg_technical_score !== null && k.avg_technical_score !== undefined ? Number(k.avg_technical_score).toFixed(2) : "—"} <span style="font-size:13px;color:var(--text-muted);">/ 6</span></div>
        <div style="font-size:12px;color:var(--text-secondary);">Across scored answers</div>
      </div>
      <div class="panel" style="padding:14px 16px;">
        <div style="font-size:11px;font-weight:800;text-transform:uppercase;color:var(--text-muted);">Hire Rate</div>
        <div style="font-size:26px;font-weight:900;margin:4px 0;color:var(--emerald);">${k.hire_rate_pct}%</div>
        <div style="font-size:12px;color:var(--text-secondary);">Strong Hire + Hire decisions</div>
      </div>
      <div class="panel" style="padding:14px 16px;">
        <div style="font-size:11px;font-weight:800;text-transform:uppercase;color:var(--text-muted);">Question Bank</div>
        <div style="font-size:26px;font-weight:900;margin:4px 0;">${k.total_questions}</div>
        <div style="font-size:12px;color:var(--text-secondary);">${k.reviewed_questions} reviewed · ${k.total_questions - k.reviewed_questions} draft</div>
      </div>
    </div>

    ${companyTableHtml}

    <div class="cockpit-grid" style="margin-bottom:18px;">
      <div class="panel">
        <div class="panel-header"><h3 class="panel-title">📊 ${ar ? "متوسط الأداء حسب التصنيف" : "Score Performance by Category"}</h3></div>
        ${catRows || `<div style="color:var(--text-muted);font-size:13px;padding:12px 0;">Score interview answers to populate category benchmarks.</div>`}
      </div>

      <div style="display:flex;flex-direction:column;gap:16px;">
        <div class="panel">
          <div class="panel-header"><h3 class="panel-title">🎯 ${ar ? "توزيع قرارات التوظيف" : "Hiring Decision Distribution"}</h3></div>
          ${decHtml}
        </div>
        <div class="panel">
          <div class="panel-header"><h3 class="panel-title">🎙 ${ar ? "نشاط المحاورين" : "Interviewer Activity"}</h3></div>
          <div style="overflow-x:auto;">
            <table class="data-table">
              <thead><tr><th>Interviewer</th><th>Company</th><th>Sessions</th><th>Avg Score</th></tr></thead>
              <tbody>${ivRows || `<tr><td colspan="4" style="color:var(--text-muted);">No sessions yet.</td></tr>`}</tbody>
            </table>
          </div>
        </div>
      </div>
    </div>

    <div class="panel">
      <div class="panel-header"><h3 class="panel-title">🕒 ${ar ? "أحدث المقابلات" : "Recent Interviews"}</h3></div>
      <div style="overflow-x:auto;">
        <table class="data-table">
          <thead><tr><th>Candidate</th><th>Company</th><th>Interviewer</th><th>Progress</th><th>Status</th><th>Action</th></tr></thead>
          <tbody>${recentRows || `<tr><td colspan="6" style="color:var(--text-muted);">No interviews in this company scope yet.</td></tr>`}</tbody>
        </table>
      </div>
    </div>
  `;
}

/* ==========================================================================
   1. TODAY VIEW (Action-First: Resume · Needs Wrap-Up · Start New Interview)
   ========================================================================== */
async function renderToday() {
  const box = document.getElementById("viewContainer");
  const [dash, sessions] = await Promise.all([api("/api/dashboard"), api("/api/sessions")]);
  const ar = isArUi();
  const s = dash.stats;

  const activeList = sessions.filter((x) => x.status === "active");
  const needsWrapup = activeList.filter((x) => x.evaluated_count > 0);
  const inProgressOnly = activeList.filter((x) => x.evaluated_count === 0);
  const completedList = sessions.filter((x) => x.status === "completed").slice(0, 5);

  const draftWarn =
    s.draft_questions > 0
      ? `<div class="alert-banner" style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:10px;">
          <span>⚠ ${
            ar
              ? `تنبيه جاهزية البنك: <strong>${s.draft_questions} من ${s.total_questions}</strong> سؤالاً لا تزال في حالة مسودة (Draft) غير مراجعة.`
              : `Bank Readiness Notice: <strong>${s.draft_questions} of ${s.total_questions}</strong> questions are still unreviewed drafts. Review answers in Question Library before live interviews.`
          }</span>
          <button class="btn btn-sm" onclick="navigate('library', {status:'draft'})">
            ${ar ? "مراجعة المسودات ←" : "Review Drafts →"}
          </button>
        </div>`
      : "";

  const sessionActionCard = (item, badgeTxt, badgeCls, primaryLbl, onPrimary) => `
    <div class="suggestion-card" style="flex-direction:row;align-items:center;justify-content:space-between;flex-wrap:wrap;gap:12px;">
      <div>
        <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
          <strong style="font-size:15px;">${esc(item.candidate_name)}</strong>
          <span class="badge badge-level">${esc(item.target_role.toUpperCase())}</span>
          <span class="badge ${badgeCls}">${esc(badgeTxt)}</span>
        </div>
        <div style="font-size:12.5px;color:var(--text-secondary);margin-top:3px;">
          ${ar ? `${item.evaluated_count} مقيّم من ${item.asked_count} سؤال` : `${item.evaluated_count} scored / ${item.asked_count} asked`}
          · <span class="ltr-num">${fmtClock(item.elapsed_sec)}</span>
          ${item.interviewer_name ? `· 👤 ${esc(item.interviewer_name)}` : ""}
        </div>
      </div>
      <div style="display:flex;gap:8px;">
        <button class="btn btn-sm btn-primary" onclick="${onPrimary}">${esc(primaryLbl)}</button>
        <button class="btn btn-sm btn-ghost" onclick="navigate('interviews', {tab:'reports', sessionId:'${esc(item.id)}'})">
          ${ar ? "التقرير" : "Report"}
        </button>
      </div>
    </div>`;

  box.innerHTML = `
    ${draftWarn}

    <!-- Hero Action Strip: Start / Prepare / Decide -->
    <div class="panel" style="margin-bottom:20px;display:flex;align-items:center;justify-content:space-between;flex-wrap:wrap;gap:16px;">
      <div>
        <h2 style="margin:0 0 4px;font-size:20px;">${ar ? "استوديو المقابلات التقنية — جاهز للانطلاق" : "Ready to run a structured Java interview?"}</h2>
        <div style="font-size:13.5px;color:var(--text-secondary);">
          ${ar ? "حضّر الخطة، أجرِ المقابلة في وضع التركيز، وقرّر بناءً على الأدلة." : "Pick a candidate, confirm the role plan, run in Focus Cockpit, and decide from evidence."}
        </div>
      </div>
      <div style="display:flex;gap:10px;flex-wrap:wrap;">
        <button class="btn btn-primary" style="padding:10px 18px;font-size:14.5px;" onclick="navigate('start')">
          ▶ ${esc(t("btn_new_interview"))}
        </button>
        <button class="btn" onclick="navigate('library')">
          ${ar ? "مكتبة الأسئلة" : "Browse Library"} (${s.total_questions})
        </button>
      </div>
    </div>

    <div class="grid-2">
      <!-- Column 1: Resume & Needs Wrap-Up -->
      <div class="panel">
        <div class="panel-header">
          <h3 class="panel-title">${ar ? "استئناف المقابلات وبانتظار الإنهاء" : "Resume & Needs Wrap-Up"}</h3>
          <span class="badge badge-topic">${activeList.length}</span>
        </div>
        ${
          activeList.length === 0
            ? `<p style="color:var(--text-secondary);margin:8px 0;">${ar ? "لا توجد مقابلات مفتوحة حالياً." : "No open interviews right now. Click Start New Interview above."}</p>`
            : needsWrapup
                .map((x) =>
                  sessionActionCard(
                    x,
                    ar ? "يحتاج إنهاء وقرار" : "Needs Wrap-Up",
                    "badge-draft",
                    ar ? "استئناف / إنهاء" : "Resume / Finish",
                    `resumeSession('${esc(x.id)}')`
                  )
                )
                .join("") +
              inProgressOnly
                .map((x) =>
                  sessionActionCard(
                    x,
                    ar ? "قيد التقدم" : "In Progress",
                    "badge-medium",
                    ar ? "استئناف المقابلة" : "Resume",
                    `resumeSession('${esc(x.id)}')`
                  )
                )
                .join("")
        }
      </div>

      <!-- Column 2: Recent Decisions -->
      <div class="panel">
        <div class="panel-header">
          <h3 class="panel-title">${ar ? "أحدث القرارات والتقارير المكتملة" : "Recently Completed Decisions"}</h3>
          <button class="btn btn-sm btn-ghost" onclick="navigate('interviews')">${ar ? "عرض الكل ←" : "View All →"}</button>
        </div>
        ${
          completedList.length === 0
            ? `<p style="color:var(--text-secondary);margin:8px 0;">${ar ? "لم تكتمل أي مقابلة بعد." : "No completed interviews yet."}</p>`
            : completedList
                .map((x) =>
                  sessionActionCard(
                    x,
                    x.final_recommendation || "Completed",
                    "badge-reviewed",
                    ar ? "فتح التقرير" : "Open Report",
                    `navigate('interviews', {tab:'reports', sessionId:'${esc(x.id)}'})`
                  )
                )
                .join("")
        }
      </div>
    </div>
  `;
}

window.resumeSession = function (id) {
  state.activeSessionId = id;
  state.activeSqIndex = -1;
  state.evalDraft = null;
  state.isLiveRunning = true;
  localStorage.setItem("iq_active_session", id);
  applyLocaleAndTheme();
  navigate("active", { sessionId: id });
};

/* ==========================================================================
   2. START NEW INTERVIEW (Role Presets First + Optional Customize Plan + Draft Warning)
   ========================================================================== */
async function renderStartInterview() {
  await bootstrapReferenceData();
  const [candidates, dash, allQuestions] = await Promise.all([
    api("/api/candidates"),
    api("/api/dashboard"),
    api("/api/questions"),
  ]);
  const ar = isArUi();
  const box = document.getElementById("viewContainer");

  const candOpts = candidates
    .map((c) => `<option value="${esc(c.id)}">${esc(c.display_name)} (${esc(c.target_role)})</option>`)
    .join("");

  const defaultTplSlug = state.templates.find((x) => x.slug === "senior-backend")?.slug || state.templates[0]?.slug || "";

  const roleCardsHtml = state.templates
    .map((tp) => {
      const topicCount = Object.keys(tp.topic_weights || {}).length;
      return `
        <button type="button" class="role-card ${tp.slug === defaultTplSlug ? "selected" : ""}" data-tpl="${esc(tp.slug)}">
          <div style="display:flex;justify-content:space-between;align-items:center;gap:6px;">
            <strong style="font-size:14.5px;">${esc(ar ? tp.name_ar : tp.name_en)}</strong>
            <span class="badge badge-level">${tp.default_time_budget_min}m</span>
          </div>
          <div style="font-size:12px;color:var(--text-secondary);margin-top:6px;">
            ${topicCount} ${ar ? "تصنيفات مقترحة" : "recommended categories"} · ${esc(tp.target_role.toUpperCase())}
          </div>
        </button>`;
    })
    .join("");

  const byTopic = {};
  allQuestions.forEach((q) => {
    if (!byTopic[q.topic]) byTopic[q.topic] = [];
    byTopic[q.topic].push(q);
  });

  const topicRows = state.topics
    .map((tp) => {
      const qs = byTopic[tp.slug] || [];
      const sampleOpts = qs
        .map(
          (q) =>
            `<option value="${esc(q.id)}">${esc(q.id)} (L${q.level}) — ${esc((ar ? q.ar.question : q.en.question).slice(0, 62))}…</option>`
        )
        .join("");
      return `
      <tr>
        <td>
          <label style="display:flex;align-items:center;gap:8px;cursor:pointer;">
            <input type="checkbox" class="st-topic-chk" data-slug="${esc(tp.slug)}" ${!tp.is_optional ? "checked" : ""} />
            <strong>${esc(ar ? tp.name_ar : tp.name_en)}</strong>
            <span class="badge badge-topic">${tp.question_count}</span>
          </label>
        </td>
        <td style="width:165px;">
          <select class="select st-topic-lvl" data-slug="${esc(tp.slug)}" style="padding:6px 8px;font-size:12.5px;">
            <option value="1">Level 1 · Basic</option>
            <option value="2">Level 2 · Practical</option>
            <option value="3" selected>Level 3 · Advanced</option>
            <option value="4">Level 4 · Production</option>
            <option value="5">Level 5 · Architect</option>
          </select>
        </td>
        <td style="min-width:250px;">
          <select class="select st-topic-sample" data-slug="${esc(tp.slug)}" style="padding:6px 8px;font-size:12.2px;">
            <option value="">${ar ? "✨ تلقائي (المحرك التكيفي)" : "✨ Auto (Adaptive Engine)"}</option>
            ${sampleOpts}
          </select>
        </td>
        <td style="width:82px;">
          <input type="number" step="0.2" min="0.2" max="5" class="input st-topic-weight" data-slug="${esc(tp.slug)}" value="1.5" style="padding:6px 8px;font-size:12.5px;" />
        </td>
      </tr>`;
    })
    .join("");

  const draftWarn =
    dash.stats.draft_questions > 0
      ? `<div class="alert-banner">
          ⚠ ${
            ar
              ? `<strong>تنبيه قبل البدء:</strong> ${dash.stats.draft_questions} من ${dash.stats.total_questions} سؤالاً ما زالت مسودة (Draft).`
              : `<strong>Pre-Interview Notice:</strong> ${dash.stats.draft_questions} of ${dash.stats.total_questions} questions are still marked <code>draft</code>.`
          }
        </div>`
      : "";

  box.innerHTML = `
    <div style="max-width:1040px;margin-inline:auto;">
      ${draftWarn}

      <div class="panel">
        <div class="panel-header">
          <div>
            <h2 class="panel-title">${ar ? "إعداد مقابلة جديدة" : "Configure New Interview"}</h2>
            <div style="font-size:12px;color:var(--text-secondary);margin-top:2px;">
              🏢 ${esc(state.user?.company_name || "Workspace")} · 👤 ${ar ? "المحاور:" : "Interviewer:"} <strong>${esc(state.user?.name || "Interviewer")}</strong>
            </div>
          </div>
          <div style="display:flex;gap:8px;align-items:center;">
            <button class="btn btn-sm btn-secondary" onclick="openJdBlueprintModal()">📄 ${ar ? "توليد من الوصف الوظيفي (JD)" : "Generate from Job Description"}</button>
            <button class="btn btn-sm btn-ghost" onclick="navigate('today')">← ${ar ? "عودة" : "Back"}</button>
          </div>
        </div>

        <div class="grid-2">
          <div class="form-group">
            <label class="form-label">${ar ? "مرشح جديد (الاسم أو الرمز)" : "New Candidate Name or Alias"}</label>
            <input class="input" id="candNameInput" placeholder="e.g. Layla M. / Candidate-204" />
          </div>
          <div class="form-group">
            <label class="form-label">${ar ? "أو اختر مرشحاً مسجلاً" : "Or Pick Existing Candidate"}</label>
            <select class="select" id="existingCandSelect">
              <option value="">${ar ? "— إنشاء مرشح جديد —" : "— Create new candidate —"}</option>
              ${candOpts}
            </select>
          </div>
        </div>

        <div class="grid-2" id="newCandMeta">
          <div class="form-group">
            <label class="form-label">${ar ? "سنوات الخبرة (اختياري)" : "Years of Experience (Optional)"}</label>
            <input type="number" min="0" max="40" class="input" id="candExpInput" placeholder="6" />
          </div>
          <div class="form-group">
            <label class="form-label">${ar ? "المدة الزمنية (دقيقة)" : "Time Budget (Minutes)"}</label>
            <input type="number" class="input" id="budgetInput" value="75" min="15" max="240" />
          </div>
        </div>

        <div style="display:grid;grid-template-columns:1fr 1fr 1fr;gap:10px;margin-bottom:10px;">
          <div class="form-group">
            <label class="form-label">${ar ? "نمط المقابلة (Interview Mode)" : "Interview Mode"}</label>
            <select class="select" id="interviewModeSelect">
              <option value="combined">Combined (Theory + Coding + Behavioral)</option>
              <option value="theory">Theory & Architecture Deep-Dive</option>
              <option value="coding">Coding & Debugging Focus</option>
              <option value="behavioral">Behavioral & Leadership</option>
            </select>
          </div>
          <div class="form-group">
            <label class="form-label">${ar ? "موعد المقابلة (اختياري)" : "Scheduled Time (Optional)"}</label>
            <input type="datetime-local" class="input" id="scheduledAtInput" />
          </div>
          <div class="form-group">
            <label class="form-label">${ar ? "رابط الاجتماع (اختياري)" : "Meeting Link (Optional)"}</label>
            <input class="input" id="meetingLinkInput" placeholder="https://meet.google.com/..." />
          </div>
        </div>

        <label class="form-label" style="margin-top:4px;display:block;">${ar ? "1. اختر قالب الدور (يحدد التصنيفات المقترحة تلقائياً)" : "1. Role Preset (Pre-selects recommended categories)"}</label>
        <div class="role-cards" id="roleCards">${roleCardsHtml}</div>

        <!-- Direct Category Selection & Sample Question Picker per Category -->
        <div style="margin-block:12px 20px;">
          <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:8px;flex-wrap:wrap;gap:8px;">
            <strong style="font-size:13.5px;color:var(--accent);">
              🎯 ${ar ? "2. اختر التصنيفات للاختبار وحدد سؤالاً نموذجياً من كل تصنيف (اختياري)" : "2. Select Categories to Test & Pick Sample Question per Category"}
            </strong>
            <div style="display:flex;gap:6px;">
              <button type="button" class="btn btn-sm btn-ghost" id="btnSelectAllCats">${ar ? "تحديد الكل" : "Select All"}</button>
              <button type="button" class="btn btn-sm btn-ghost" id="btnClearCats">${ar ? "إلغاء الكل" : "Clear"}</button>
            </div>
          </div>
          <div class="table-scroll" style="max-height:360px;overflow-y:auto;border:1px solid var(--border-subtle);border-radius:10px;">
            <table class="data-table">
              <thead>
                <tr>
                  <th>${ar ? "التصنيف (Category)" : "Category"}</th>
                  <th>${ar ? "مستوى البداية" : "Start Level"}</th>
                  <th>${ar ? "سؤال نموذجي (Sample Question)" : "Sample Question (Optional)"}</th>
                  <th>${ar ? "الوزن" : "Weight"}</th>
                </tr>
              </thead>
              <tbody>${topicRows}</tbody>
            </table>
          </div>
        </div>

        <button class="btn btn-primary" style="width:100%;padding-block:12px;font-size:15px;" id="launchSessionBtn">
          ⚡ ${ar ? "بدء المقابلة في وضع التركيز" : "Launch Live Interview"}
        </button>
      </div>
    </div>
  `;

  let selectedTplSlug = defaultTplSlug;
  const syncTemplateToTable = () => {
    const tpl = state.templates.find((x) => x.slug === selectedTplSlug);
    if (!tpl) return;
    document.getElementById("budgetInput").value = tpl.default_time_budget_min;
    document.querySelectorAll(".st-topic-chk").forEach((chk) => {
      const s = chk.getAttribute("data-slug");
      const has = Object.prototype.hasOwnProperty.call(tpl.topic_weights, s);
      chk.checked = has;
      const wEl = document.querySelector(`.st-topic-weight[data-slug="${s}"]`);
      const lEl = document.querySelector(`.st-topic-lvl[data-slug="${s}"]`);
      if (has && wEl) wEl.value = tpl.topic_weights[s];
      if (has && lEl && tpl.starting_levels[s]) lEl.value = tpl.starting_levels[s];
    });
  };

  document.querySelectorAll(".role-card").forEach((card) => {
    card.addEventListener("click", () => {
      selectedTplSlug = card.getAttribute("data-tpl");
      document.querySelectorAll(".role-card").forEach((c) => c.classList.toggle("selected", c === card));
      syncTemplateToTable();
    });
  });
  syncTemplateToTable();

  document.getElementById("btnSelectAllCats").addEventListener("click", () => {
    document.querySelectorAll(".st-topic-chk").forEach((c) => (c.checked = true));
  });
  document.getElementById("btnClearCats").addEventListener("click", () => {
    document.querySelectorAll(".st-topic-chk").forEach((c) => (c.checked = false));
  });

  document.getElementById("existingCandSelect").addEventListener("change", (e) => {
    document.getElementById("candNameInput").disabled = Boolean(e.target.value);
  });

  document.getElementById("launchSessionBtn").addEventListener("click", async () => {
    try {
      let candId = document.getElementById("existingCandSelect").value;
      const tpl = state.templates.find((x) => x.slug === selectedTplSlug);
      const role = tpl ? tpl.target_role : "senior";

      if (!candId) {
        const name = document.getElementById("candNameInput").value.trim();
        if (!name) {
          toast(ar ? "يرجى إدخال اسم أو رمز المرشح" : "Please enter candidate name or alias");
          return;
        }
        const expRaw = document.getElementById("candExpInput").value;
        const created = await api("/api/candidates", {
          method: "POST",
          body: JSON.stringify({
            display_name: name,
            target_role: role,
            years_experience: expRaw ? Number(expRaw) : null,
            reference_code: "",
            notes: "",
          }),
        });
        candId = created.id;
      }

      const chosenTopics = [];
      const sampleQuestionIds = [];
      document.querySelectorAll(".st-topic-chk:checked").forEach((chk) => {
        const s = chk.getAttribute("data-slug");
        const w = Number(document.querySelector(`.st-topic-weight[data-slug="${s}"]`).value || 1.0);
        const l = Number(document.querySelector(`.st-topic-lvl[data-slug="${s}"]`).value || 2);
        const sampleQ = document.querySelector(`.st-topic-sample[data-slug="${s}"]`)?.value;
        chosenTopics.push({ topic_slug: s, weight: w, start_level: l });
        if (sampleQ) sampleQuestionIds.push(sampleQ);
      });

      if (chosenTopics.length === 0) {
        toast(ar ? "اختر تصنيفاً واحداً على الأقل" : "Please select at least one category to test");
        return;
      }

      const session = await api("/api/sessions", {
        method: "POST",
        body: JSON.stringify({
          candidate_id: candId,
          target_role: role,
          template_slug: selectedTplSlug,
          ui_lang: state.langMode,
          time_budget_min: Number(document.getElementById("budgetInput").value || 60),
          interview_mode: document.getElementById("interviewModeSelect")?.value || "combined",
          scheduled_at: document.getElementById("scheduledAtInput")?.value || null,
          meeting_link: document.getElementById("meetingLinkInput")?.value?.trim() || "",
          topics: chosenTopics,
          sample_question_ids: sampleQuestionIds,
        }),
      });

      state.activeSessionId = session.session.id;
      state.activeSqIndex = 0;
      state.evalDraft = null;
      state.isLiveRunning = true;
      state.timerPaused = false;
      localStorage.setItem("iq_active_session", state.activeSessionId);
      applyLocaleAndTheme();

      // If no explicit sample questions were chosen, ask top opening adaptive suggestion
      if (sampleQuestionIds.length === 0 && session.adaptive?.suggestions?.length > 0) {
        await api(`/api/sessions/${state.activeSessionId}/ask`, {
          method: "POST",
          body: JSON.stringify({
            question_id: session.adaptive.suggestions[0].question_id,
            origin: "suggested",
          }),
        });
      }

      navigate("active", { sessionId: state.activeSessionId });
    } catch (err) {
      toast(err.message);
    }
  });
}

/* ==========================================================================
   3. OPTION A: FOCUS COCKPIT (Topics Rail | Question & Probes | Unified Score 1-6)
   ========================================================================== */
async function renderFocusCockpit(sessionId) {
  clearInterval(state.timerHandle);
  const box = document.getElementById("viewContainer");
  if (!sessionId) {
    state.isLiveRunning = false;
    applyLocaleAndTheme();
    navigate("today");
    return;
  }

  try {
    const detail = await api(`/api/sessions/${sessionId}`);
    state.sessionDetail = detail;
    state.isLiveRunning = detail.session.status === "active";
    state.timerPaused = Boolean(detail.session.timer_paused);
    applyLocaleAndTheme();

    if (state.activeSqIndex < 0 || state.activeSqIndex >= detail.questions.length) {
      state.activeSqIndex = detail.questions.length - 1;
    }
    paintFocusCockpit();
    broadcastCandidateSync();
    startSessionTimer();
  } catch (err) {
    box.innerHTML = `<div class="panel"><p>${esc(err.message)}</p><button class="btn btn-primary" onclick="navigate('today')">Back to Today</button></div>`;
  }
}

function computeClientTimerMetrics(elapsedSec, budgetMin) {
  const elapsed = Math.max(0, Number(elapsedSec || 0));
  const budgetSec = Math.max(1, Number(budgetMin || 60)) * 60;
  const remainingSec = Math.max(0, budgetSec - elapsed);
  const overrunSec = Math.max(0, elapsed - budgetSec);
  const warningLevel =
    overrunSec > 0
      ? "overrun"
      : remainingSec <= 300 || remainingSec * 100 <= budgetSec * 15
        ? "approaching"
        : "ok";
  return { elapsed, budgetSec, remainingSec, overrunSec, warningLevel };
}

function formatTimerChipHtml(s, paused) {
  const m = computeClientTimerMetrics(s.elapsed_sec, s.time_budget_min);
  const prefix = paused ? "⏸ " : "";
  if (m.overrunSec > 0) {
    return `${prefix}${fmtClock(m.elapsed)} / ${s.time_budget_min}:00 · +${fmtClock(m.overrunSec)}`;
  }
  return `${prefix}${fmtClock(m.elapsed)} / ${s.time_budget_min}:00 · -${fmtClock(m.remainingSec)}`;
}

function applyTimerChipStyle(el, warningLevel) {
  if (!el) return;
  if (warningLevel === "overrun") {
    el.style.borderColor = "var(--rose)";
    el.style.color = "var(--rose)";
    el.style.background = "rgba(244,63,94,0.12)";
  } else if (warningLevel === "approaching") {
    el.style.borderColor = "var(--amber)";
    el.style.color = "var(--amber)";
    el.style.background = "rgba(245,158,11,0.12)";
  } else {
    el.style.borderColor = "";
    el.style.color = "";
    el.style.background = "";
  }
}

async function persistSessionTimer() {
  if (!state.sessionDetail || state.sessionDetail.session.status === "completed") return;
  const s = state.sessionDetail.session;
  const curSq = state.sessionDetail.questions?.[state.activeSqIndex];
  try {
    await api(`/api/sessions/${s.id}/timer`, {
      method: "PUT",
      body: JSON.stringify({
        elapsed_sec: s.elapsed_sec || 0,
        timer_paused: Boolean(state.timerPaused),
        active_sq_id: curSq ? curSq.session_question_id : null,
        active_sq_time_spent_sec: curSq ? (curSq.time_spent_sec || 0) : null,
      }),
    });
  } catch {
    // Non-blocking background sync; interviewer never interrupted
  }
}

function startSessionTimer() {
  clearInterval(state.timerHandle);
  if (!state.sessionDetail || state.sessionDetail.session.status === "completed") return;
  let tickCount = 0;
  state.timerHandle = setInterval(() => {
    if (!state.sessionDetail || state.timerPaused) return;
    const s = state.sessionDetail.session;
    s.elapsed_sec = (s.elapsed_sec || 0) + 1;
    const curSq = state.sessionDetail.questions?.[state.activeSqIndex];
    if (curSq) {
      curSq.time_spent_sec = (curSq.time_spent_sec || 0) + 1;
    }
    const m = computeClientTimerMetrics(s.elapsed_sec, s.time_budget_min);
    const el = document.getElementById("liveTimerChip");
    if (el) {
      el.textContent = formatTimerChipHtml(s, state.timerPaused);
      applyTimerChipStyle(el, m.warningLevel);
    }
    const qEl = document.getElementById("liveQuestionTimerChip");
    if (qEl && curSq) {
      qEl.textContent = `Q ${fmtClock(curSq.time_spent_sec || 0)}`;
    }
    tickCount += 1;
    if (tickCount % 15 === 0) {
      persistSessionTimer();
    }
  }, 1000);
}

window.togglePauseTimer = function () {
  state.timerPaused = !state.timerPaused;
  persistSessionTimer();
  paintFocusCockpit();
  toast(state.timerPaused ? (isArUi() ? "تم إيقاف المؤقت مؤقتاً" : "Timer paused") : (isArUi() ? "استئناف المؤقت" : "Timer resumed"));
};

function initEvalDraftForQuestion(curSq) {
  if (!curSq) {
    state.evalDraft = null;
    return;
  }
  if (state.evalDraft && state.evalDraft.sq_id === curSq.session_question_id) {
    return;
  }
  const ev = curSq.evaluation;
  // CRITICAL FIX #2: Zero preselected defaults on fresh questions!
  // Nothing is highlighted until the interviewer explicitly chooses a score or flag.
  const kps = (curSq.question.knowledge_points || []).map((k) => {
    const found = ev && ev.kp_results ? ev.kp_results.find((x) => x.kp_code === k.id) : null;
    return { kp_code: k.id, status: found ? found.status : null };
  });

  state.evalDraft = {
    sq_id: curSq.session_question_id,
    score: ev && ev.outcome !== "NO_ANSWER" ? ev.score : null,
    is_memorized: ev ? ev.outcome === "MEMORIZED" || ev.memorization_flag !== "none" : false,
    is_skipped: ev ? ev.outcome === "NO_ANSWER" : false,
    practical_rating: ev ? ev.practical_rating : null,
    problem_solving_rating: ev ? ev.problem_solving_rating : null,
    depth_rating: ev ? ev.depth_rating : null,
    communication_rating: ev ? ev.communication_rating : null,
    twist_asked: ev ? ev.twist_asked : false,
    twist_passed: ev ? ev.twist_passed : null,
    hints_used: ev ? ev.hints_used : 0,
    notes: ev ? ev.notes : "",
    kp_results: kps,
  };
}

function deriveOutcomeFromDraft(ed) {
  if (ed.is_skipped) return { outcome: "NO_ANSWER", score: 1, memo: "none" };
  if (ed.is_memorized) {
    return {
      outcome: "MEMORIZED",
      score: ed.score || 2,
      memo: ed.twist_asked && ed.twist_passed === false ? "confirmed" : "suspected",
    };
  }
  const s = ed.score || 3;
  const outcome =
    s >= 6 ? "EXCEPTIONAL" : s === 5 ? "STRONG" : s === 4 ? "CORRECT" : s === 3 ? "PARTIAL" : "INCORRECT";
  const memo = ed.twist_asked && ed.twist_passed === false ? "confirmed" : "none";
  return { outcome, score: s, memo };
}

function syncDraftFromDom() {
  if (!state.evalDraft) return;
  const ed = state.evalDraft;
  const readOptInt = (id) => {
    const el = document.getElementById(id);
    return el && el.value ? Number(el.value) : null;
  };
  const twistChk = document.getElementById("twistAskedChk");
  const twistSel = document.getElementById("twistPassedSel");
  const notesBox = document.getElementById("evalNotesBox");

  if (twistChk) ed.twist_asked = twistChk.checked;
  if (twistSel) ed.twist_passed = twistSel.value !== "" ? twistSel.value === "true" : null;
  if (notesBox) ed.notes = notesBox.value;
  const evQ = document.getElementById("evQuoteBox");
  const evM = document.getElementById("evMisconBox");
  const evN = document.getElementById("evNextValBox");
  if (evQ) ed.evidence_quote = evQ.value;
  if (evM) ed.misconception = evM.value;
  if (evN) ed.next_validation = evN.value;
  if (document.getElementById("dimPractical")) ed.practical_rating = readOptInt("dimPractical");
  if (document.getElementById("dimProblem")) ed.problem_solving_rating = readOptInt("dimProblem");
  if (document.getElementById("dimDepth")) ed.depth_rating = readOptInt("dimDepth");
  if (document.getElementById("dimComm")) ed.communication_rating = readOptInt("dimComm");
}

function paintFocusCockpit() {
  const d = state.sessionDetail;
  const s = d.session;
  const ar = isArUi();
  const box = document.getElementById("viewContainer");
  const curSq = d.questions[state.activeSqIndex] || null;
  initEvalDraftForQuestion(curSq);

  const promptLang = state.cockpitPromptLang || (ar ? "ar" : "en");
  const askedByTopic = {};
  d.questions.forEach((q) => {
    askedByTopic[q.topic_slug] = (askedByTopic[q.topic_slug] || 0) + 1;
  });

  const coveredCount = d.topics.filter((tp) => (askedByTopic[tp.topic_slug] || 0) > 0).length;
  const curTopicObj = d.topics.find((tp) => tp.topic_slug === d.current_topic_slug) || d.topics[0];
  const curTopicLabel = curTopicObj ? (ar ? curTopicObj.name_ar : curTopicObj.name_en) : d.current_topic_slug;

  const topicMenuItems = d.topics
    .map((tp) => {
      const cnt = askedByTopic[tp.topic_slug] || 0;
      const isCur = tp.topic_slug === d.current_topic_slug;
      return `
        <button class="dropdown-item" style="${isCur ? "background:var(--accent-soft);color:var(--accent);" : ""}"
                onclick="closeAllMenus(); switchTopicCursor('${esc(tp.topic_slug)}')">
          <span>${isCur ? "● " : cnt > 0 ? "✓ " : "○ "}${esc(ar ? tp.name_ar : tp.name_en)}</span>
          <span style="font-size:11.5px;color:var(--text-muted);">${cnt} Q${tp.ceiling_level ? ` · Ceil L${tp.ceiling_level}` : ""}</span>
        </button>`;
    })
    .join("");

  const qHistoryItems = d.questions
    .map(
      (q, idx) => `
      <button class="dropdown-item" style="${idx === state.activeSqIndex ? "background:var(--accent-soft);color:var(--accent);" : ""}"
              onclick="closeAllMenus(); selectSessionQuestion(${idx})">
        <span>Q${idx + 1}: <code dir="ltr">${esc(q.question.id)}</code></span>
        <span>${q.evaluation ? (q.evaluation.outcome === "NO_ANSWER" ? "Skipped" : `${q.evaluation.score}/6`) : "Unrated"}</span>
      </button>`
    )
    .join("");

  const closeBanner =
    d.adaptive && d.adaptive.should_close_topic
      ? `<div class="alert-banner" style="display:flex;justify-content:space-between;align-items:center;gap:10px;margin-bottom:0;">
          <span>⚠ ${esc(ar ? d.adaptive.close_reason_ar : d.adaptive.close_reason_en)}</span>
          <button class="btn btn-sm" onclick="closeCurrentTopic('${esc(d.current_topic_slug)}')">${ar ? "إغلاق الموضوع" : "Close Topic"}</button>
        </div>`
      : "";

  const q = curSq ? curSq.question : null;
  const ed = state.evalDraft;
  const easierId = q?.links?.easier?.[0] || null;
  const harderId = q?.links?.harder?.[0] || null;
  const topSug = d.adaptive?.suggestions?.[0] || null;

  // Render Single-Focus Main Content
  let mainBodyHtml = "";
  if (!curSq || !q) {
    mainBodyHtml = renderEmptyQuestionCard();
  } else {
    const qText = promptLang === "ar" ? q.ar.question : q.en.question;
    const twistTxt = promptLang === "ar" ? (q.twist_probe?.ar || q.twist_probe?.en || "") : (q.twist_probe?.en || "");
    const kpItemsHtml = (q.knowledge_points || [])
      .map((k) => {
        const cur = (ed.kp_results.find((x) => x.kp_code === k.id) || { status: null }).status;
        const cls = cur === "hit" ? "kp-hit" : cur === "partial" ? "kp-partial" : cur === "missed" ? "kp-missed" : "";
        const sym = cur === "hit" ? "✓" : cur === "partial" ? "~" : cur === "missed" ? "✗" : "";
        return `
          <button type="button" class="zen-kp-item ${cls}" data-kp-cycle="${esc(k.id)}" title="${ar ? "اضغط: أصاب ✓ ← جزئي ~ ← فاته ✗" : "Tap to cycle: Hit ✓ → Partial ~ → Missed ✗"}">
            <span class="zen-kp-box">${sym}</span>
            <span>${formatCodeInline(k.text)}</span>
          </button>`;
      })
      .join("");

    // Staged Incident Progressive Clues (only shown for staged-incident questions)
    let stagedHtml = "";
    if (q.scenario_steps && q.scenario_steps.length > 0) {
      const revealed = Math.max(1, curSq.revealed_steps || 1);
      const stepsCards = q.scenario_steps
        .slice(0, revealed)
        .map((st, idx) => {
          const noteVal = (curSq.step_notes && curSq.step_notes[idx]) || "";
          return `
            <div class="lang-box" style="margin-bottom:8px;border-inline-start:3px solid var(--rose);">
              <strong>${esc(promptLang === "ar" ? st.title_ar : st.title_en)}</strong>
              <p style="margin:4px 0;">${formatCodeInline(promptLang === "ar" ? st.clue_ar : st.clue_en)}</p>
              <input class="input incident-step-note" data-step-idx="${idx}" placeholder="${ar ? "استنتاج المرشح..." : "Candidate inquiry & conclusion..."}" value="${esc(noteVal)}" style="margin-top:6px;" />
            </div>`;
        })
        .join("");
      stagedHtml = `
        <div class="twist-box" style="margin:0;background:var(--rose-soft);border-color:rgba(244,63,94,0.35);">
          <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:8px;">
            <strong>🚨 ${ar ? "أدلة الحادثة" : "Incident Clues"} (${revealed}/${q.scenario_steps.length})</strong>
            <div style="display:flex;gap:6px;">
              <button class="btn btn-sm" onclick="saveIncidentSteps('${esc(curSq.session_question_id)}', ${revealed})">Save</button>
              ${revealed < q.scenario_steps.length ? `<button class="btn btn-sm btn-primary" onclick="saveIncidentSteps('${esc(curSq.session_question_id)}', ${revealed + 1})">Reveal Clue ${revealed + 1}</button>` : ""}
            </div>
          </div>
          ${stepsCards}
        </div>`;
    }

    // Expandable Full Answer + Twist OR Hints & Playbook drawer
    let drawerHtml = "";
    if (state.zenDrawer === "answer") {
      const critList = (q.evaluation_criteria || []).map((c) => `<li>${formatCodeInline(c)}</li>`).join("");
      const strongList = (q.strong_indicators || []).map((x) => `<li>${formatCodeInline(x)}</li>`).join("");
      const weakList = (q.weak_indicators || []).concat((q.misconceptions || []).map((m) => `Misconception: ${m}`)).map((x) => `<li>${formatCodeInline(x)}</li>`).join("");
      drawerHtml = `
        <div class="answer-key-box" style="margin:12px 0 0;">
          ${
            twistTxt
              ? `<div style="margin-bottom:10px;padding-bottom:10px;border-bottom:1px dashed var(--border-subtle);">
                  <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;">
                    <strong style="color:var(--amber);">⚡ ${ar ? "سؤال الالتفاف (What If / Twist):" : "What If (Twist Probe):"}</strong>
                    <div style="display:flex;gap:8px;align-items:center;">
                      <label style="font-size:12px;cursor:pointer;"><input type="checkbox" id="twistAskedChk" ${ed.twist_asked ? "checked" : ""} /> ${ar ? "طُرح" : "Asked"}</label>
                      <select class="select" id="twistPassedSel" style="width:auto;padding:2px 8px;font-size:12px;">
                        <option value="" ${ed.twist_passed === null ? "selected" : ""}>— Result —</option>
                        <option value="true" ${ed.twist_passed === true ? "selected" : ""}>✓ Adapted</option>
                        <option value="false" ${ed.twist_passed === false ? "selected" : ""}>✕ Broke</option>
                      </select>
                    </div>
                  </div>
                  <p style="margin:5px 0 0;font-size:13.8px;" dir="${promptLang === "ar" ? "rtl" : "ltr"}">${formatCodeInline(twistTxt)}</p>
                </div>`
              : ""
          }
          ${critList ? `<div style="font-size:12.5px;font-weight:700;color:var(--emerald);">${ar ? "إجابة الـ Twist ومعيار الاجتياز:" : "Expected Twist Answer & Passing Bar:"}</div><ul style="margin:4px 0 10px;padding-inline-start:18px;font-size:13px;">${critList}</ul>` : ""}
          <div class="grid-2">
            <div><strong style="color:var(--emerald);font-size:12.5px;">✓ ${esc(t("strong_title"))}</strong><ul style="margin:4px 0 0;padding-inline-start:18px;font-size:12.5px;">${strongList}</ul></div>
            <div><strong style="color:var(--rose);font-size:12.5px;">⚑ ${esc(t("weak_title"))}</strong><ul style="margin:4px 0 0;padding-inline-start:18px;font-size:12.5px;">${weakList}</ul></div>
          </div>
        </div>`;
    } else if (state.zenDrawer === "hints") {
      const rawHints = promptLang === "ar" ? (q.hints?.ar?.length ? q.hints.ar : q.hints?.en || []) : (q.hints?.en?.length ? q.hints.en : q.hints?.ar || []);
      const hintsHtml = rawHints
        .map(
          (h, i) => `
          <div class="hint-row">
            <div><strong>#${i + 1}:</strong> ${formatCodeInline(h)}</div>
            <button type="button" class="btn btn-sm btn-ghost" onclick="recordHintUsed()">${ar ? "+1 تلميح" : "+1 Hint"}</button>
          </div>`
        )
        .join("");
      const pb = getInteractionPlaybook(q.type, ar)
        .map((st) => `<div class="playbook-step"><strong>${esc(st.title)}</strong><div>${esc(st.body)}</div></div>`)
        .join("");
      drawerHtml = `
        <div class="playbook-box" style="margin:12px 0 0;">
          <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:6px;">
            <strong style="color:var(--accent);">💡 ${ar ? "تلميحات التوجيه ودليل التفاعل" : "Coaching Hints & Interaction Playbook"}</strong>
            <span class="badge badge-topic">${ar ? `تلميحات مستخدمة: ${ed.hints_used}` : `Hints Used: ${ed.hints_used}`}</span>
          </div>
          ${hintsHtml}
          <div class="playbook-steps">${pb}</div>
        </div>`;
    }

    mainBodyHtml = `
      <!-- Full-Width Single-Language Question Card -->
      <div class="zen-question-card">
        <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;margin-bottom:12px;">
          <div style="display:flex;align-items:center;gap:7px;flex-wrap:wrap;">
            <code dir="ltr" style="font-weight:800;">${esc(q.id)}</code>
            <span class="badge badge-level">Level ${q.level}</span>
            <span class="badge badge-draft">${esc(q.type)}</span>
          </div>
          <div class="segmented" role="group" aria-label="Question Language">
            <button type="button" class="seg-btn ${promptLang === "en" ? "active" : ""}" onclick="setCockpitPromptLang('en')">EN</button>
            <button type="button" class="seg-btn ${promptLang === "ar" ? "active" : ""}" onclick="setCockpitPromptLang('ar')">ع</button>
          </div>
        </div>
        <p class="zen-question-text" lang="${promptLang}" dir="${promptLang === "ar" ? "rtl" : "ltr"}">${formatCodeInline(qText)}</p>
      </div>

      ${stagedHtml}

      <!-- Listen For: 1-Tap Key Points + Expandable Answer/Twist & Hints -->
      <div class="zen-listen-card">
        <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;">
          <strong style="font-size:13.5px;color:var(--text-secondary);">
            ${ar ? "استمع لهذه النقاط (ضغطة: ✓ أصاب · ضغطتان: ~ جزئي · 3: ✗ فاته):" : "Listen for (tap: ✓ hit · 2× ~ partial · 3× ✗ missed):"}
          </strong>
          <div style="display:flex;gap:8px;flex-wrap:wrap;">
            <button type="button" class="btn btn-sm ${state.zenDrawer === "answer" ? "btn-primary" : "btn-ghost"}" onclick="toggleZenDrawer('answer')">
              ${state.zenDrawer === "answer" ? (ar ? "إخفاء الإجابة والـ Twist ▾" : "Hide full answer ▾") : (ar ? "عرض الإجابة الكاملة والـ Twist ▸" : "Show full answer & Twist ▸")}
            </button>
            <button type="button" class="btn btn-sm ${state.zenDrawer === "hints" ? "btn-primary" : "btn-ghost"}" onclick="toggleZenDrawer('hints')">
              💡 ${state.zenDrawer === "hints" ? (ar ? "إخفاء التلميحات ▾" : "Hide hints ▾") : (ar ? "التلميحات والتفاعل ▸" : "Hints & Playbook ▸")}
            </button>
          </div>
        </div>

        <div class="zen-kp-list">${kpItemsHtml || `<div style="font-size:13px;color:var(--text-muted)">No predefined key points for this ad-hoc question.</div>`}</div>
        ${drawerHtml}
      </div>

      <!-- Compact Single-Line Autosaving Note + Collapsible Structured Evidence -->
      <div class="zen-note-row">
        <strong style="font-size:13px;color:var(--text-secondary);white-space:nowrap;">${ar ? "ملاحظة:" : "Note:"}</strong>
        <input class="zen-note-input" id="evalNotesBox" value="${esc(ed.notes)}" placeholder="${ar ? "اكتب دليلاً سريعاً (يُحفظ تلقائياً)..." : "Type quick evidence note (autosaves)..."}" />
        <button type="button" class="btn btn-sm btn-ghost" id="btnSpeechDictate" style="white-space:nowrap;font-size:12px;padding:4px 7px;" onclick="toggleNoteSpeechDictation()" title="Voice Dictation (AR / EN)">🎙</button>
        <button type="button" class="btn btn-sm btn-ghost" style="white-space:nowrap;font-size:11.5px;" onclick="toggleStructuredEvidenceBox()">🔬 ${ar ? "+ أدلة" : "+ Evidence"}</button>
        <button type="button" class="btn btn-sm btn-ghost" style="white-space:nowrap;font-size:11.5px;" onclick="openCodeReviewWorkspaceModal()">💻 ${ar ? "مراجعة كود" : "Code Review"}</button>
        <button type="button" class="btn btn-sm btn-ghost" style="white-space:nowrap;font-size:11.5px;color:var(--accent);" onclick="openCockpitAiAssistModal()">🤖 ${ar ? "مساعد AI" : "AI Assist"}</button>
        <span style="font-size:11.5px;color:var(--text-muted);white-space:nowrap;" id="autosaveStatus">${curSq.evaluation ? (ar ? "محفوظ ✓" : "Saved ✓") : ""}</span>
      </div>
      <div id="structuredEvidenceWrap" class="${ed.evidence_quote || ed.misconception || ed.next_validation ? "" : "hidden"}" style="margin-top:8px;padding:10px 12px;background:var(--bg-elevated);border:1px solid var(--border-subtle);border-radius:10px;display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:8px;">
        <div>
          <label style="font-size:11px;font-weight:700;color:var(--text-muted);display:block;margin-bottom:3px;">💬 What candidate said (Evidence Quote)</label>
          <input class="input" id="evQuoteBox" style="padding:5px 8px;font-size:12.2px;" value="${esc(ed.evidence_quote || "")}" placeholder="e.g. Correctly explained Outbox pattern..." />
        </div>
        <div>
          <label style="font-size:11px;font-weight:700;color:var(--rose);display:block;margin-bottom:3px;">⚠ Misconception Observed</label>
          <input class="input" id="evMisconBox" style="padding:5px 8px;font-size:12.2px;" value="${esc(ed.misconception || "")}" placeholder="e.g. Confused volatile with atomic..." />
        </div>
        <div>
          <label style="font-size:11px;font-weight:700;color:var(--accent);display:block;margin-bottom:3px;">→ Next Validation Probe</label>
          <input class="input" id="evNextValBox" style="padding:5px 8px;font-size:12.2px;" value="${esc(ed.next_validation || "")}" placeholder="e.g. Ask about consumer idempotency..." />
        </div>
      </div>
    `;
  }

  // Pinned Always-Visible Bottom Scoring & Branching Bar
  const scorePills = [1, 2, 3, 4, 5, 6]
    .map((n) => {
      const tone = n <= 2 ? "s-low" : n === 3 ? "s-mid" : n === 4 ? "s-good" : "s-high";
      const isSel = ed && !ed.is_skipped && ed.score === n;
      return `<button type="button" class="score-pill ${tone} ${isSel ? "selected" : ""}" data-score="${n}" title="${esc(window.SCORE_LABELS[uiLang()][n])}">${n}</button>`;
    })
    .join("");

  const curTopicScoreObj = (d.live_scores?.topic_summaries || []).find((x) => x.topic_slug === d.current_topic_slug);
  const liveCatAvg = curTopicScoreObj && curTopicScoreObj.mean_score !== null ? `${curTopicScoreObj.mean_score.toFixed(1)}/6` : null;

  // Check if there is a next unrated queued sample question right in this session
  const nextQueuedIdx = d.questions.findIndex((x, idx) => idx > state.activeSqIndex && !x.evaluation);
  const reactiveNextLabel = (() => {
    if (nextQueuedIdx >= 0) {
      return ar ? `حفظ والتالي (Q${nextQueuedIdx + 1}) ↵` : `Save & Next (Q${nextQueuedIdx + 1}) ↵`;
    }
    if (ed && ed.is_skipped) return ar ? "تخطي والتالي ↵" : "Skip & Next ↵";
    if (ed && ed.is_memorized) return ar ? "حفظ (حفظ نظري) ← أبسط ↵" : "Save · Step Down ↵";
    if (ed && ed.score >= 5 && harderId) return ar ? "حفظ ← أصعب ↵" : "Save · Harder ↵";
    if (ed && ed.score && ed.score <= 2 && easierId) return ar ? "حفظ ← أبسط ↵" : "Save · Easier ↵";
    return topSug ? (ar ? "حفظ والتالي ↵" : "Save & Next ↵") : (ar ? "حفظ ✓" : "Save ✓");
  })();

  box.innerHTML = `
    <div class="zen-shell">
      <!-- Single Slim Header: Candidate · Timer · Topic Dropdown · Live Score · Share · ⋯ · Finish -->
      <header class="zen-topbar">
        <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
          <button class="btn btn-sm btn-ghost" onclick="navigate('today')" title="Exit to Today">← ${ar ? "خروج" : "Today"}</button>
          <strong style="font-size:15.5px;">${esc(s.candidate_name)}</strong>
          <span class="badge badge-level">${esc(s.target_role.toUpperCase())}</span>
          ${(() => {
            const tm = computeClientTimerMetrics(s.elapsed_sec, s.time_budget_min);
            const tStyle =
              tm.warningLevel === "overrun"
                ? "cursor:pointer;border-color:var(--rose);color:var(--rose);background:rgba(244,63,94,0.12);"
                : tm.warningLevel === "approaching"
                  ? "cursor:pointer;border-color:var(--amber);color:var(--amber);background:rgba(245,158,11,0.12);"
                  : "cursor:pointer;";
            const tTitle =
              tm.warningLevel === "overrun"
                ? (ar ? "تجاوز الوقت المخطط — انقر للإيقاف/الاستئناف (لن يتم الإغلاق تلقائياً)" : "Over time budget — click to Pause/Resume (interviewer retains control)")
                : tm.warningLevel === "approaching"
                  ? (ar ? "اقترب انتهاء الوقت المخطط — انقر للإيقاف/الاستئناف" : "Approaching time budget — click to Pause/Resume")
                  : (ar ? "انقر للإيقاف المؤقت أو الاستئناف" : "Click to Pause / Resume Timer");
            return `
              <span class="timer-chip ltr-num" id="liveTimerChip" style="${tStyle}" onclick="togglePauseTimer()" title="${esc(tTitle)}">
                ${esc(formatTimerChipHtml(s, state.timerPaused))}
              </span>
              ${curSq ? `<span class="badge badge-draft ltr-num" id="liveQuestionTimerChip" title="${ar ? "الوقت المستغرق في السؤال الحالي" : "Elapsed time on current question"}">Q ${fmtClock(curSq.time_spent_sec || 0)}</span>` : ""}
            `;
          })()}

          <!-- Topics Dropdown with Progress & Per-Topic Mean -->
          <div class="menu-wrap">
            <button class="btn btn-sm" onclick="toggleMenu('zenTopicsMenu', event)">
              ${esc(curTopicLabel)} ▾ <span class="ltr-num" style="color:var(--text-secondary)">${coveredCount}/${d.topics.length}</span>
            </button>
            <div class="dropdown-panel hidden" id="zenTopicsMenu" style="min-width:270px;max-height:60vh;overflow-y:auto;">
              ${topicMenuItems}
            </div>
          </div>

          <!-- Live Reactive Category Score Pill -->
          ${liveCatAvg ? `<span class="badge badge-reviewed ltr-num" title="Live score for this category">${liveCatAvg}</span>` : ""}

          <!-- Asked Questions Jump Dropdown -->
          <div class="menu-wrap">
            <button class="btn btn-sm btn-ghost" onclick="toggleMenu('zenHistoryMenu', event)">
              Q${state.activeSqIndex + 1}/${d.questions.length} ▾
            </button>
            <div class="dropdown-panel hidden" id="zenHistoryMenu" style="min-width:240px;max-height:55vh;overflow-y:auto;">
              ${qHistoryItems}
            </div>
          </div>

          <span style="font-size:11.5px;color:var(--text-muted);" title="Interviewer">👤 ${esc(s.interviewer_name || "Interviewer")}</span>
        </div>

        <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
          <button class="btn btn-sm" onclick="openCandidateSeparateWindow()">🖥 ${ar ? "مشاركة" : "Share"}</button>
          <div class="menu-wrap">
            <button class="btn btn-sm" onclick="toggleMenu('cockpitOverflowMenu', event)" aria-label="More Tools">⋯</button>
            <div class="dropdown-panel hidden" id="cockpitOverflowMenu">
              <button class="dropdown-item" onclick="closeAllMenus(); openManualPickerModal()">❖ ${ar ? "اختيار سؤال يدوي" : "Pick Question From Library"}</button>
              <button class="dropdown-item" onclick="closeAllMenus(); openAdhocModal()">+ ${ar ? "سؤال فوري مخصص" : "Add Ad-Hoc Question"}</button>
              <div class="dropdown-sep"></div>
              <button class="dropdown-item" onclick="closeAllMenus(); openDomainAssessmentModal()">🏢 ${ar ? "تقييم مجال العمل (6 مراحل)" : "Business Domain (6 Stages)"}</button>
              <button class="dropdown-item" onclick="closeAllMenus(); openSysDesignModal()">🏗 ${ar ? "تصميم الأنظمة والقيادة" : "System Design & Leadership"}</button>
              <button class="dropdown-item" onclick="closeAllMenus(); openOptionalDimensionsModal()">📊 ${ar ? "تقييم الأبعاد الاختيارية (التواصل)" : "Optional Ratings (Communication)"}</button>
            </div>
          </div>
          <button class="btn btn-sm btn-success" onclick="openWrapupModal()">✓ ${ar ? "إنهاء" : "Finish"}</button>
        </div>
      </header>

      <!-- Single-Focus Centered Content -->
      <div class="zen-main">
        ${closeBanner}
        ${mainBodyHtml}
      </div>

      <!-- Fixed Always-Visible Bottom Scoring & Branching Bar -->
      ${
        curSq
          ? `<footer class="zen-bottom-bar">
              <button class="btn btn-sm" ${easierId ? `onclick="askQuestionById('${esc(easierId)}','manual')"` : "disabled style='opacity:0.4;cursor:not-allowed;'"}>
                ← ${ar ? "أبسط" : "Easier"}
              </button>

              <div class="zen-score-cluster">
                <span style="font-size:12.5px;font-weight:700;color:var(--text-secondary);">${ar ? "الدرجة:" : "Score:"}</span>
                <div class="zen-score-nums">${scorePills}</div>
                <button type="button" class="flag-btn ${ed.is_memorized ? "active-memo" : ""}" id="flagMemoBtn" style="padding:6px 10px;" title="Shortcut: M">
                  ⚑ ${ar ? "حفظ" : "Memorized"}
                </button>
                <button type="button" class="flag-btn ${ed.is_skipped ? "active-skip" : ""}" id="flagSkipBtn" style="padding:6px 10px;" title="Shortcut: S">
                  ${ar ? "تخطي" : "Skip"}
                </button>
                <button class="btn btn-sm btn-primary" id="saveAndNextBtn" style="padding:7px 14px;" title="${topSug ? esc(ar ? topSug.reason_ar : topSug.reason_en) : "Ctrl+Enter"}">
                  ${esc(reactiveNextLabel)}
                </button>
              </div>

              <button class="btn btn-sm" ${harderId ? `onclick="askQuestionById('${esc(harderId)}','manual')"` : "disabled style='opacity:0.4;cursor:not-allowed;'"}>
                ${ar ? "أصعب" : "Harder"} →
              </button>
            </footer>`
          : ""
      }
    </div>
  `;

  bindFocusScoreHandlers();
}

window.setCockpitPromptLang = function (lang) {
  syncDraftFromDom();
  state.cockpitPromptLang = lang;
  paintFocusCockpit();
};

window.toggleZenDrawer = function (which) {
  syncDraftFromDom();
  state.zenDrawer = state.zenDrawer === which ? null : which;
  paintFocusCockpit();
};

window.openOptionalDimensionsModal = function () {
  if (!state.evalDraft) return;
  const ed = state.evalDraft;
  const ar = isArUi();
  const dim = (id, lbl, val) => `
    <div class="form-group">
      <label class="form-label">${esc(lbl)}</label>
      <select class="select" id="${id}">
        <option value="">— Optional —</option>
        ${[1, 2, 3, 4, 5, 6].map((n) => `<option value="${n}" ${val === n ? "selected" : ""}>${esc(window.SCORE_LABELS[uiLang()][n])}</option>`).join("")}
      </select>
    </div>`;
  openModal(
    ar ? "الأبعاد الاختيارية (التواصل معزول عن التقنية)" : "Optional Dimension Ratings (Communication Isolated)",
    `
    <div class="grid-2">
      ${dim("mDimPractical", ar ? "الفهم العملي" : "Practical Understanding", ed.practical_rating)}
      ${dim("mDimProblem", ar ? "حل المشكلات" : "Problem-Solving", ed.problem_solving_rating)}
      ${dim("mDimDepth", ar ? "العمق المعرفي" : "Depth of Knowledge", ed.depth_rating)}
      ${dim("mDimComm", ar ? "التواصل (منفصل تماماً)" : "Communication (Separate!)", ed.communication_rating)}
    </div>
    <button class="btn btn-primary" id="saveOptDimsBtn">${ar ? "تطبيق" : "Apply Ratings"}</button>
    `
  );
  document.getElementById("saveOptDimsBtn").addEventListener("click", async () => {
    const read = (id) => { const v = document.getElementById(id).value; return v ? Number(v) : null; };
    ed.practical_rating = read("mDimPractical");
    ed.problem_solving_rating = read("mDimProblem");
    ed.depth_rating = read("mDimDepth");
    ed.communication_rating = read("mDimComm");
    closeModal();
    if (ed.score || ed.is_skipped) {
      await submitEvaluation(false);
    } else {
      toast(ar ? "تم تطبيق الأبعاد — اختر درجة واضغط حفظ لتثبيتها ✓" : "Ratings applied — pick a Score & Save to persist ✓");
    }
  });
};

function renderEmptyQuestionCard() {
  const ar = isArUi();
  return `
    <div class="panel" style="padding:36px;text-align:center;">
      <h3>${ar ? "اختر سؤالاً للبدء" : "Pick an opening question to begin"}</h3>
      <button class="btn btn-primary" onclick="openManualPickerModal()">${ar ? "اختيار من المكتبة" : "Pick From Library"}</button>
    </div>`;
}

function getInteractionPlaybook(qType, ar) {
  const cueEn = {
    troubleshooting: "Ask for hypotheses first, then which exact command, log, or metric proves each before jumping to fixes.",
    "code-reading": "Let them trace the snippet line-by-line out loud; stay quiet when they pause.",
    "trade-off": "Challenge their first pick by changing one scale or consistency constraint.",
    "failure-mode": "Trace the blast radius step-by-step when the dependency hangs or crashes.",
    "staged-incident": "Do NOT reveal the next clue early! Log what they ask for before revealing.",
    "teach-back": "Act like a curious junior asking 'Wait, why?' to test deep mental models.",
    experience: "Listen for 'I' vs 'We' — ask which exact component or bug THEY personally owned.",
    scenario: "Keep them grounded in this exact scenario instead of textbook definitions.",
  };
  const cueAr = {
    troubleshooting: "اطلب الفرضيات أولاً ثم الأمر أو السجل الذي يثبت كل فرضية قبل الحل.",
    "code-reading": "دعه يتتبع الكود سطراً بسطر بصوت عالٍ وراقب اكتشافه للخلل.",
    "trade-off": "تحدّ اختياره بتغيير قيد واحد في الحمل أو الاتساق.",
    "failure-mode": "تتبع نطاق الأثر خطوة بخطوة عند توقف الخدمة التابعة.",
    "staged-incident": "لا تكشف الدليل التالي مبكراً! سجّل استنتاجه أولاً.",
    "teach-back": "اسأل 'لماذا؟' كأنك مطور مبتدئ لفحص عمق الفهم.",
    experience: "انتبه لـ 'أنا' مقابل 'نحن' واسأل عما كتبه وأصلحه بنفسه.",
    scenario: "اربط الإجابة بالسيناريو المطروح لا بالتعريفات النظرية.",
  };
  if (ar) {
    return [
      { title: "1. اطرح واصمت 5–10 ثوانٍ", body: cueAr[qType] || cueAr.scenario },
      { title: "2. اسأل 'لماذا؟' (الآلية)", body: "إذا ذكر مصطلحاً، اطلب شرح ما يحدث داخلياً خطوة بخطوة." },
      { title: "3. وجّه بتلميح عند التعثر", body: "إذا توقف >30 ثانية أعطه التلميح #1 واضغط (+1 تلميح)." },
      { title: "4. الـ Twist والتحقق", body: "اطرح سؤال Twist ثم: 'ما الأداة أو المقياس الذي يثبت ذلك في الإنتاج؟'" },
    ];
  }
  return [
    { title: "1. Ask & Pause (5–10s)", body: cueEn[qType] || cueEn.scenario },
    { title: "2. Probe WHY", body: "If they drop a buzzword, ask them to walk through the internal mechanism." },
    { title: "3. Nudge if Stuck", body: "If stalled >30s, give Hint #1 and click (+1 Hint). Never read the Answer Key." },
    { title: "4. Twist & Verify", body: "Deliver the Twist, then ask: 'What command, log, or metric proves this in prod?'" },
  ];
}


function bindFocusScoreHandlers() {
  if (!state.evalDraft) return;

  document.querySelectorAll(".score-pill").forEach((btn) => {
    btn.addEventListener("click", () => {
      syncDraftFromDom();
      state.evalDraft.is_skipped = false;
      state.evalDraft.score = Number(btn.getAttribute("data-score"));
      paintFocusCockpit();
    });
  });

  const memoBtn = document.getElementById("flagMemoBtn");
  if (memoBtn) {
    memoBtn.addEventListener("click", () => {
      syncDraftFromDom();
      state.evalDraft.is_memorized = !state.evalDraft.is_memorized;
      if (state.evalDraft.is_memorized) {
        state.evalDraft.is_skipped = false;
        if (!state.evalDraft.score) state.evalDraft.score = 2;
      }
      paintFocusCockpit();
    });
  }

  const skipBtn = document.getElementById("flagSkipBtn");
  if (skipBtn) {
    skipBtn.addEventListener("click", () => {
      syncDraftFromDom();
      state.evalDraft.is_skipped = !state.evalDraft.is_skipped;
      if (state.evalDraft.is_skipped) {
        state.evalDraft.is_memorized = false;
        state.evalDraft.score = null;
      }
      paintFocusCockpit();
    });
  }

  document.querySelectorAll("[data-kp-cycle]").forEach((btn) => {
    btn.addEventListener("click", () => {
      syncDraftFromDom();
      const code = btn.getAttribute("data-kp-cycle");
      const item = state.evalDraft.kp_results.find((x) => x.kp_code === code);
      if (item) {
        const order = [null, "hit", "partial", "missed"];
        item.status = order[(order.indexOf(item.status) + 1) % order.length];
      }
      paintFocusCockpit();
    });
  });

  document.querySelectorAll(".kp-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      syncDraftFromDom();
      const code = btn.getAttribute("data-kp");
      const st = btn.getAttribute("data-st");
      const item = state.evalDraft.kp_results.find((x) => x.kp_code === code);
      if (item) {
        // Clicking the active state again clears it back to unticked
        item.status = item.status === st ? null : st;
      }
      paintFocusCockpit();
    });
  });

  const notesEl = document.getElementById("evalNotesBox");
  if (notesEl) {
    notesEl.addEventListener("input", () => {
      state.evalDraft.notes = notesEl.value;
      clearTimeout(state.autosaveHandle);
      state.autosaveHandle = setTimeout(async () => {
        try {
          await api(`/api/sessions/${state.sessionDetail.session.id}/questions/${state.evalDraft.sq_id}/notes`, {
            method: "PUT",
            body: JSON.stringify({
              notes: state.evalDraft.notes,
              elapsed_sec: state.sessionDetail.session.elapsed_sec,
            }),
          });
          const st = document.getElementById("autosaveStatus");
          if (st) st.textContent = isArUi() ? "حُفظ تلقائياً ✓" : "Autosaved ✓";
        } catch (_) {}
      }, 650);
    });
  }

  const saveNextBtn = document.getElementById("saveAndNextBtn");
  if (saveNextBtn) saveNextBtn.addEventListener("click", () => submitEvaluation(true));

  const saveOnlyBtn = document.getElementById("saveOnlyBtn");
  if (saveOnlyBtn) saveOnlyBtn.addEventListener("click", () => submitEvaluation(false));
}

async function submitEvaluation(advanceToNext) {
  if (!state.evalDraft || !state.sessionDetail) return;
  syncDraftFromDom();
  const ed = state.evalDraft;

  if (!ed.is_skipped && !ed.score) {
    toast(isArUi() ? "اختر درجة (1–6) أو اضغط تخطي (Skip) قبل الحفظ" : "Select a score (1–6) or click Skip before saving");
    return;
  }

  const derived = deriveOutcomeFromDraft(ed);
  const kpResults = ed.kp_results.filter((x) => x.status !== null);

  try {
    const updated = await api(
      `/api/sessions/${state.sessionDetail.session.id}/questions/${ed.sq_id}/evaluate`,
      {
        method: "POST",
        body: JSON.stringify({
          outcome: derived.outcome,
          score: derived.score,
          practical_rating: ed.practical_rating,
          problem_solving_rating: ed.problem_solving_rating,
          depth_rating: ed.depth_rating,
          communication_rating: ed.communication_rating,
          memorization_flag: derived.memo,
          twist_asked: ed.twist_asked,
          twist_passed: ed.twist_passed,
          hints_used: ed.hints_used,
          time_spent_sec: 0,
          notes: ed.notes,
          evidence_quote: document.getElementById("evQuoteBox")?.value?.trim() || ed.evidence_quote || "",
          misconception: document.getElementById("evMisconBox")?.value?.trim() || ed.misconception || "",
          next_validation: document.getElementById("evNextValBox")?.value?.trim() || ed.next_validation || "",
          kp_results: kpResults,
        }),
      }
    );
    state.sessionDetail = updated;

    // If interviewer pre-selected sample questions, step to the next unrated sample question first!
    const nextQueuedIdx = updated.questions.findIndex((x, idx) => idx > state.activeSqIndex && !x.evaluation);
    if (advanceToNext && nextQueuedIdx >= 0) {
      state.activeSqIndex = nextQueuedIdx;
      state.evalDraft = null;
      state.zenDrawer = null;
      paintFocusCockpit();
      broadcastCandidateSync();
      toast(isArUi() ? `تم الحفظ والانتقال للسؤال التالي (Q${nextQueuedIdx + 1})` : `Saved & moved to queued sample Q${nextQueuedIdx + 1}`);
    } else if (advanceToNext && updated.adaptive?.suggestions?.length > 0 && !updated.adaptive.should_close_topic) {
      const nextId = updated.adaptive.suggestions[0].question_id;
      await window.askQuestionById(nextId, "suggested");
      toast(isArUi() ? `تم الحفظ والانتقال إلى ${nextId}` : `Saved & advanced to ${nextId}`);
    } else {
      paintFocusCockpit();
      toast(isArUi() ? "تم حفظ التقييم ✓" : "Evaluation saved ✓");
    }
  } catch (err) {
    toast(err.message);
  }
}

window.setCheatTab = function (tab) {
  syncDraftFromDom();
  state.cheatTab = tab;
  paintFocusCockpit();
};

window.recordHintUsed = function () {
  if (!state.evalDraft) return;
  syncDraftFromDom();
  state.evalDraft.hints_used = (state.evalDraft.hints_used || 0) + 1;
  paintFocusCockpit();
  toast(isArUi() ? `تم تسجيل تلميح (${state.evalDraft.hints_used})` : `Hint logged (Total: ${state.evalDraft.hints_used})`);
};

window.toggleCompactMode = function () {
  state.compactMode = !state.compactMode;
  paintFocusCockpit();
};

window.selectSessionQuestion = function (idx) {
  state.activeSqIndex = idx;
  state.evalDraft = null;
  state.zenDrawer = null;
  paintFocusCockpit();
  broadcastCandidateSync();
};

window.askQuestionById = async function (questionId, origin = "suggested") {
  if (!state.sessionDetail) return;
  try {
    const updated = await api(`/api/sessions/${state.sessionDetail.session.id}/ask`, {
      method: "POST",
      body: JSON.stringify({ question_id: questionId, origin }),
    });
    state.sessionDetail = updated;
    state.activeSqIndex = updated.questions.length - 1;
    state.evalDraft = null;
    state.zenDrawer = null;
    closeModal();
    paintFocusCockpit();
    broadcastCandidateSync();
  } catch (err) {
    toast(err.message);
  }
};

window.switchTopicCursor = async function (topicSlug) {
  if (!state.sessionDetail) return;
  const bank = await api(`/api/questions?topic=${encodeURIComponent(topicSlug)}`);
  const askedIds = new Set(state.sessionDetail.questions.map((q) => q.question_id));
  const topicCursor = state.sessionDetail.topics.find((t) => t.topic_slug === topicSlug);
  const targetLvl = topicCursor ? topicCursor.current_level : 2;
  const nextQ = bank.find((q) => !askedIds.has(q.id) && q.level === targetLvl) || bank.find((q) => !askedIds.has(q.id));
  if (nextQ) {
    await window.askQuestionById(nextQ.id, "manual");
  } else {
    toast(isArUi() ? "تم طرح كل أسئلة هذا الموضوع" : "All questions in this topic were already asked");
  }
};

window.closeCurrentTopic = async function (topicSlug) {
  if (!state.sessionDetail) return;
  const updated = await api(`/api/sessions/${state.sessionDetail.session.id}/topics/${topicSlug}`, {
    method: "PUT",
    body: JSON.stringify({ status: "closed" }),
  });
  state.sessionDetail = updated;
  paintFocusCockpit();
};

window.saveIncidentSteps = async function (sqId, revealedSteps) {
  const notes = [];
  document.querySelectorAll(".incident-step-note").forEach((inp) => {
    notes[Number(inp.getAttribute("data-step-idx"))] = inp.value;
  });
  const updated = await api(`/api/sessions/${state.sessionDetail.session.id}/questions/${sqId}/steps`, {
    method: "PUT",
    body: JSON.stringify({ revealed_steps: revealedSteps, step_notes: notes }),
  });
  state.sessionDetail = updated;
  paintFocusCockpit();
  broadcastCandidateSync();
  toast("Incident clue synced to Candidate Window ✓");
};

/* CRITICAL FIX #1: Open Candidate View in a dedicated separate browser window! */
window.openCandidateSeparateWindow = function () {
  if (!state.sessionDetail) return;
  const sid = state.sessionDetail.session.id;
  const url = `/candidate.html?session=${encodeURIComponent(sid)}&idx=${state.activeSqIndex}&lang=${encodeURIComponent(state.langMode)}`;
  const win = window.open(url, "InterviewIQCandidateWindow", "width=1024,height=740,noopener=no");
  if (!win) {
    toast(isArUi() ? "سمح للمتصفح بالنوافذ المنبثقة أو افتح الرابط في تبويب جديد" : "Pop-up blocked — allow pop-ups to share the separate Candidate Window");
  } else {
    toast(isArUi() ? "تم فتح نافذة المرشح المنفصلة — شارك هذه النافذة فقط" : "Opened isolated Candidate Window — share ONLY that window!");
  }
};

/* ==========================================================================
   4. INTERVIEWS WORKSPACE (Candidates + Click-to-History + Reports + Single Export Menu)
   ========================================================================== */
async function renderInterviewsWorkspace(params = {}) {
  if (params.tab) state.interviewsTab = params.tab;
  if (params.sessionId) {
    state.interviewsTab = "reports";
    state.selectedReportSessionId = params.sessionId;
  }

  const ar = isArUi();
  const box = document.getElementById("viewContainer");
  const [candidates, sessions] = await Promise.all([api("/api/candidates"), api("/api/sessions")]);

  box.innerHTML = `
    <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:12px;margin-bottom:16px;">
      <div class="segmented">
        <button class="seg-btn ${state.interviewsTab === "candidates" ? "active" : ""}" onclick="switchInterviewsTab('candidates')">
          ${ar ? `المرشحون والسجل (${candidates.length})` : `Candidates & History (${candidates.length})`}
        </button>
        <button class="seg-btn ${state.interviewsTab === "reports" ? "active" : ""}" onclick="switchInterviewsTab('reports')">
          ${ar ? `تقارير الأدلة (${sessions.length})` : `Evidence Reports (${sessions.length})`}
        </button>
        <button class="seg-btn ${state.interviewsTab === "panels" ? "active" : ""}" onclick="switchInterviewsTab('panels')">
          👥 ${ar ? "لجان المقابلات (Panels)" : "Panels & Blind Debrief"}
        </button>
        <button class="seg-btn ${state.interviewsTab === "positions" ? "active" : ""}" onclick="switchInterviewsTab('positions')">
          💼 ${ar ? "الوظائف المفتوحة" : "Positions"}
        </button>
        <button class="seg-btn ${state.interviewsTab === "compare" ? "active" : ""}" onclick="switchInterviewsTab('compare')">
          📊 ${ar ? "مقارنة المرشحين" : "Compare"}
        </button>
      </div>
      <div style="display:flex;gap:8px;flex-wrap:wrap;">
        ${can("candidates:write") ? `<button class="btn btn-sm" onclick="openCandidateEditorModal(null)">+ ${ar ? "مرشح جديد" : "Add Candidate"}</button>` : ""}
        ${can("interviews:conduct") ? `<button class="btn btn-sm btn-secondary" onclick="openCreatePanelModal()">👥 ${ar ? "لجنة جديدة" : "New Panel"}</button>` : ""}
        ${can("interviews:conduct") ? `<button class="btn btn-sm btn-primary" onclick="navigate('start')">▶ ${esc(t("btn_new_interview"))}</button>` : `<span class="badge badge-amber">Read-Only View</span>`}
      </div>
    </div>
    <div id="interviewsBody"></div>
  `;

  if (state.interviewsTab === "candidates") {
    await renderCandidatesMasterDetail(candidates, sessions);
  } else if (state.interviewsTab === "panels") {
    await renderPanelsWorkspace();
  } else if (state.interviewsTab === "positions") {
    await renderPositionsWorkspace();
  } else if (state.interviewsTab === "compare") {
    await renderCandidateComparisonWorkspace();
  } else {
    await renderReportDetailPane(sessions, state.selectedReportSessionId);
  }
}

window.switchInterviewsTab = function (tab) {
  state.interviewsTab = tab;
  renderInterviewsWorkspace();
};

async function renderCandidatesMasterDetail(candidates, sessions) {
  const ar = isArUi();
  const wrap = document.getElementById("interviewsBody");
  if (candidates.length === 0) {
    wrap.innerHTML = `<div class="panel"><p style="color:var(--text-secondary)">${ar ? "لا يوجد مرشحون بعد." : "No candidates recorded yet."}</p></div>`;
    return;
  }
  if (!state.selectedCandidateId || !candidates.some((c) => c.id === state.selectedCandidateId)) {
    state.selectedCandidateId = candidates[0].id;
  }

  const leftList = candidates
    .map(
      (c) => `
      <button class="lib-row ${c.id === state.selectedCandidateId ? "selected" : ""}" onclick="selectCandidateInWorkspace('${esc(c.id)}')">
        <div style="display:flex;justify-content:space-between;align-items:center;">
          <strong>${esc(c.display_name)}</strong>
          <span class="badge badge-level">${esc(c.target_role)}</span>
        </div>
        <div style="font-size:12px;color:var(--text-secondary);">
          ${c.session_count} ${ar ? "مقابلة" : "session(s)"} ${c.years_experience ? `· ${c.years_experience}y exp` : ""}
        </div>
      </button>`
    )
    .join("");

  const cand = candidates.find((c) => c.id === state.selectedCandidateId);
  const candHistory = await api(`/api/candidates/${encodeURIComponent(cand.id)}`);
  const candSessions = candHistory.sessions || [];
  const catScores = candHistory.category_scores || [];
  const scoredQuestions = candHistory.scored_questions || [];

  const sessRows = candSessions
    .map(
      (s) => `
      <tr>
        <td><span class="badge badge-level">${esc(s.target_role)}</span></td>
        <td><span class="badge ${s.status === "completed" ? "badge-reviewed" : "badge-draft"}">${esc(s.status)}</span></td>
        <td>👤 ${esc(s.interviewer_name || "Interviewer")}</td>
        <td>${s.evaluated_count} / ${s.asked_count}</td>
        <td>${esc(s.final_recommendation || "—")}</td>
        <td>
          <div style="display:flex;gap:6px;">
            <button class="btn btn-sm btn-primary" onclick="resumeSession('${esc(s.id)}')">${s.status === "active" ? (ar ? "استئناف" : "Resume") : (ar ? "فتح" : "Open")}</button>
            <button class="btn btn-sm btn-ghost" onclick="navigate('interviews', {tab:'reports', sessionId:'${esc(s.id)}'})">${ar ? "التقرير" : "Report"}</button>
          </div>
        </td>
      </tr>`
    )
    .join("");

  const catCardsHtml = catScores
    .map((cs) => {
      const pct = Math.min(100, Math.round((cs.mean_score / 6) * 100));
      return `
        <div class="lang-box" style="padding:11px 14px;">
          <div style="display:flex;justify-content:space-between;align-items:center;gap:6px;">
            <strong style="font-size:13px;">${esc(ar ? cs.topic_name_ar : cs.topic_name_en)}</strong>
            <span class="badge badge-reviewed ltr-num">${Number(cs.mean_score).toFixed(2)} / 6</span>
          </div>
          <div class="meter-track"><div class="meter-fill" style="width:${pct}%"></div></div>
          <div style="font-size:11.5px;color:var(--text-muted);margin-top:5px;">
            ${cs.count} ${ar ? "أسئلة مقيّمة" : "scored Qs"} · ${ar ? "السقف" : "Ceiling"} L${cs.ceiling_level}
          </div>
        </div>`;
    })
    .join("");

  const scoredQRows = scoredQuestions
    .map(
      (sq) => `
      <tr>
        <td><code dir="ltr">${esc(sq.question_id)}</code></td>
        <td><span class="badge badge-topic">${esc(ar ? sq.topic_name_ar : sq.topic_name_en)}</span></td>
        <td><span class="badge badge-level">L${sq.level}</span></td>
        <td>
          ${
            sq.outcome === "NO_ANSWER"
              ? `<span class="badge badge-draft">Skipped</span>`
              : `<strong class="ltr-num">${sq.score} / 6</strong>`
          }
          ${sq.memorization_flag !== "none" ? `<span class="badge badge-low">⚑ ${esc(sq.memorization_flag)}</span>` : ""}
        </td>
        <td style="font-size:12px;">👤 ${esc(sq.interviewer_name)}</td>
        <td style="font-size:12.5px;color:var(--text-secondary);max-width:260px;">${esc(sq.notes || "—")}</td>
      </tr>`
    )
    .join("");

  wrap.innerHTML = `
    <div class="library-split">
      <div class="library-list-pane">${leftList}</div>
      <div class="library-detail-pane">
        <div class="panel-header">
          <div>
            <h2 style="margin:0;">${esc(cand.display_name)}</h2>
            <div style="font-size:12.5px;color:var(--text-secondary);margin-top:3px;">
              Target: <strong>${esc(cand.target_role.toUpperCase())}</strong> ${cand.years_experience ? `· ${cand.years_experience}y exp` : ""} ${cand.reference_code ? `· ${esc(cand.reference_code)}` : ""}
            </div>
            ${cand.notes ? `<div style="font-size:12px;color:var(--text-muted);margin-top:3px;">${esc(cand.notes)}</div>` : ""}
          </div>
          <div style="display:flex;gap:6px;align-items:center;">
            ${can("interviews:conduct") ? `<button class="btn btn-sm btn-secondary" onclick='openResumeJdAiModal(${JSON.stringify({ name: cand.display_name, role: cand.target_role, resume_text: cand.resume_text || "" }).replace(/'/g, "&#39;")})'>🤖 AI Resume vs JD</button>` : ""}
            ${can("candidates:write") ? `<button class="btn btn-sm" onclick='openCandidateEditorModal(${JSON.stringify(cand).replace(/'/g, "&#39;")})'>✎ ${ar ? "تعديل" : "Edit"}</button>` : ""}
            ${(can("interviews:conduct") || can("candidates:delete")) ? `
            <div class="menu-wrap">
              <button class="btn btn-sm" onclick="toggleMenu('candActionMenu', event)">⋯</button>
              <div class="dropdown-panel hidden" id="candActionMenu">
                ${can("interviews:conduct") ? `<button class="dropdown-item" onclick="closeAllMenus(); navigate('start')">▶ ${ar ? "بدء مقابلة جديدة" : "Start New Session"}</button>` : ""}
                ${can("candidates:delete") ? `<div class="dropdown-sep"></div>
                <button class="dropdown-item danger" onclick="closeAllMenus(); confirmDeleteCandidate('${esc(cand.id)}', '${esc(cand.display_name)}')">
                  🗑 ${ar ? "حذف المرشح وجميع بياناته" : "Delete Candidate & All Data"}
                </button>` : ""}
              </div>
            </div>` : ""}
          </div>
        </div>

        <!-- 1. Score Per Category -->
        <h3 style="margin:0 0 10px;font-size:14.5px;">${ar ? "الدرجات حسب التصنيف (Score per Category)" : "Score per Category"}</h3>
        ${
          catScores.length === 0
            ? `<p style="color:var(--text-secondary);font-size:13px;margin-bottom:16px;">${ar ? "لم تُسجّل درجات تصنيفات بعد." : "No scored categories yet."}</p>`
            : `<div class="grid-2" style="margin-bottom:18px;">${catCardsHtml}</div>`
        }

        <!-- 2. Every Question Scored for this Candidate -->
        <h3 style="margin:0 0 10px;font-size:14.5px;">${ar ? `الأسئلة المقيّمة لهذا المرشح (${scoredQuestions.length})` : `Scored Questions for Candidate (${scoredQuestions.length})`}</h3>
        ${
          scoredQuestions.length === 0
            ? `<p style="color:var(--text-secondary);font-size:13px;margin-bottom:18px;">${ar ? "لا توجد أسئلة مقيّمة بعد." : "No scored questions yet."}</p>`
            : `<div class="table-scroll" style="margin-bottom:20px;">
                <table class="data-table">
                  <thead><tr><th>Question</th><th>Category</th><th>Lvl</th><th>Score</th><th>Interviewer</th><th>Notes</th></tr></thead>
                  <tbody>${scoredQRows}</tbody>
                </table>
              </div>`
        }

        <!-- 3. Interview Sessions History -->
        <h3 style="margin:0 0 10px;font-size:14.5px;">${ar ? "سجل الجلسات (استئناف أو عرض التقرير)" : "Interview Sessions History"}</h3>
        ${
          candSessions.length === 0
            ? `<p style="color:var(--text-secondary)">${ar ? "لا توجد جلسات مسجلة بعد." : "No interview sessions recorded yet."}</p>`
            : `<div class="table-scroll">
                <table class="data-table">
                  <thead><tr><th>Role</th><th>Status</th><th>Interviewer</th><th>Scored</th><th>Decision</th><th></th></tr></thead>
                  <tbody>${sessRows}</tbody>
                </table>
              </div>`
        }
      </div>
    </div>
  `;
}

window.openCandidateEditorModal = function (cand) {
  const ar = isArUi();
  const isEdit = Boolean(cand && cand.id);
  openModal(
    isEdit ? (ar ? "تعديل بيانات المرشح" : "Edit Candidate") : (ar ? "إضافة مرشح جديد" : "Add New Candidate"),
    `
    <div class="form-group">
      <label class="form-label">${ar ? "الاسم أو الرمز" : "Candidate Name / Alias"}</label>
      <input class="input" id="ceName" value="${esc(cand?.display_name || "")}" placeholder="e.g. Omar Hassan" />
    </div>
    <div class="grid-2">
      <div class="form-group">
        <label class="form-label">${ar ? "الدور المستهدف" : "Target Role"}</label>
        <select class="select" id="ceRole">
          ${["backend", "senior", "lead", "architect"].map((r) => `<option value="${r}" ${(cand?.target_role || "senior") === r ? "selected" : ""}>${r.toUpperCase()}</option>`).join("")}
        </select>
      </div>
      <div class="form-group">
        <label class="form-label">${ar ? "سنوات الخبرة" : "Years of Experience"}</label>
        <input type="number" min="0" max="40" class="input" id="ceExp" value="${cand?.years_experience ?? ""}" />
      </div>
    </div>
    <div class="form-group">
      <label class="form-label">${ar ? "رمز المرجع (اختياري)" : "Reference Code (Optional)"}</label>
      <input class="input" id="ceRef" value="${esc(cand?.reference_code || "")}" />
    </div>
    <div class="form-group">
      <label class="form-label">${ar ? "المهارات (مفصولة بفاصلة)" : "Skills (Comma-Separated)"}</label>
      <input class="input" id="ceSkills" value="${esc((cand?.skills || []).join(", "))}" placeholder="Java 21, Spring Boot, Kafka, PostgreSQL" />
    </div>
    <div class="form-group">
      <label class="form-label">${ar ? "نص السيرة الذاتية (اختياري — للتحليل مع الوصف الوظيفي)" : "Resume / CV Text (Optional — for AI Resume vs JD Analysis)"}</label>
      <textarea class="textarea" id="ceResume" rows="3" placeholder="Paste candidate resume summary or key experience claims...">${esc(cand?.resume_text || "")}</textarea>
    </div>
    <div class="form-group">
      <label class="form-label">${ar ? "ملاحظات" : "Notes"}</label>
      <textarea class="textarea" id="ceNotes">${esc(cand?.notes || "")}</textarea>
    </div>
    <button class="btn btn-primary" id="ceSaveBtn">${isEdit ? (ar ? "حفظ التعديلات" : "Save Changes") : (ar ? "إضافة المرشح" : "Create Candidate")}</button>
    `
  );
  document.getElementById("ceSaveBtn").addEventListener("click", async () => {
    try {
      const expRaw = document.getElementById("ceExp").value;
      const skillsRaw = document.getElementById("ceSkills")?.value || "";
      const skills = skillsRaw.split(",").map((s) => s.trim()).filter(Boolean);
      const payload = {
        display_name: document.getElementById("ceName").value,
        target_role: document.getElementById("ceRole").value,
        years_experience: expRaw ? Number(expRaw) : null,
        reference_code: document.getElementById("ceRef").value,
        notes: document.getElementById("ceNotes").value,
        resume_text: document.getElementById("ceResume")?.value || "",
        skills,
      };
      if (isEdit) {
        await api(`/api/candidates/${encodeURIComponent(cand.id)}`, { method: "PUT", body: JSON.stringify(payload) });
        toast(ar ? "تم تحديث بيانات المرشح ✓" : "Candidate updated ✓");
      } else {
        const created = await api("/api/candidates", { method: "POST", body: JSON.stringify(payload) });
        state.selectedCandidateId = created.id;
        toast(ar ? "تمت إضافة المرشح ✓" : "Candidate created ✓");
      }
      closeModal();
      renderInterviewsWorkspace({ tab: "candidates" });
    } catch (err) {
      toast(err.message);
    }
  });
};

window.selectCandidateInWorkspace = function (id) {
  state.selectedCandidateId = id;
  renderInterviewsWorkspace();
};

window.confirmDeleteCandidate = function (id, name) {
  const ar = isArUi();
  openModal(
    ar ? "تأكيد حذف بيانات المرشح" : "Confirm Candidate Deletion",
    `
    <p>${ar ? `هل أنت متأكد من حذف <strong>${esc(name)}</strong> وجميع جلساته وتقاريره نهائياً؟` : `Permanently delete <strong>${esc(name)}</strong> and all associated interview sessions and reports?`}</p>
    <div style="display:flex;gap:10px;justify-content:flex-end;margin-top:18px;">
      <button class="btn" onclick="closeModal()">${ar ? "إلغاء" : "Cancel"}</button>
      <button class="btn btn-danger" id="confirmDelCandBtn">${ar ? "نعم، احذف نهائياً" : "Delete Permanently"}</button>
    </div>
    `
  );
  document.getElementById("confirmDelCandBtn").addEventListener("click", async () => {
    await api(`/api/candidates/${encodeURIComponent(id)}`, { method: "DELETE" });
    if (state.activeSessionId && state.sessionDetail?.session?.candidate_id === id) {
      state.activeSessionId = null;
      state.isLiveRunning = false;
      localStorage.removeItem("iq_active_session");
      applyLocaleAndTheme();
    }
    state.selectedCandidateId = null;
    closeModal();
    toast(ar ? "تم حذف بيانات المرشح نهائياً ✓" : "Candidate and all data deleted ✓");
    renderInterviewsWorkspace();
  });
};

async function renderReportDetailPane(sessions, selectedId) {
  const ar = isArUi();
  const wrap = document.getElementById("interviewsBody");
  if (sessions.length === 0) {
    wrap.innerHTML = `<div class="panel"><p style="color:var(--text-secondary)">${ar ? "ابدأ مقابلة أولاً لإنشاء تقرير." : "Start an interview to build an evidence report."}</p></div>`;
    return;
  }

  const targetId = selectedId || state.activeSessionId || sessions[0].id;
  state.selectedReportSessionId = targetId;
  const rep = await api(`/api/sessions/${targetId}/report`);
  const sc = rep.scores;

  const sessionOpts = sessions
    .map(
      (s) =>
        `<option value="${esc(s.id)}" ${s.id === targetId ? "selected" : ""}>
          ${esc(s.candidate_name)} — ${esc(s.target_role.toUpperCase())} (${s.evaluated_count} scored)
        </option>`
    )
    .join("");

  // Empty state instead of empty dashes when 0 answers have been scored!
  if (rep.answers.length === 0) {
    wrap.innerHTML = `
      <div class="panel">
        <div class="panel-header">
          <select class="select" id="repSessionSel" style="width:auto;min-width:280px;">${sessionOpts}</select>
          <button class="btn btn-sm btn-primary" onclick="resumeSession('${esc(targetId)}')">▶ ${ar ? "العودة للمقابلة وتقييم الإجابات" : "Open Cockpit & Score Answers"}</button>
        </div>
        <div style="text-align:center;padding:42px 20px;">
          <h3 style="margin:0 0 8px;">${ar ? "قيّم إجابات المرشح لبناء هذا التقرير" : "Score answers to build this report"}</h3>
          <p style="color:var(--text-secondary);max-width:460px;margin:0 auto 18px;">
            ${ar ? "لم يتم تسجيل أي إجابة مقيّمة في هذه الجلسة بعد. بمجرد تقييم الأسئلة سيظهر تفصيل المستويات والأدلة هنا تلقائياً." : "No scored answers are recorded in this session yet. Score questions in the Focus Cockpit and this evidence report will populate automatically."}
          </p>
          <button class="btn btn-primary" onclick="resumeSession('${esc(targetId)}')">⚡ ${ar ? "فتح مقصورة المقابلة" : "Open Focus Cockpit"}</button>
        </div>
      </div>`;
    document.getElementById("repSessionSel").addEventListener("change", (e) => {
      state.selectedReportSessionId = e.target.value;
      renderInterviewsWorkspace({ tab: "reports", sessionId: e.target.value });
    });
    return;
  }

  const fmt = (v) => (v !== null && v !== undefined ? `<span class="ltr-num">${Number(v).toFixed(2)} / 6.00</span>` : "—");
  const divNotice = ar ? sc.feeling_divergence_notice_ar : sc.feeling_divergence_notice_en;
  const alignNotice = ar ? sc.recommendation_alignment_notice_ar : sc.recommendation_alignment_notice_en;

  const topicRows = sc.topic_summaries
    .filter((tp) => tp.answer_count > 0 || tp.not_demonstrated_count > 0)
    .map((tp) => {
      const pct = tp.mean_score ? Math.min(100, Math.round((tp.mean_score / 6) * 100)) : 0;
      return `
      <tr>
        <td>
          <strong>${esc(ar ? tp.topic_name_ar : tp.topic_name_en)}</strong>
          <div class="meter-track"><div class="meter-fill" style="width:${pct}%"></div></div>
        </td>
        <td>${tp.answer_count}</td>
        <td><strong>${fmt(tp.mean_score)}</strong></td>
        <td><span class="badge badge-level">L${tp.ceiling_level}</span></td>
        <td><span class="badge badge-${esc(tp.confidence)}">${esc(tp.confidence.toUpperCase())}</span></td>
        <td>${esc(ar ? tp.confidence_reason_ar : tp.confidence_reason_en)}</td>
      </tr>`;
    })
    .join("");

  const evidenceList = (items, emptyMsg) =>
    items.length === 0
      ? `<li style="color:var(--text-secondary)">${esc(emptyMsg)}</li>`
      : items
          .map(
            (e) =>
              `<li><code dir="ltr">${esc(e.question_id)}</code> (L${e.level}, ${e.score}/6): ${esc(ar ? e.summary_ar : e.summary_en)} ${e.notes ? `— <em>${esc(e.notes)}</em>` : ""}</li>`
          )
          .join("");

  wrap.innerHTML = `
    <div class="panel">
      <div class="panel-header">
        <select class="select" id="repSessionSel" style="width:auto;min-width:280px;">${sessionOpts}</select>
        <!-- Single clean Export ▾ Menu instead of 6 cluttered buttons! -->
        <div style="display:flex;gap:8px;align-items:center;">
          <button class="btn btn-sm" onclick="resumeSession('${esc(targetId)}')">⚡ ${ar ? "فتح الجلسة" : "Open Cockpit"}</button>
          <div class="menu-wrap">
            <button class="btn btn-sm btn-primary" onclick="toggleMenu('reportExportMenu', event)">
              📤 ${ar ? "تصدير التقرير ▾" : "Export ▾"}
            </button>
            <div class="dropdown-panel hidden" id="reportExportMenu">
              <button class="dropdown-item" onclick="closeAllMenus(); downloadAuthenticatedExport('/api/sessions/${esc(targetId)}/export?format=html&lang=en', 'interview-report-en.html', true)">🖨 Print / PDF (English)</button>
              <button class="dropdown-item" onclick="closeAllMenus(); downloadAuthenticatedExport('/api/sessions/${esc(targetId)}/export?format=html&lang=ar', 'interview-report-ar.html', true)">🖨 طباعة / PDF (عربي)</button>
              <div class="dropdown-sep"></div>
              <button class="dropdown-item" onclick="closeAllMenus(); downloadAuthenticatedExport('/api/sessions/${esc(targetId)}/export?format=md&lang=en', 'interview-report-en.md', false)">⬇ Markdown (.md · EN)</button>
              <button class="dropdown-item" onclick="closeAllMenus(); downloadAuthenticatedExport('/api/sessions/${esc(targetId)}/export?format=md&lang=ar', 'interview-report-ar.md', false)">⬇ Markdown (.md · عربي)</button>
              <button class="dropdown-item" onclick="closeAllMenus(); downloadAuthenticatedExport('/api/sessions/${esc(targetId)}/export?format=json&lang=en', 'interview-report.json', false)">⬇ JSON (.json)</button>
              <button class="dropdown-item" onclick="closeAllMenus(); downloadAuthenticatedExport('/api/sessions/${esc(targetId)}/export?format=csv&lang=en', 'interview-report.csv', false)">⬇ CSV (.csv)</button>
            </div>
          </div>
        </div>
      </div>

      ${divNotice ? `<div class="alert-banner">⚠ ${esc(divNotice)}</div>` : ""}
      ${alignNotice ? `<div class="alert-banner">ℹ ${esc(alignNotice)}</div>` : ""}

      <div class="stats-grid">
        <div class="stat-card">
          <div class="stat-label">${ar ? "المعدل التقني العام" : "Technical Overall"}</div>
          <div class="stat-value">${fmt(sc.technical_overall)}</div>
          <div class="stat-sub">${ar ? "المواضيع التقنية فقط" : "Weighted technical topics"}</div>
        </div>
        <div class="stat-card">
          <div class="stat-label">${ar ? "مجال العمل وتصميم الأنظمة" : "Domain & System Design"}</div>
          <div class="stat-value" style="font-size:19px;">Domain: ${fmt(sc.business_understanding)}<br/>SD: ${fmt(sc.system_design)}</div>
        </div>
        <div class="stat-card">
          <div class="stat-label">${ar ? "التواصل (منفصل)" : "Communication (Isolated)"}</div>
          <div class="stat-value">${fmt(sc.communication_separate)}</div>
          <div class="stat-sub">${ar ? "انطباع المحاور:" : "Feeling:"} <span class="ltr-num">${sc.feeling_score ? sc.feeling_score + " / 10" : "—"}</span></div>
        </div>
      </div>

      <div class="lang-box" style="margin-bottom:18px;">
        <div style="font-size:12.5px;color:var(--text-secondary);margin-bottom:6px;">
          🏢 <strong>${esc(rep.company_name || "Acme Engineering")}</strong> · 👤 ${ar ? "أجرى المقابلة:" : "Conducted by:"} <strong>${esc(rep.interviewer_name || "Interviewer")}</strong>
        </div>
        <div><strong>${ar ? "المستوى المقترح بالأدلة:" : "Evidence-Based Recommended Level:"}</strong> <span class="badge badge-reviewed">${esc(sc.recommended_role_level)}</span> — ${esc(ar ? sc.recommended_role_evidence_ar : sc.recommended_role_evidence_en)}</div>
        <div style="margin-top:6px;"><strong>${ar ? "قرار المحاور:" : "Interviewer Decision:"}</strong> <span class="badge badge-level">${esc(rep.final_recommendation || "Pending")}</span> — ${esc(rep.final_rationale || "—")}</div>
      </div>

      ${(() => {
        const rd = sc.assessment_readiness;
        if (!rd) return "";
        const rdCls = rd.status === "Sufficient Evidence" ? "badge-emerald" : rd.status === "Partially Assessed" ? "badge-amber" : "badge-rose";
        const rdBorder = rd.status === "Sufficient Evidence" ? "var(--emerald)" : rd.status === "Partially Assessed" ? "var(--amber)" : "var(--rose)";
        const covLabel = rd.coverage_pct != null
          ? `${rd.coverage_pct}% (${rd.assessed_competencies_count}/${rd.required_competencies_count}) · ${ar ? "اكتمال الأدلة:" : "Evidence Completeness:"} ${rd.evidence_completeness_pct ?? 0}%`
          : `${ar ? "لا تُحسب نسبة عند عدم كفاية الأدلة" : "Percentage withheld (Insufficient Evidence)"} (${rd.assessed_competencies_count}/${rd.required_competencies_count})`;
        const reasons = (ar ? rd.reasons_ar : rd.reasons_en) || [];
        const gaps = rd.unresolved_critical_gaps || [];
        return `
          <div class="lang-box" style="margin-bottom:18px;border-inline-start:4px solid ${rdBorder};">
            <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;margin-bottom:6px;">
              <div>
                <strong>🛡️ ${ar ? "جاهزية التقييم (كفاية الأدلة)" : "Assessment Readiness (Evidence Sufficiency)"}</strong>
                <span class="badge ${rdCls}" style="margin-inline-start:6px;">${esc(ar ? rd.status_ar : rd.status)}</span>
              </div>
              <span style="font-size:12px;color:var(--text-secondary);">
                ${esc(covLabel)} · ${ar ? "الثقة:" : "Confidence:"} <code>${esc(rd.overall_confidence)}</code>
              </span>
            </div>
            <div style="font-size:11.5px;color:var(--text-muted);margin-bottom:6px;">
              ${ar ? "يقيس هذا المؤشر كفاية الأدلة فقط — وهو منفصل تماماً عن الدرجة التقنية والمستوى المقترح وقرار التوظيف." : "Measures evidence sufficiency only — strictly separate from Technical Score, Recommended Role Level, and Hiring Decision."}
            </div>
            <ul style="margin:4px 0 0 18px;font-size:12.5px;color:var(--text-secondary);">
              ${reasons.map((r) => `<li>${esc(r)}</li>`).join("")}
            </ul>
            ${gaps.length ? `
              <div style="margin-top:8px;font-size:12px;color:var(--rose);">
                <strong>${ar ? "فجوات حرجة غير محسومة:" : "Unresolved Critical Gaps:"}</strong>
                <ul style="margin:4px 0 0 18px;">${gaps.map((g) => `<li>${esc(g)}</li>`).join("")}</ul>
              </div>
            ` : ""}
          </div>
        `;
      })()}

      <h3>${ar ? "المواضيع المقيّمة وسقف المستوى" : "Assessed Topics, Ceilings & Confidence"}</h3>
      <div class="table-scroll" style="margin-bottom:18px;">
        <table class="data-table">
          <thead><tr><th>${ar ? "الموضوع" : "Topic"}</th><th>${ar ? "الأسئلة" : "Answers"}</th><th>${ar ? "المعدل" : "Mean"}</th><th>${ar ? "السقف" : "Ceiling"}</th><th>${ar ? "الثقة" : "Confidence"}</th><th>${ar ? "السبب" : "Reason"}</th></tr></thead>
          <tbody>${topicRows}</tbody>
        </table>
      </div>

      <div class="grid-2">
        <div class="lang-box" style="border-inline-start:3px solid var(--emerald);">
          <strong>✓ ${ar ? "نقاط القوة" : "Strong Areas"}</strong>
          <ul>${evidenceList(sc.strong_areas, ar ? "لا توجد إجابات قوية مسجلة." : "No strong/expert answers yet.")}</ul>
        </div>
        <div class="lang-box" style="border-inline-start:3px solid var(--rose);">
          <strong>⚑ ${ar ? "اشتباه الحفظ وفشل Twist" : "Memorization Alerts & Failed Twists"}</strong>
          <ul>${evidenceList(sc.memorized_suspects, ar ? "لا يوجد اشتباه حفظ." : "None flagged.")}</ul>
        </div>
      </div>

      ${(rep.answers || []).length > 0 ? `
      <div style="margin-top:18px;">
        <h3 style="margin:0 0 10px;font-size:15px;">🔬 ${ar ? "سجل الأدلة التفصيلي لكل كفاءة (Evidence Engine)" : "Structured Candidate Evidence per Competency"} (${rep.answers.length})</h3>
        <div style="display:grid;gap:10px;">
          ${rep.answers
            .map((a) => {
              const badgeCls = a.score >= 5 ? "badge-emerald" : a.score >= 4 ? "badge-accent" : a.score >= 3 ? "badge-amber" : "badge-rose";
              return `
                <div class="lang-box" style="padding:12px 14px;">
                  <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;margin-bottom:6px;">
                    <div>
                      <strong>${esc(a.topic_name_en)}</strong>
                      <code style="font-size:11.5px;margin-inline-start:6px;">${esc(a.question_id)} · L${a.level}</code>
                    </div>
                    <span class="badge ${badgeCls}">${a.score} / 6 · ${esc(a.outcome)}</span>
                  </div>
                  <div style="font-size:12.8px;color:var(--text-secondary);margin-bottom:6px;">${esc(a.question_en)}</div>
                  <ul style="margin:4px 0;padding-inline-start:18px;font-size:12.6px;">
                    ${a.evidence_quote ? `<li><strong>💬 Evidence:</strong> ${esc(a.evidence_quote)}</li>` : ""}
                    ${a.hit_kps && a.hit_kps.length ? `<li style="color:var(--emerald);"><strong>✓ Demonstrated KPs:</strong> ${a.hit_kps.map(esc).join(", ")}</li>` : ""}
                    ${a.missed_kps && a.missed_kps.length ? `<li style="color:var(--amber);"><strong>✗ Missed KPs:</strong> ${a.missed_kps.map(esc).join(", ")}</li>` : ""}
                    ${a.misconception ? `<li style="color:var(--rose);"><strong>⚠ Misconception:</strong> ${esc(a.misconception)}</li>` : ""}
                    ${a.twist_asked ? `<li><strong>⚡ Twist Probe:</strong> ${a.twist_passed === true ? "✓ Passed" : a.twist_passed === false ? "✗ Failed" : "Asked"}</li>` : ""}
                    ${a.next_validation ? `<li style="color:var(--accent);"><strong>→ Next Validation:</strong> ${esc(a.next_validation)}</li>` : ""}
                    ${a.notes ? `<li><strong>📝 Note:</strong> ${esc(a.notes)}</li>` : ""}
                  </ul>
                </div>`;
            })
            .join("")}
        </div>
      </div>` : ""}
    </div>
  `;

  document.getElementById("repSessionSel").addEventListener("change", (e) => {
    state.selectedReportSessionId = e.target.value;
    renderInterviewsWorkspace({ tab: "reports", sessionId: e.target.value });
  });
}

/* ==========================================================================
   5. QUESTION LIBRARY (Master-Detail Split View: List Left, Full Answer & Hints Right)
   ========================================================================== */
async function renderQuestionLibrary(initialFilter = {}) {
  await bootstrapReferenceData();
  const ar = isArUi();
  const box = document.getElementById("viewContainer");

  const topicOpts = state.topics
    .map(
      (tp) =>
        `<option value="${esc(tp.slug)}" ${initialFilter.topic === tp.slug ? "selected" : ""}>
          ${esc(ar ? tp.name_ar : tp.name_en)} (${tp.question_count})
        </option>`
    )
    .join("");

  box.innerHTML = `
    <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:10px;margin-bottom:14px;">
      <div class="filter-bar" style="margin:0;flex:1;">
        <input class="input" id="qbSearch" placeholder="${ar ? "ابحث بالرمز أو نص السؤال..." : "Search ID, concept, keyword..."}" />
        <select class="select" id="qbTopic"><option value="">${ar ? "كل المواضيع" : "All Topics"}</option>${topicOpts}</select>
        <select class="select" id="qbLevel">
          <option value="">${ar ? "كل المستويات" : "All Levels"}</option>
          <option value="1">L1 Basic</option><option value="2">L2 Practical</option><option value="3">L3 Advanced</option><option value="4">L4 Production</option><option value="5">L5 Architect</option>
        </select>
        <select class="select" id="qbStatus">
          <option value="">${ar ? "كل الحالات" : "All States"}</option>
          <option value="draft" ${initialFilter.status === "draft" ? "selected" : ""}>Draft</option>
          <option value="reviewed">Reviewed</option>
          <option value="needs_ver">Needs Verification</option>
        </select>
      </div>

      <div style="display:flex;gap:8px;align-items:center;">
        <button class="btn btn-sm btn-primary" onclick="openQuestionEditorModal(null)">${esc(t("btn_add_question"))}</button>
        <div class="menu-wrap">
          <button class="btn btn-sm" onclick="toggleMenu('libMoreMenu', event)">⋯</button>
          <div class="dropdown-panel hidden" id="libMoreMenu">
            <button class="dropdown-item" onclick="closeAllMenus(); openManageTopicsModal()">📁 ${ar ? "إدارة المواضيع المخصصة" : "Manage Custom Topics"}</button>
            <button class="dropdown-item" onclick="closeAllMenus(); runLiveBankValidation()">✓ ${esc(t("btn_validate"))}</button>
            <div class="dropdown-sep"></div>
            <button class="dropdown-item" onclick="closeAllMenus(); openImportBankModal()">📥 ${esc(t("btn_import"))}</button>
            <button class="dropdown-item" onclick="closeAllMenus(); downloadAuthenticatedExport('/api/questions/export?format=yaml', 'question-bank.yaml', false)">📤 Export YAML</button>
            <button class="dropdown-item" onclick="closeAllMenus(); downloadAuthenticatedExport('/api/questions/export?format=json', 'question-bank.json', false)">📤 Export JSON</button>
            <button class="dropdown-item" onclick="closeAllMenus(); downloadAuthenticatedExport('/api/questions/export?format=csv', 'question-bank.csv', false)">📤 Export CSV</button>
          </div>
        </div>
      </div>
    </div>

    <div id="qbValidationBanner"></div>
    <div class="library-split">
      <div class="library-list-pane" id="libListPane"></div>
      <div class="library-detail-pane" id="libDetailPane"></div>
    </div>
  `;

  let cachedList = [];

  const renderDetail = (q) => {
    const detailEl = document.getElementById("libDetailPane");
    if (!q) {
      detailEl.innerHTML = `<p style="color:var(--text-secondary)">${ar ? "اختر سؤالاً من القائمة لعرض الإجابة الصحيحة والتلميحات." : "Select a question from the list to inspect its answer key, twist, and coaching hints."}</p>`;
      return;
    }
    const kps = (q.knowledge_points || []).map((k) => `<li><code dir="ltr">${esc(k.id)}</code> — ${formatCodeInline(k.text)}</li>`).join("");
    const crit = (q.evaluation_criteria || []).map((c) => `<li>${formatCodeInline(c)}</li>`).join("");
    const strong = (q.strong_indicators || []).map((x) => `<li>${formatCodeInline(x)}</li>`).join("");
    const weak = (q.weak_indicators || []).concat((q.misconceptions || []).map((m) => `Misconception: ${m}`)).map((x) => `<li>${formatCodeInline(x)}</li>`).join("");
    const hints = ((ar ? q.hints?.ar : q.hints?.en) || q.hints?.en || [])
      .map((h, i) => `<div class="hint-row"><div><strong>#${i + 1}:</strong> ${formatCodeInline(h)}</div></div>`)
      .join("");

    const isGlobal = !q.company_id || q.company_id === "global";
    detailEl.innerHTML = `
      <div class="panel-header">
        <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
          <code dir="ltr" style="font-size:14px;font-weight:800;">${esc(q.id)}</code>
          <span class="badge ${isGlobal ? "" : "badge-accent"}">${isGlobal ? "🌐 Global" : "🏢 Company Custom"}</span>
          <span class="badge badge-level">L${q.level}</span>
          <span class="badge badge-topic">${esc(q.topic)} / ${esc(q.subtopic)}</span>
          <span class="badge ${q.status === "reviewed" ? "badge-reviewed" : "badge-draft"}">${esc(q.status)} · v${q.version_num || 1}</span>
        </div>
        <div style="display:flex;gap:6px;flex-wrap:wrap;">
          ${isGlobal
            ? (can("questions:write")
                ? `<button class="btn btn-sm btn-primary" onclick="customizeQuestionCopy('${esc(q.id)}')">📋 ${ar ? "تخصيص نسخة للشركة" : "Customize Copy"}</button>`
                : `<span class="badge">Read-Only</span>`)
            : `${q.status !== "reviewed" && can("questions:write") ? `<button class="btn btn-sm btn-success" onclick="markReviewed('${esc(q.id)}')">✓ ${ar ? "اعتماد كمراجَع" : "Mark Reviewed"}</button>` : ""}
               ${can("questions:write") ? `<button class="btn btn-sm" onclick="openQuestionEditorModal('${esc(q.id)}')">${ar ? "تعديل" : "Edit"}</button>` : ""}
               ${can("questions:delete") ? `<button class="btn btn-sm btn-danger" onclick="retireQuestionById('${esc(q.id)}')">${ar ? "أرشفة" : "Retire"}</button>` : ""}`}
        </div>
      </div>

      <div class="bilingual-grid" style="margin-bottom:14px;">
        <div class="lang-box" lang="en" dir="ltr">
          <span class="lang-tag">English</span>
          <p style="margin:0;font-weight:600;">${formatCodeInline(q.en.question)}</p>
        </div>
        <div class="lang-box" lang="ar" dir="rtl">
          <span class="lang-tag">العربية</span>
          <p style="margin:0;font-weight:600;">${formatCodeInline(q.ar.question)}</p>
        </div>
      </div>

      <div class="answer-key-box">
        <strong style="color:var(--emerald)">✅ ${ar ? "الإجابة الصحيحة المتوقعة وإجابة الـ Twist" : "Expected Correct Answer & Twist Key"}</strong>
        <ul style="margin:6px 0 8px;padding-inline-start:18px;font-size:13.2px;">${kps}</ul>
        ${q.twist_probe?.en ? `<div style="font-size:13px;margin-bottom:6px;"><strong>⚡ Twist:</strong> ${formatCodeInline(ar && q.twist_probe.ar ? q.twist_probe.ar : q.twist_probe.en)}</div>` : ""}
        ${crit ? `<div style="font-size:12.5px;font-weight:700;color:var(--amber);">${ar ? "إجابة الـ Twist ومعيار الاجتياز:" : "Expected Twist Answer & Passing Criteria:"}</div><ul style="margin:4px 0 0;padding-inline-start:18px;font-size:13px;">${crit}</ul>` : ""}
      </div>

      <div class="grid-2" style="margin-bottom:12px;">
        <div class="lang-box" style="border-inline-start:3px solid var(--emerald);">
          <strong style="color:var(--emerald)">✓ ${esc(t("strong_title"))}</strong>
          <ul style="margin:6px 0 0;padding-inline-start:18px;font-size:13px;">${strong}</ul>
        </div>
        <div class="lang-box" style="border-inline-start:3px solid var(--rose);">
          <strong style="color:var(--rose)">⚑ ${esc(t("weak_title"))}</strong>
          <ul style="margin:6px 0 0;padding-inline-start:18px;font-size:13px;">${weak}</ul>
        </div>
      </div>

      <div class="playbook-box">
        <strong style="color:var(--accent)">💡 ${ar ? "تلميحات توجيه المرشح" : "Interviewer Coaching Hints"}</strong>
        ${hints}
      </div>
    `;
  };

  const loadList = async () => {
    const params = new URLSearchParams();
    const s = document.getElementById("qbSearch").value.trim();
    const top = document.getElementById("qbTopic").value;
    const lvl = document.getElementById("qbLevel").value;
    const st = document.getElementById("qbStatus").value;
    if (s) params.set("search", s);
    if (top) params.set("topic", top);
    if (lvl) params.set("level", lvl);
    if (st === "draft" || st === "reviewed") params.set("status", st);
    if (st === "needs_ver") params.set("needs_verification", "true");

    cachedList = await api(`/api/questions?${params.toString()}`);
    if (!state.selectedLibraryId || !cachedList.some((x) => x.id === state.selectedLibraryId)) {
      state.selectedLibraryId = cachedList[0]?.id || null;
    }

    const listEl = document.getElementById("libListPane");
    listEl.innerHTML =
      `<div style="font-size:11.5px;color:var(--text-muted);padding:4px 8px 6px;">${cachedList.length} ${ar ? "سؤال" : "questions"}</div>` +
      cachedList
        .map(
          (q) => `
          <button class="lib-row ${q.id === state.selectedLibraryId ? "selected" : ""}" data-qid="${esc(q.id)}">
            <div style="display:flex;justify-content:space-between;align-items:center;gap:6px;">
              <code dir="ltr" style="font-size:11.5px;">${esc(q.id)}</code>
              <span style="display:flex;gap:4px;">
                <span class="badge badge-level">L${q.level}</span>
                <span class="badge ${q.status === "reviewed" ? "badge-reviewed" : "badge-draft"}">${q.status === "reviewed" ? "✓" : "draft"}</span>
              </span>
            </div>
            <div class="lib-row-title" dir="${ar ? "rtl" : "ltr"}">${esc(ar ? q.ar.question : q.en.question)}</div>
          </button>`
        )
        .join("");

    listEl.querySelectorAll(".lib-row").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.selectedLibraryId = btn.getAttribute("data-qid");
        listEl.querySelectorAll(".lib-row").forEach((b) => b.classList.toggle("selected", b === btn));
        renderDetail(cachedList.find((x) => x.id === state.selectedLibraryId));
      });
    });

    renderDetail(cachedList.find((x) => x.id === state.selectedLibraryId));
  };

  window.reloadQuestionBankTable = loadList;
  ["qbSearch", "qbTopic", "qbLevel", "qbStatus"].forEach((id) =>
    document.getElementById(id).addEventListener("input", loadList)
  );
  loadList();
}

window.markReviewed = async function (id) {
  await api(`/api/questions/${encodeURIComponent(id)}/review`, { method: "POST" });
  toast(`${id} marked as reviewed ✓`);
  if (window.reloadQuestionBankTable) window.reloadQuestionBankTable();
};

window.retireQuestionById = async function (id) {
  await api(`/api/questions/${encodeURIComponent(id)}`, { method: "DELETE" });
  toast(`${id} retired (past interviews preserved)`);
  if (window.reloadQuestionBankTable) window.reloadQuestionBankTable();
};

window.runLiveBankValidation = async function () {
  const rep = await api("/api/questions/validate");
  const el = document.getElementById("qbValidationBanner");
  if (!el) return;
  el.innerHTML = `
    <div class="alert-banner" style="border-inline-start-color:${rep.valid ? "var(--emerald)" : "var(--rose)"}">
      <strong>Validator Result:</strong> ${rep.valid ? "✓ VALID (0 errors)" : `✕ ${rep.errors.length} error(s)`}
      across ${rep.question_count} active questions · ${rep.warnings.length} progression/duplicate warning(s).
    </div>`;
};

window.openManageTopicsModal = async function () {
  await bootstrapReferenceData();
  const ar = isArUi();
  const listHtml = state.topics
    .map(
      (tp) => `
      <div class="kp-row">
        <span><strong>${esc(ar ? tp.name_ar : tp.name_en)}</strong> <code dir="ltr">${esc(tp.slug)}</code></span>
        <span class="badge badge-topic">${tp.question_count} Q</span>
      </div>`
    )
    .join("");
  openModal(
    ar ? "إدارة المواضيع والتصنيفات" : "Topics & Custom Categories",
    `
    <div class="filter-bar">
      <input class="input" id="ntSlug" placeholder="slug (e.g. graphql)" />
      <input class="input" id="ntEn" placeholder="English Name" />
      <input class="input" id="ntAr" dir="rtl" placeholder="الاسم بالعربية" />
      <button class="btn btn-primary" id="ntAddBtn" style="flex:0 0 auto;">+ Add</button>
    </div>
    <div style="max-height:50vh;overflow-y:auto;">${listHtml}</div>
    `
  );
  document.getElementById("ntAddBtn").addEventListener("click", async () => {
    try {
      const res = await api("/api/topics", {
        method: "POST",
        body: JSON.stringify({
          slug: document.getElementById("ntSlug").value,
          name_en: document.getElementById("ntEn").value,
          name_ar: document.getElementById("ntAr").value,
        }),
      });
      await api(`/api/topics/${res.slug}/subtopics`, {
        method: "POST",
        body: JSON.stringify({ slug: "general", name_en: "General", name_ar: "عام" }),
      });
      toast("Custom topic created ✓");
      closeModal();
      renderQuestionLibrary();
    } catch (err) {
      toast(err.message);
    }
  });
};

/* ==========================================================================
   6. SETTINGS SCREEN (Human-Readable Labels, Grouped Cleanly — No Raw Snake_Case!)
   ========================================================================== */
async function renderSettingsScreen() {
  const ar = isArUi();
  const box = document.getElementById("viewContainer");
  const tab = state.settingsTab || "thresholds";

  const tabBar = `
    <div style="display:flex;gap:8px;margin-bottom:18px;border-bottom:1px solid var(--border-subtle);padding-bottom:10px;flex-wrap:wrap;">
      <button class="btn ${tab === "thresholds" ? "btn-primary" : "btn-secondary"}" onclick="switchSettingsTab('thresholds')">⚙ ${ar ? "معايير التقييم" : "Scoring Thresholds"}</button>
      <button class="btn ${tab === "iam" ? "btn-primary" : "btn-secondary"}" onclick="switchSettingsTab('iam')">🔐 ${ar ? "إدارة الهوية والصلاحيات (IAM)" : "IAM · Users, Roles & Audit"}</button>
      <button class="btn ${tab === "ai" ? "btn-primary" : "btn-secondary"}" onclick="switchSettingsTab('ai')">🤖 ${ar ? "مزود الذكاء الاصطناعي (AI)" : "AI Provider (BYOM)"}</button>
    </div>
  `;

  if (tab === "iam") {
    await renderIamConsole(box, tabBar, ar);
    return;
  }
  if (tab === "ai") {
    await renderAiSettingsView(box, tabBar, ar);
    return;
  }

  const data = await api("/api/settings");
  const canEdit = can("settings:manage");
  const groups = [
    { id: "roles", title: ar ? "معايير المستويات الوظيفية المقترحة" : "Recommended Role Level Thresholds" },
    { id: "confidence", title: ar ? "قواعد مستوى الثقة في التقييم" : "Assessment Confidence Rules" },
    { id: "divergence", title: ar ? "تنبيه التباين بين الانطباع والأدلة" : "Interviewer Feeling vs. Evidence Divergence" },
  ];

  const groupHtml = groups
    .map((g) => {
      const fields = Object.entries(data.settings)
        .filter(([k]) => (window.SETTINGS_META[k]?.group || "roles") === g.id)
        .map(([k, v]) => {
          const meta = window.SETTINGS_META[k];
          const label = meta ? (ar ? meta.ar : meta.en) : k.replace(/_/g, " ");
          return `
            <div class="form-group">
              <label class="form-label">${esc(label)}</label>
              <input class="input setting-inp" data-key="${esc(k)}" value="${esc(v)}" ${canEdit ? "" : "disabled"} />
            </div>`;
        })
        .join("");
      return `
        <div class="panel" style="margin-bottom:16px;">
          <h3 style="margin:0 0 12px;font-size:15px;">${esc(g.title)}</h3>
          <div class="grid-2">${fields}</div>
        </div>`;
    })
    .join("");

  const formulas = Object.entries(data.formulas)
    .map(([k, v]) => `<div class="lang-box" style="margin-bottom:10px;"><strong>${esc(k.replace(/_/g, " ").toUpperCase())}</strong><p style="margin:6px 0 0;font-size:13px;">${esc(v)}</p></div>`)
    .join("");

  box.innerHTML = `
    ${tabBar}
    <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:16px;">
      <p style="margin:0;color:var(--text-secondary);font-size:13.5px;">
        ${ar ? "اضبط قواعد التقييم ومستويات الثقة بما يتناسب مع معايير فريقك." : "Tune role thresholds, confidence criteria, and divergence notices to match your hiring bar."}
      </p>
      ${canEdit
        ? `<button class="btn btn-primary" id="saveSettingsBtn">✓ ${ar ? "حفظ الإعدادات" : "Save Settings"}</button>`
        : `<span class="badge badge-amber">Read-Only (${esc(state.user?.role || "")})</span>`}
    </div>

    <div class="cockpit-grid">
      <div>${groupHtml}</div>
      <div class="panel">
        <div class="panel-header">
          <h3 class="panel-title">${ar ? "شفافية المعادلات الحسابية" : "Transparent Scoring Formulas"}</h3>
        </div>
        ${formulas}
      </div>
    </div>
  `;

  document.getElementById("saveSettingsBtn")?.addEventListener("click", async () => {
    const map = {};
    document.querySelectorAll(".setting-inp").forEach((el) => {
      map[el.getAttribute("data-key")] = el.value.trim();
    });
    await api("/api/settings", { method: "PUT", body: JSON.stringify(map) });
    toast(ar ? "تم حفظ الإعدادات ✓" : "Settings saved ✓");
  });
}

window.switchSettingsTab = function (tab) {
  state.settingsTab = tab;
  renderSettingsScreen();
};

async function renderIamConsole(box, tabBar, ar) {
  const rolesData = await api("/api/iam/roles");
  const isAdmin = can("iam:manage");

  let usersHtml = "";
  let auditHtml = "";

  if (isAdmin) {
    const [users, audits] = await Promise.all([api("/api/iam/users"), api("/api/iam/audit")]);

    const userRows = users
      .map((u) => {
        const isSelf = state.user && u.id === state.user.user_id;
        return `
          <tr>
            <td>
              <strong>${esc(u.name)}</strong> ${isSelf ? `<span class="badge badge-accent" style="font-size:10px;">YOU</span>` : ""}
              <div style="font-size:11.5px;color:var(--text-muted);">${esc(u.email || "—")}</div>
            </td>
            <td>
              <select class="select" style="padding:4px 8px;font-size:12px;width:140px;" onchange="updateIamUserRole('${esc(u.id)}', this.value)">
                <option value="admin" ${u.role === "admin" ? "selected" : ""}>Admin</option>
                <option value="interviewer" ${u.role === "interviewer" ? "selected" : ""}>Interviewer</option>
                <option value="viewer" ${u.role === "viewer" ? "selected" : ""}>Viewer</option>
              </select>
            </td>
            <td>
              <span class="badge ${u.is_active ? "badge-emerald" : "badge-rose"}">${u.is_active ? "Active" : "Disabled"}</span>
            </td>
            <td style="font-size:12px;color:var(--text-muted);">${u.last_login_at ? esc(u.last_login_at.slice(0, 16).replace("T", " ")) : "Never"}</td>
            <td>
              <div style="display:flex;gap:6px;flex-wrap:wrap;">
                <button class="btn btn-sm btn-secondary" onclick="toggleIamUserActive('${esc(u.id)}', ${!u.is_active})">${u.is_active ? "Disable" : "Enable"}</button>
                ${(state.user?.allowed_companies || []).length > 1 ? `<button class="btn btn-sm btn-secondary" onclick="openUserCompaniesModal('${esc(u.id)}', '${esc(u.name)}', '${esc(u.role)}')">🏢 Companies</button>` : ""}
                <button class="btn btn-sm btn-ghost" onclick="openResetPasswordModal('${esc(u.id)}', '${esc(u.name)}')">🔑 Reset PW</button>
              </div>
            </td>
          </tr>`;
      })
      .join("");

    usersHtml = `
      <div class="panel" style="margin-bottom:18px;">
        <div class="panel-header" style="display:flex;justify-content:space-between;align-items:center;">
          <div>
            <h3 class="panel-title">👥 ${ar ? "المستخدمون والأدوار" : "Workspace Users & Roles"} (${users.length})</h3>
            <div style="font-size:12px;color:var(--text-muted);">Tenant: <strong>${esc(state.user.company_name)}</strong> · Plan: ${esc(state.user.company_plan.toUpperCase())}</div>
          </div>
          <button class="btn btn-primary btn-sm" onclick="openCreateIamUserModal()">+ ${ar ? "إضافة مستخدم" : "Add User"}</button>
        </div>
        <div style="overflow-x:auto;">
          <table class="data-table">
            <thead>
              <tr><th>User</th><th>Role</th><th>Status</th><th>Last Login</th><th>Actions</th></tr>
            </thead>
            <tbody>${userRows}</tbody>
          </table>
        </div>
      </div>
    `;

    const auditRows = audits
      .slice(0, 25)
      .map(
        (a) => `
        <tr>
          <td style="font-size:11.5px;color:var(--text-muted);white-space:nowrap;">${esc(a.created_at.slice(0, 19).replace("T", " "))}</td>
          <td><strong>${esc(a.actor_name)}</strong> <span class="badge" style="font-size:10px;">${esc(a.actor_role)}</span></td>
          <td><span class="badge badge-accent" style="font-size:10.5px;">${esc(a.action)}</span></td>
          <td style="font-size:12.5px;">${esc(a.details)}</td>
        </tr>`
      )
      .join("");

    auditHtml = `
      <div class="panel">
        <div class="panel-header">
          <h3 class="panel-title">📜 ${ar ? "سجل الأمان والتدقيق" : "Security Audit Log"} (${audits.length})</h3>
        </div>
        <div style="overflow-x:auto;">
          <table class="data-table">
            <thead>
              <tr><th>Time (UTC)</th><th>Actor</th><th>Action</th><th>Details</th></tr>
            </thead>
            <tbody>${auditRows || `<tr><td colspan="4" style="color:var(--text-muted);">No audit events yet.</td></tr>`}</tbody>
          </table>
        </div>
      </div>
    `;
  } else {
    usersHtml = `
      <div class="panel" style="margin-bottom:18px;">
        <h3 class="panel-title">🔐 Your Identity & Permissions</h3>
        <p style="color:var(--text-secondary);font-size:13.5px;margin-top:6px;">
          Signed in as <strong>${esc(state.user.name)}</strong> (${esc(state.user.email)}) in <strong>${esc(state.user.company_name)}</strong> with role <span class="badge badge-emerald">${esc(state.user.role.toUpperCase())}</span>.
          User management & audit logs require the <strong>Admin</strong> role.
        </p>
      </div>
    `;
  }

  const roleCards = (rolesData.roles || [])
    .map(
      (r) => `
      <div class="lang-box" style="margin-bottom:10px;">
        <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:4px;">
          <strong>${esc(r.label)}</strong>
          <span class="badge ${r.role === "admin" ? "badge-accent" : r.role === "interviewer" ? "badge-emerald" : "badge-amber"}">${esc(r.role.toUpperCase())}</span>
        </div>
        <p style="margin:4px 0 8px;font-size:12.5px;color:var(--text-secondary);">${esc(r.description)}</p>
        <div style="display:flex;flex-wrap:wrap;gap:4px;">
          ${r.permissions.map((p) => `<code style="font-size:11px;padding:2px 6px;border-radius:6px;background:var(--bg-surface);border:1px solid var(--border-subtle);">${esc(p)}</code>`).join("")}
        </div>
      </div>`
    )
    .join("");

  box.innerHTML = `
    ${tabBar}
    ${usersHtml}
    <div class="panel" style="margin-bottom:18px;">
      <div class="panel-header">
        <h3 class="panel-title">🛡 ${ar ? "مصفوفة الصلاحيات حسب الدور (RBAC)" : "Role-Based Access Control (RBAC) Matrix"}</h3>
      </div>
      ${roleCards}
    </div>
    ${auditHtml}
  `;
}

window.openCreateIamUserModal = function () {
  openModal(
    "Add Workspace User (IAM)",
    `
    <div class="form-group">
      <label class="form-label">Full Name</label>
      <input class="input" id="iamNewName" placeholder="e.g. Eng. Omar Khaled" />
    </div>
    <div class="form-group">
      <label class="form-label">Work Email</label>
      <input class="input" id="iamNewEmail" type="email" placeholder="omar@acme.dev" />
    </div>
    <div class="grid-2">
      <div class="form-group">
        <label class="form-label">Role</label>
        <select class="select" id="iamNewRole">
          <option value="interviewer">Interviewer</option>
          <option value="viewer">Viewer (Hiring Manager)</option>
          <option value="admin">Company Admin</option>
        </select>
      </div>
      <div class="form-group">
        <label class="form-label">Temporary Password</label>
        <input class="input" id="iamNewPassword" type="password" placeholder="Min 6 chars" />
      </div>
    </div>
    <button class="btn btn-primary" id="iamCreateSubmitBtn">Create User</button>
    `
  );
  document.getElementById("iamCreateSubmitBtn").addEventListener("click", async () => {
    try {
      await api("/api/iam/users", {
        method: "POST",
        body: JSON.stringify({
          name: document.getElementById("iamNewName").value.trim(),
          email: document.getElementById("iamNewEmail").value.trim(),
          role: document.getElementById("iamNewRole").value,
          password: document.getElementById("iamNewPassword").value,
        }),
      });
      closeModal();
      toast("User created ✓");
      renderSettingsScreen();
    } catch (err) {
      toast(err.message);
    }
  });
};

window.updateIamUserRole = async function (userId, role) {
  try {
    await api(`/api/iam/users/${encodeURIComponent(userId)}`, {
      method: "PUT",
      body: JSON.stringify({ role }),
    });
    toast(`Role updated to ${role} ✓`);
    renderSettingsScreen();
  } catch (err) {
    toast(err.message);
    renderSettingsScreen();
  }
};

window.toggleIamUserActive = async function (userId, isActive) {
  try {
    await api(`/api/iam/users/${encodeURIComponent(userId)}`, {
      method: "PUT",
      body: JSON.stringify({ is_active: isActive }),
    });
    toast(isActive ? "User enabled ✓" : "User disabled & sessions revoked ✓");
    renderSettingsScreen();
  } catch (err) {
    toast(err.message);
  }
};

window.openUserCompaniesModal = function (userId, userName, currentRole) {
  const adminCos = (state.user?.allowed_companies || []).filter((c) => c.role === "admin");
  const checks = adminCos
    .map(
      (c) => `
      <label style="display:flex;align-items:center;gap:8px;padding:7px 10px;border:1px solid var(--border-subtle);border-radius:8px;margin-bottom:6px;cursor:pointer;">
        <input type="checkbox" class="uca-cb" value="${esc(c.company_id)}" checked />
        <span><strong>🏢 ${esc(c.company_name)}</strong> <span style="font-size:11px;color:var(--text-muted);">(${esc(c.company_plan)})</span></span>
      </label>`
    )
    .join("");
  openModal(
    `Multi-Company Access · ${userName}`,
    `
    <p style="font-size:12.5px;color:var(--text-secondary);margin-top:0;">Select which company workspaces this user is allowed to access and filter:</p>
    <div style="margin-bottom:12px;">${checks}</div>
    <div class="form-group">
      <label class="form-label">Role in Selected Companies</label>
      <select class="select" id="ucaRoleSel">
        <option value="interviewer" ${currentRole === "interviewer" ? "selected" : ""}>Interviewer</option>
        <option value="viewer" ${currentRole === "viewer" ? "selected" : ""}>Viewer</option>
        <option value="admin" ${currentRole === "admin" ? "selected" : ""}>Admin</option>
      </select>
    </div>
    <button class="btn btn-primary" id="ucaSaveBtn">Save Company Access</button>
    `
  );
  document.getElementById("ucaSaveBtn").addEventListener("click", async () => {
    const ids = Array.from(document.querySelectorAll(".uca-cb:checked")).map((el) => el.value);
    if (!ids.length) {
      toast("Select at least one company");
      return;
    }
    try {
      await api(`/api/iam/users/${encodeURIComponent(userId)}/companies`, {
        method: "PUT",
        body: JSON.stringify({ company_ids: ids, role: document.getElementById("ucaRoleSel").value }),
      });
      closeModal();
      toast(`Updated company access (${ids.length} workspaces) ✓`);
      renderSettingsScreen();
    } catch (err) {
      toast(err.message);
    }
  });
};

window.openResetPasswordModal = function (userId, name) {
  openModal(
    `Reset Password · ${name}`,
    `
    <div class="form-group">
      <label class="form-label">New Password (min 6 chars)</label>
      <input class="input" id="iamResetPwInput" type="password" placeholder="••••••••" />
    </div>
    <button class="btn btn-primary" id="iamResetPwBtn">Update Password</button>
    `
  );
  document.getElementById("iamResetPwBtn").addEventListener("click", async () => {
    try {
      await api(`/api/iam/users/${encodeURIComponent(userId)}`, {
        method: "PUT",
        body: JSON.stringify({ password: document.getElementById("iamResetPwInput").value }),
      });
      closeModal();
      toast("Password updated ✓");
    } catch (err) {
      toast(err.message);
    }
  });
};

/* ==========================================================================
   MODALS (Manual Picker, Ad-Hoc, Business Domain, System Design, Wrap-Up, Editor, Import)
   ========================================================================== */
function openModal(title, html) {
  document.getElementById("modalTitle").textContent = title;
  document.getElementById("modalBody").innerHTML = html;
  document.getElementById("modalBackdrop").classList.remove("hidden");
}

window.closeModal = function () {
  document.getElementById("modalBackdrop").classList.add("hidden");
};
function closeModal() {
  window.closeModal();
}

window.openManualPickerModal = async function () {
  await bootstrapReferenceData();
  const questions = await api("/api/questions");
  const asked = new Set((state.sessionDetail?.questions || []).map((q) => q.question_id));
  const ar = isArUi();
  const topicOpts = state.topics.map((tp) => `<option value="${esc(tp.slug)}">${esc(ar ? tp.name_ar : tp.name_en)}</option>`).join("");

  openModal(
    ar ? "اختيار سؤال يدوي من المكتبة" : "Pick Question From Library",
    `
    <div class="filter-bar">
      <input class="input" id="mpSearch" placeholder="Search ID, topic, keyword..." />
      <select class="select" id="mpTopic"><option value="">All Topics</option>${topicOpts}</select>
      <select class="select" id="mpLevel"><option value="">All Levels</option><option value="1">L1</option><option value="2">L2</option><option value="3">L3</option><option value="4">L4</option><option value="5">L5</option></select>
    </div>
    <div id="mpResults" style="max-height:55vh;overflow-y:auto;"></div>
    `
  );

  const renderList = () => {
    const term = document.getElementById("mpSearch").value.toLowerCase();
    const top = document.getElementById("mpTopic").value;
    const lvl = document.getElementById("mpLevel").value;
    const rows = questions
      .filter((q) => (!top || q.topic === top) && (!lvl || String(q.level) === lvl))
      .filter((q) => !term || `${q.id} ${q.en.question} ${q.ar.question}`.toLowerCase().includes(term))
      .map(
        (q) => `
        <div class="suggestion-card" style="opacity:${asked.has(q.id) ? 0.55 : 1}">
          <div style="display:flex;justify-content:space-between;align-items:center;">
            <div>
              <code dir="ltr">${esc(q.id)}</code> <span class="badge badge-level">L${q.level}</span> <span class="badge badge-topic">${esc(q.topic)}</span>
            </div>
            <button class="btn btn-sm btn-primary" onclick="askQuestionById('${esc(q.id)}','manual')">Ask</button>
          </div>
          <div style="font-size:13px;">${esc(ar ? q.ar.question : q.en.question)}</div>
        </div>`
      )
      .join("");
    document.getElementById("mpResults").innerHTML = rows || "<p>No matching questions.</p>";
  };
  ["mpSearch", "mpTopic", "mpLevel"].forEach((id) => document.getElementById(id).addEventListener("input", renderList));
  renderList();
};

window.openAdhocModal = async function () {
  await bootstrapReferenceData();
  const topicOpts = state.topics
    .map((tp) => `<option value="${esc(tp.slug)}" ${tp.slug === state.sessionDetail?.current_topic_slug ? "selected" : ""}>${esc(tp.name_en)}</option>`)
    .join("");
  openModal(
    isArUi() ? "إضافة سؤال فوري مخصص" : "Ask Ad-Hoc Question",
    `
    <div class="grid-2">
      <div class="form-group"><label class="form-label">Topic</label><select class="select" id="adhocTopic">${topicOpts}</select></div>
      <div class="form-group"><label class="form-label">Level (1–5)</label><input type="number" min="1" max="5" value="3" class="input" id="adhocLevel" /></div>
    </div>
    <div class="form-group"><label class="form-label">Question (English)</label><textarea class="textarea" id="adhocEn"></textarea></div>
    <div class="form-group"><label class="form-label">السؤال (عربي — اختياري)</label><textarea class="textarea" id="adhocAr" dir="rtl"></textarea></div>
    <button class="btn btn-primary" id="adhocSubmitBtn">Log &amp; Ask</button>
    `
  );
  document.getElementById("adhocSubmitBtn").addEventListener("click", async () => {
    try {
      const updated = await api(`/api/sessions/${state.sessionDetail.session.id}/ask`, {
        method: "POST",
        body: JSON.stringify({
          question_id: null,
          origin: "adhoc",
          topic_slug: document.getElementById("adhocTopic").value,
          adhoc_level: Number(document.getElementById("adhocLevel").value || 3),
          adhoc_question_en: document.getElementById("adhocEn").value,
          adhoc_question_ar: document.getElementById("adhocAr").value,
        }),
      });
      state.sessionDetail = updated;
      state.activeSqIndex = updated.questions.length - 1;
      state.evalDraft = null;
      closeModal();
      paintFocusCockpit();
      broadcastCandidateSync();
    } catch (err) {
      toast(err.message);
    }
  });
};

window.openDomainAssessmentModal = async function () {
  await bootstrapReferenceData();
  const sid = state.sessionDetail.session.id;
  const saved = await api(`/api/sessions/${sid}/business`);
  const ar = isArUi();
  const domOpts = state.domains
    .map((d) => `<option value="${esc(d.slug)}" ${(saved.domain_slug || "payments") === d.slug ? "selected" : ""}>${esc(ar ? d.name_ar : d.name_en)}</option>`)
    .join("");

  openModal(
    ar ? "تقييم فهم مجال العمل (6 مراحل + المدفوعات)" : "Business Domain Assessment (6 Stages + Payments)",
    `
    <div class="grid-2">
      <div class="form-group"><label class="form-label">Domain</label><select class="select" id="bizDomainSel">${domOpts}</select></div>
      <div class="form-group"><label class="form-label">Project Name</label><input class="input" id="bizProjectInp" value="${esc(saved.project_name || "Core Wallet Engine")}" /></div>
      <div class="form-group"><label class="form-label">Main Entity</label><input class="input" id="bizEntityInp" value="${esc(saved.main_entity || "Payment Transaction")}" /></div>
      <div class="form-group"><label class="form-label">Candidate's Role</label><input class="input" id="bizRoleInp" value="${esc(saved.candidate_role || "Senior Backend Engineer")}" /></div>
    </div>
    <div id="bizStagesContainer"></div>
    <div class="form-group" style="margin-top:12px;"><label class="form-label">Verification Notes</label><textarea class="textarea" id="bizNotesInp">${esc(saved.notes || "")}</textarea></div>
    <button class="btn btn-primary" id="saveBizBtn">Save Domain Score</button>
    `
  );

  const stageScores = Object.assign({}, saved.stage_scores || {});
  const payScores = Object.assign({}, saved.payment_checks || {});

  const renderStages = () => {
    const slug = document.getElementById("bizDomainSel").value;
    const dom = state.domains.find((x) => x.slug === slug) || state.domains[0];
    const proj = document.getElementById("bizProjectInp").value || "{project}";
    const ent = document.getElementById("bizEntityInp").value || "{main_entity}";
    const interp = (txt) => txt.replace(/\{project\}/g, proj).replace(/\{main_entity\}/g, ent);

    const stagesHtml = dom.stages
      .map((st) => {
        const prompts = (ar ? st.prompts_ar : st.prompts_en).map((p) => `<li>${esc(interp(p))}</li>`).join("");
        const cur = stageScores[st.slug] || "";
        return `
          <div class="lang-box" style="margin-bottom:8px;">
            <div style="display:flex;justify-content:space-between;align-items:center;">
              <strong>${esc(ar ? st.title_ar : st.title_en)}</strong>
              <select class="select biz-stage-sel" data-slug="${esc(st.slug)}" style="width:auto;padding:4px 8px;">
                <option value="">— 1..6 —</option>
                ${[1, 2, 3, 4, 5, 6].map((n) => `<option value="${n}" ${Number(cur) === n ? "selected" : ""}>${esc(window.SCORE_LABELS[uiLang()][n])}</option>`).join("")}
              </select>
            </div>
            <ul style="margin:6px 0 0;padding-inline-start:18px;font-size:13px;">${prompts}</ul>
          </div>`;
      })
      .join("");

    const extHtml =
      dom.extensions?.length
        ? `<h4 style="margin:12px 0 8px;color:var(--amber)">💳 Payments & FinTech Extension</h4>` +
          dom.extensions
            .map((ex) => {
              const cur = payScores[ex.code] || "";
              return `
                <div class="lang-box" style="margin-bottom:8px;border-inline-start:3px solid var(--amber);">
                  <div style="display:flex;justify-content:space-between;align-items:center;">
                    <strong>${esc(ar ? ex.title_ar : ex.title_en)}</strong>
                    <select class="select biz-pay-sel" data-code="${esc(ex.code)}" style="width:auto;padding:4px 8px;">
                      <option value="">— 1..6 —</option>
                      ${[1, 2, 3, 4, 5, 6].map((n) => `<option value="${n}" ${Number(cur) === n ? "selected" : ""}>${esc(window.SCORE_LABELS[uiLang()][n])}</option>`).join("")}
                    </select>
                  </div>
                  <p style="margin:4px 0 0;font-size:13px;">${esc(ar ? ex.probe_ar : ex.probe_en)}</p>
                </div>`;
            })
            .join("")
        : "";

    document.getElementById("bizStagesContainer").innerHTML = stagesHtml + extHtml;
    document.querySelectorAll(".biz-stage-sel").forEach((el) =>
      el.addEventListener("change", () => { if (el.value) stageScores[el.getAttribute("data-slug")] = Number(el.value); })
    );
    document.querySelectorAll(".biz-pay-sel").forEach((el) =>
      el.addEventListener("change", () => { if (el.value) payScores[el.getAttribute("data-code")] = Number(el.value); })
    );
  };
  ["bizDomainSel", "bizProjectInp", "bizEntityInp"].forEach((id) => document.getElementById(id).addEventListener("input", renderStages));
  renderStages();

  document.getElementById("saveBizBtn").addEventListener("click", async () => {
    await api(`/api/sessions/${sid}/business`, {
      method: "PUT",
      body: JSON.stringify({
        domain_slug: document.getElementById("bizDomainSel").value,
        project_name: document.getElementById("bizProjectInp").value,
        main_entity: document.getElementById("bizEntityInp").value,
        candidate_role: document.getElementById("bizRoleInp").value,
        stage_scores: stageScores,
        payment_checks: payScores,
        notes: document.getElementById("bizNotesInp").value,
      }),
    });
    state.sessionDetail = await api(`/api/sessions/${sid}`);
    closeModal();
    paintFocusCockpit();
    toast("Business Domain saved ✓");
  });
};

window.openSysDesignModal = async function () {
  const sid = state.sessionDetail.session.id;
  const saved = await api(`/api/sessions/${sid}/sysdesign`);
  const rScores = saved.rubric_scores || {};
  const lScores = saved.leadership_scores || {};

  const sdCriteria = [
    ["requirements", "1. Requirements & Constraints"],
    ["estimation", "2. Capacity Estimation"],
    ["high_level", "3. High-Level Architecture"],
    ["data_model", "4. Data Model & Consistency"],
    ["scaling", "5. Scaling & Bottlenecks"],
    ["failure_handling", "6. Failure Modes & Idempotency"],
    ["tradeoffs", "7. Trade-Off Reasoning"],
    ["observability", "8. Observability & SLOs"],
    ["security", "9. Security & AuthZ"],
  ];
  const leadCriteria = [
    ["tech_debt", "1. Tech Debt vs Deadlines"],
    ["code_review", "2. Code Review & Mentoring"],
    ["conflict", "3. Resolving Disagreements"],
    ["incident_cmd", "4. Production Incident Triage"],
  ];

  const rows = (items, cls, store) =>
    items
      .map(
        ([k, lbl]) => `
        <div class="kp-row">
          <span>${esc(lbl)}</span>
          <select class="select ${cls}" data-key="${k}" style="width:auto;padding:4px 8px;">
            <option value="">—</option>
            ${[1, 2, 3, 4, 5, 6].map((n) => `<option value="${n}" ${Number(store[k]) === n ? "selected" : ""}>${esc(window.SCORE_LABELS[uiLang()][n])}</option>`).join("")}
          </select>
        </div>`
      )
      .join("");

  openModal(
    "System Design & Leadership Rubric",
    `
    <div class="form-group"><label class="form-label">Scenario Title</label><input class="input" id="sdTitleInp" value="${esc(saved.scenario_title || "Wallet Ledger & Guaranteed Notification Service")}" /></div>
    <div class="grid-2">
      <div class="lang-box"><strong>🏗 System Design (1–6)</strong>${rows(sdCriteria, "sd-rubric-sel", rScores)}</div>
      <div class="lang-box"><strong>🧭 Leadership (1–6)</strong>${rows(leadCriteria, "lead-rubric-sel", lScores)}</div>
    </div>
    <div class="form-group" style="margin-top:12px;"><label class="form-label">Notes</label><textarea class="textarea" id="sdNotesInp">${esc(saved.notes || "")}</textarea></div>
    <button class="btn btn-primary" id="saveSdBtn">Save Scores</button>
    `
  );

  document.getElementById("saveSdBtn").addEventListener("click", async () => {
    const rub = {}, lead = {};
    document.querySelectorAll(".sd-rubric-sel").forEach((el) => { if (el.value) rub[el.getAttribute("data-key")] = Number(el.value); });
    document.querySelectorAll(".lead-rubric-sel").forEach((el) => { if (el.value) lead[el.getAttribute("data-key")] = Number(el.value); });
    await api(`/api/sessions/${sid}/sysdesign`, {
      method: "PUT",
      body: JSON.stringify({
        scenario_title: document.getElementById("sdTitleInp").value,
        rubric_scores: rub,
        leadership_scores: lead,
        notes: document.getElementById("sdNotesInp").value,
      }),
    });
    state.sessionDetail = await api(`/api/sessions/${sid}`);
    closeModal();
    paintFocusCockpit();
    toast("System Design & Leadership saved ✓");
  });
};

window.openWrapupModal = function () {
  const s = state.sessionDetail.session;
  const sc = state.sessionDetail.live_scores;
  const ar = isArUi();
  openModal(
    ar ? "إنهاء المقابلة والقرار النهائي" : "Finish Interview & Record Decision",
    `
    <div class="alert-banner">
      <strong>${ar ? "المستوى المقترح بالأدلة:" : "Evidence-Based Level:"}</strong> ${esc(sc.recommended_role_level)} — ${esc(ar ? sc.recommended_role_evidence_ar : sc.recommended_role_evidence_en)}
    </div>
    <div class="grid-2">
      <div class="form-group">
        <label class="form-label">${ar ? "انطباع المحاور (1–10 · منفصل عن الدرجات)" : "Interviewer Feeling (1–10 · Isolated from math)"}</label>
        <input type="number" min="1" max="10" class="input" id="wrapFeelingInp" value="${s.feeling_score || ""}" placeholder="1–10" />
      </div>
      <div class="form-group">
        <label class="form-label">${ar ? "القرار النهائي" : "Final Decision"}</label>
        <select class="select" id="wrapRecSel">
          <option value="STRONG_HIRE" ${s.final_recommendation === "STRONG_HIRE" ? "selected" : ""}>Strong Hire</option>
          <option value="HIRE" ${s.final_recommendation === "HIRE" || !s.final_recommendation ? "selected" : ""}>Hire</option>
          <option value="MAYBE" ${s.final_recommendation === "MAYBE" ? "selected" : ""}>Maybe / Additional Interview</option>
          <option value="NO_HIRE" ${s.final_recommendation === "NO_HIRE" ? "selected" : ""}>No Hire</option>
        </select>
      </div>
    </div>
    <div class="form-group">
      <label class="form-label">${ar ? "حيثيات القرار (إلزامي)" : "Written Rationale (Required)"}</label>
      <textarea class="textarea" id="wrapRationaleInp" placeholder="${ar ? "اربط قرارك بالأدلة وسقف المستويات..." : "Link your decision to recorded ceilings, twist probes, and evidence..."}">${esc(s.final_rationale || "")}</textarea>
    </div>
    <button class="btn btn-success" id="finalizeInterviewBtn">${ar ? "اعتماد القرار وفتح التقرير" : "Complete & Open Evidence Report"}</button>
    `
  );

  document.getElementById("finalizeInterviewBtn").addEventListener("click", async () => {
    try {
      const feelVal = document.getElementById("wrapFeelingInp").value;
      await api(`/api/sessions/${s.id}/wrapup`, {
        method: "PUT",
        body: JSON.stringify({
          feeling_score: feelVal ? Number(feelVal) : null,
          final_recommendation: document.getElementById("wrapRecSel").value,
          final_rationale: document.getElementById("wrapRationaleInp").value,
          elapsed_sec: state.sessionDetail.session.elapsed_sec,
          status: "completed",
        }),
      });
      state.isLiveRunning = false;
      clearInterval(state.timerHandle);
      applyLocaleAndTheme();
      closeModal();
      navigate("interviews", { tab: "reports", sessionId: s.id });
    } catch (err) {
      toast(err.message);
    }
  });
};

window.openQuestionEditorModal = async function (questionId) {
  await bootstrapReferenceData();
  let q = {
    id: "JAVA-NEW-L2-01", topic: "java-core", subtopic: "concurrency", level: 2, type: "scenario",
    roles: ["backend", "senior", "lead", "architect"], status: "draft", needs_verification: false, ar_needs_review: false, source: "custom",
    en: { question: "", scenario: "" }, ar: { question: "", scenario: "" },
    knowledge_points: [{ id: "kp-mechanism", text: "" }], strong_indicators: [""], weak_indicators: [""],
    misconceptions: [], twist_probe: { en: "", ar: "" }, hints: { en: [""], ar: [""] },
    links: { easier: [], harder: [], followups: [], alternative: [] }, evaluation_criteria: [""],
  };
  if (questionId) q = await api(`/api/questions/${encodeURIComponent(questionId)}`);

  const topicOpts = state.topics.map((tp) => `<option value="${esc(tp.slug)}" ${tp.slug === q.topic ? "selected" : ""}>${esc(tp.slug)}</option>`).join("");
  openModal(
    questionId ? `Edit ${q.id} (Creates New Immutable Version)` : "Author New Bilingual Question",
    `
    <div class="grid-2">
      <div class="form-group"><label class="form-label">Question ID</label><input class="input" id="qeId" value="${esc(q.id)}" ${questionId ? "readonly" : ""} /></div>
      <div class="grid-2">
        <div class="form-group"><label class="form-label">Topic</label><select class="select" id="qeTopic">${topicOpts}</select></div>
        <div class="form-group"><label class="form-label">Subtopic</label><input class="input" id="qeSubtopic" value="${esc(q.subtopic)}" /></div>
      </div>
      <div class="grid-2">
        <div class="form-group"><label class="form-label">Level (1–5)</label><input type="number" min="1" max="5" class="input" id="qeLevel" value="${q.level}" /></div>
        <div class="form-group"><label class="form-label">Type</label><select class="select" id="qeType">${["scenario","troubleshooting","code-reading","trade-off","failure-mode","teach-back","experience","staged-incident"].map(tp => `<option value="${tp}" ${q.type===tp?"selected":""}>${tp}</option>`).join("")}</select></div>
      </div>
      <div class="grid-2">
        <div class="form-group"><label class="form-label">Easier Links</label><input class="input" id="qeEasier" value="${esc((q.links?.easier||[]).join(", "))}" /></div>
        <div class="form-group"><label class="form-label">Harder Links</label><input class="input" id="qeHarder" value="${esc((q.links?.harder||[]).join(", "))}" /></div>
      </div>
    </div>
    <div class="grid-2">
      <div class="lang-box" lang="en" dir="ltr">
        <span class="lang-tag">English</span>
        <div class="form-group"><label class="form-label">Question (EN)</label><textarea class="textarea" id="qeEnQ">${esc(q.en.question)}</textarea></div>
        <div class="form-group"><label class="form-label">Twist Probe (EN)</label><textarea class="textarea" id="qeEnTwist">${esc(q.twist_probe?.en||"")}</textarea></div>
        <div class="form-group"><label class="form-label">Coaching Hints (EN · 1 per line)</label><textarea class="textarea" id="qeHintsEn">${esc((q.hints?.en||[]).join("\n"))}</textarea></div>
      </div>
      <div class="lang-box" lang="ar" dir="rtl">
        <span class="lang-tag">العربية</span>
        <div class="form-group"><label class="form-label">نص السؤال (عربي)</label><textarea class="textarea" id="qeArQ">${esc(q.ar.question)}</textarea></div>
        <div class="form-group"><label class="form-label">سؤال Twist (عربي)</label><textarea class="textarea" id="qeArTwist">${esc(q.twist_probe?.ar||"")}</textarea></div>
        <div class="form-group"><label class="form-label">التلميحات (عربي · سطر لكل تلميح)</label><textarea class="textarea" id="qeHintsAr">${esc((q.hints?.ar||[]).join("\n"))}</textarea></div>
      </div>
    </div>
    <div class="form-group" style="margin-top:10px;"><label class="form-label">Expected Answer Key / Knowledge Points (<code>kp-id: text</code>)</label><textarea class="textarea" id="qeKps">${esc((q.knowledge_points||[]).map(k=>`${k.id}: ${k.text}`).join("\n"))}</textarea></div>
    <div class="form-group"><label class="form-label">Expected Twist Answer &amp; Evaluation Criteria</label><textarea class="textarea" id="qeCriteria">${esc((q.evaluation_criteria||[]).join("\n"))}</textarea></div>
    <div class="grid-2">
      <div class="form-group"><label class="form-label">Strong Indicators</label><textarea class="textarea" id="qeStrong">${esc((q.strong_indicators||[]).join("\n"))}</textarea></div>
      <div class="form-group"><label class="form-label">Red Flags / Weak Indicators</label><textarea class="textarea" id="qeWeak">${esc((q.weak_indicators||[]).join("\n"))}</textarea></div>
    </div>
    <button class="btn btn-primary" id="qeSaveBtn">Validate &amp; Save</button>
    `
  );

  document.getElementById("qeSaveBtn").addEventListener("click", async () => {
    const lines = (id) => document.getElementById(id).value.split("\n").map(s=>s.trim()).filter(Boolean);
    const commas = (id) => document.getElementById(id).value.split(",").map(s=>s.trim()).filter(Boolean);
    const kps = lines("qeKps").map((line, i) => {
      const idx = line.indexOf(":");
      return idx > 0 ? { id: line.slice(0, idx).trim(), text: line.slice(idx + 1).trim() } : { id: `kp-${i+1}`, text: line };
    });
    const payload = Object.assign({}, q, {
      id: document.getElementById("qeId").value.trim(),
      topic: document.getElementById("qeTopic").value,
      subtopic: document.getElementById("qeSubtopic").value.trim(),
      level: Number(document.getElementById("qeLevel").value || 2),
      type: document.getElementById("qeType").value,
      en: { scenario: q.en.scenario || "", question: document.getElementById("qeEnQ").value.trim() },
      ar: { scenario: q.ar.scenario || "", question: document.getElementById("qeArQ").value.trim() },
      twist_probe: { en: document.getElementById("qeEnTwist").value.trim(), ar: document.getElementById("qeArTwist").value.trim() },
      hints: { en: lines("qeHintsEn"), ar: lines("qeHintsAr") },
      knowledge_points: kps,
      evaluation_criteria: lines("qeCriteria"),
      strong_indicators: lines("qeStrong"),
      weak_indicators: lines("qeWeak"),
      links: { easier: commas("qeEasier"), harder: commas("qeHarder"), followups: q.links?.followups || [], alternative: q.links?.alternative || [] },
    });
    try {
      if (questionId) await api(`/api/questions/${encodeURIComponent(questionId)}`, { method: "PUT", body: JSON.stringify(payload) });
      else await api("/api/questions", { method: "POST", body: JSON.stringify(payload) });
      closeModal();
      toast("Question saved ✓");
      if (window.reloadQuestionBankTable) window.reloadQuestionBankTable();
    } catch (err) {
      toast(err.message);
    }
  });
};

window.openImportBankModal = function () {
  openModal(
    "Import Question Bank (YAML / JSON / CSV)",
    `
    <div class="form-group"><label class="form-label">Format</label><select class="select" id="impFmt"><option value="yaml">YAML</option><option value="json">JSON</option><option value="csv">CSV</option></select></div>
    <div class="form-group"><label class="form-label">Content</label><textarea class="textarea" id="impContent" style="min-height:200px;font-family:monospace;"></textarea></div>
    <button class="btn btn-primary" id="impRunBtn">Validate &amp; Import</button>
    `
  );
  document.getElementById("impRunBtn").addEventListener("click", async () => {
    try {
      const res = await api("/api/questions/import", {
        method: "POST",
        body: JSON.stringify({ format: document.getElementById("impFmt").value, content: document.getElementById("impContent").value }),
      });
      closeModal();
      toast(`Imported ${res.imported} question(s) ✓`);
      if (window.reloadQuestionBankTable) window.reloadQuestionBankTable();
    } catch (err) {
      toast(err.message);
    }
  });
};

/* ==========================================================================
   GLOBAL INITIALIZATION & KEYBOARD SHORTCUTS
   ========================================================================== */
document.addEventListener("DOMContentLoaded", async () => {
  applyLocaleAndTheme();

  document.querySelectorAll(".nav-item").forEach((btn) => {
    btn.addEventListener("click", () => navigate(btn.getAttribute("data-view")));
  });

  document.getElementById("mobileMenuBtn").addEventListener("click", () => {
    document.getElementById("sidebar").classList.toggle("open");
  });

  // Single unified language switcher
  document.querySelectorAll("[data-langmode]").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.langMode = btn.getAttribute("data-langmode");
      localStorage.setItem("iq_lang_mode", state.langMode);
      applyLocaleAndTheme();
      navigate(state.currentView);
    });
  });

  document.getElementById("themeToggle").addEventListener("click", () => {
    state.theme = state.theme === "dark" ? "light" : "dark";
    localStorage.setItem("iq_theme", state.theme);
    applyLocaleAndTheme();
  });

  document.getElementById("modalBackdrop").addEventListener("click", (e) => {
    if (e.target.id === "modalBackdrop") closeModal();
  });

  document.addEventListener("click", () => closeAllMenus());

  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      closeModal();
      closeAllMenus();
      return;
    }
    const tag = (e.target && e.target.tagName) || "";
    if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return;
    if (state.currentView === "active" && state.evalDraft) {
      if (/^[1-6]$/.test(e.key)) {
        syncDraftFromDom();
        state.evalDraft.is_skipped = false;
        state.evalDraft.score = Number(e.key);
        paintFocusCockpit();
      } else if (e.key.toLowerCase() === "m") {
        syncDraftFromDom();
        state.evalDraft.is_memorized = !state.evalDraft.is_memorized;
        if (state.evalDraft.is_memorized) {
          state.evalDraft.is_skipped = false;
          if (!state.evalDraft.score) state.evalDraft.score = 2;
        }
        paintFocusCockpit();
      } else if (e.key.toLowerCase() === "s") {
        syncDraftFromDom();
        state.evalDraft.is_skipped = !state.evalDraft.is_skipped;
        if (state.evalDraft.is_skipped) {
          state.evalDraft.is_memorized = false;
          state.evalDraft.score = null;
        }
        paintFocusCockpit();
      } else if (e.key === "Enter" && e.ctrlKey) {
        submitEvaluation(true);
      }
    }
  });

  const signedIn = await restoreAuthSession();
  if (signedIn) {
    await bootstrapReferenceData();
    navigate("dashboard");
  }
});


/* ==========================================================================
   PHASE 1 P0-A: JOB DESCRIPTION -> INTERVIEW BLUEPRINT MODAL & PLAN APPLIER
   ========================================================================== */
window.toggleStructuredEvidenceBox = function () {
  const el = document.getElementById("structuredEvidenceWrap");
  if (el) el.classList.toggle("hidden");
};

window.openJdBlueprintModal = async function () {
  const saved = await api("/api/blueprints").catch(() => []);
  const savedHtml = saved.length
    ? `
      <div style="margin-top:14px;padding-top:12px;border-top:1px dashed var(--border-subtle);">
        <div style="font-size:11.5px;font-weight:800;text-transform:uppercase;color:var(--text-muted);margin-bottom:6px;">Saved Blueprints (${saved.length})</div>
        <div style="display:flex;flex-wrap:wrap;gap:6px;">
          ${saved
            .slice(0, 6)
            .map(
              (bp) =>
                `<button type="button" class="btn btn-sm btn-secondary" onclick='renderBlueprintResult(${JSON.stringify({
                  id: bp.id,
                  title: bp.title,
                  detected_role: bp.target_role,
                  coverage_score_pct: bp.competencies?.length
                    ? Math.round(
                        (bp.competencies.reduce((s, c) => s + (c.coverage_status === "covered" ? 1 : c.coverage_status === "partial" ? 0.5 : 0), 0) /
                          bp.competencies.length) *
                          100
                      )
                    : 0,
                  competencies: bp.competencies,
                  gaps: bp.gaps,
                  suggested_plan: bp.suggested_plan,
                }).replace(/'/g, "&#39;")})'>📄 ${esc(bp.title)} (${esc(bp.target_role)})</button>`
            )
            .join("")}
        </div>
      </div>`
    : "";

  openModal(
    "📄 Job Description → Interview Blueprint",
    `
    <p style="font-size:12.8px;color:var(--text-secondary);margin-top:0;">
      Paste a Job Description or upload a <code>.txt</code> / <code>.md</code> file. InterviewIQ extracts required competencies, maps them to your Question Bank, detects coverage gaps, and builds a ready-to-launch Interview Plan.
    </p>
    <div class="grid-2">
      <div class="form-group">
        <label class="form-label">Blueprint Title</label>
        <input class="input" id="jdTitleInp" placeholder="e.g. Senior Java FinTech Engineer" />
      </div>
      <div class="form-group">
        <label class="form-label">Target Seniority</label>
        <select class="select" id="jdRoleInp">
          <option value="auto">Auto-detect from JD</option>
          <option value="junior">Junior</option>
          <option value="backend">Mid / Backend</option>
          <option value="senior">Senior</option>
          <option value="lead">Tech Lead</option>
          <option value="architect">Architect</option>
        </select>
      </div>
    </div>
    <div class="form-group">
      <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:4px;">
        <label class="form-label" style="margin:0;">Job Description Text</label>
        <label class="btn btn-sm btn-ghost" style="cursor:pointer;font-size:11.5px;padding:2px 8px;">
          📎 Load .txt / .md file
          <input type="file" id="jdFileInp" accept=".txt,.md,.text" style="display:none;" />
        </label>
      </div>
      <textarea class="textarea" id="jdRawText" rows="5" placeholder="Paste JD requirements: Java 21, Spring Boot, PostgreSQL, Kafka, Payments Ledger, Kubernetes, Technical Leadership..."></textarea>
    </div>
    <div style="display:flex;gap:8px;align-items:center;">
      <button class="btn btn-primary" id="analyzeJdBtn">⚡ Analyze JD & Build Blueprint</button>
      <button class="btn btn-sm btn-ghost" type="button" onclick="fillSampleFinTechJd()">Load Sample FinTech JD</button>
    </div>
    <div id="jdBlueprintResult" style="margin-top:16px;"></div>
    ${savedHtml}
    `
  );

  document.getElementById("jdFileInp")?.addEventListener("change", (e) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      document.getElementById("jdRawText").value = String(reader.result || "");
      if (!document.getElementById("jdTitleInp").value) {
        document.getElementById("jdTitleInp").value = file.name.replace(/\.[^.]+$/, "");
      }
    };
    reader.readAsText(file);
  });

  document.getElementById("analyzeJdBtn").addEventListener("click", async () => {
    const raw = document.getElementById("jdRawText").value.trim();
    if (!raw) {
      toast("Paste a Job Description first");
      return;
    }
    try {
      const bp = await api("/api/blueprints/analyze", {
        method: "POST",
        body: JSON.stringify({
          title: document.getElementById("jdTitleInp").value.trim(),
          target_role: document.getElementById("jdRoleInp").value,
          raw_jd_text: raw,
          save: true,
        }),
      });
      renderBlueprintResult(bp);
      toast(`Blueprint generated (${bp.coverage_score_pct}% bank coverage) ✓`);
    } catch (err) {
      toast(err.message);
    }
  });
};

window.fillSampleFinTechJd = function () {
  document.getElementById("jdTitleInp").value = "Senior Java Payments Engineer";
  document.getElementById("jdRawText").value =
    "We are hiring a Senior Java 21 Backend Engineer (6+ years) for our Banking & Payments Ledger team.\n" +
    "Requirements:\n" +
    "- Deep Java Concurrency, JVM tuning, and Spring Boot (@Transactional, Security)\n" +
    "- PostgreSQL isolation levels, Redis caching, and high-throughput SQL\n" +
    "- Event-driven Microservices with Kafka (delivery semantics, Outbox pattern, idempotency)\n" +
    "- Payments domain: double-entry ledger, settlement, reconciliation\n" +
    "- Kubernetes, Docker, and AWS EKS deployment\n" +
    "- Technical Leadership & Production ownership";
};

window.renderBlueprintResult = function (bp) {
  const wrap = document.getElementById("jdBlueprintResult");
  if (!wrap) return;
  window._lastBlueprint = bp;

  const rows = (bp.competencies || [])
    .map((c) => {
      const stCls = c.coverage_status === "covered" ? "badge-emerald" : c.coverage_status === "partial" ? "badge-amber" : "badge-rose";
      const qChips = (c.matched_questions || [])
        .map((q) => `<code style="font-size:11px;margin-inline-end:4px;">${esc(q.id)} (L${q.level})</code>`)
        .join("");
      return `
        <tr>
          <td><strong>${esc(c.requirement)}</strong><div style="font-size:11.5px;color:var(--text-muted);">${esc(c.assessment_focus)}</div></td>
          <td><span class="badge badge-level">L${c.required_level}</span></td>
          <td><span class="badge ${stCls}">${esc(c.coverage_status.toUpperCase())}</span></td>
          <td>${qChips || `<span style="font-size:11.5px;color:var(--rose);">No matching bank questions</span>`}</td>
        </tr>`;
    })
    .join("");

  const gapsHtml = (bp.gaps || []).length
    ? `<div class="alert-box alert-danger" style="margin-bottom:12px;">
        <strong>⚠ Question Bank Coverage Gaps Detected (${bp.gaps.length}):</strong>
        <ul style="margin:6px 0 0;padding-inline-start:18px;font-weight:500;">
          ${bp.gaps.map((g) => `<li>${esc(g)}</li>`).join("")}
        </ul>
      </div>`
    : `<div class="alert-banner" style="margin-bottom:12px;border-color:var(--emerald);">✓ All extracted JD competencies have full coverage in your Question Bank!</div>`;

  const aiModeBanner = bp.ai_powered
    ? `<div class="alert-banner" style="margin-bottom:10px;border-color:var(--accent);">
        🤖 <strong>AI-Powered Interpretation + Deterministic Bank Validation</strong> (${esc(bp.ai_provider || "")} · ${esc(bp.ai_model || "")} · <code>${esc(bp.prompt_version || "jd-blueprint-v2")}</code>)
        ${bp.ai_insights?.key_responsibilities?.length ? `<div style="font-size:12px;margin-top:4px;"><strong>Key Responsibilities:</strong> ${bp.ai_insights.key_responsibilities.map(esc).join(" · ")}</div>` : ""}
        ${bp.ai_insights?.required_competencies?.length ? `<div style="font-size:12px;margin-top:4px;"><strong>Why Included:</strong> ${bp.ai_insights.required_competencies.slice(0, 4).map((x) => `${esc(x.name)} (${esc(x.why_included || "")})`).join(" | ")}</div>` : ""}
      </div>`
    : bp.ai_notice
      ? `<div class="alert-banner" style="margin-bottom:10px;">⚙ ${esc(bp.ai_notice)}</div>`
      : "";

  const planTopicsHtml = (bp.suggested_plan?.topics || [])
    .map(
      (t, i) => `
      <div style="display:flex;align-items:center;gap:8px;padding:4px 0;border-bottom:1px dashed var(--border-subtle);font-size:12.5px;">
        <strong style="min-width:130px;">${esc(t.topic_slug)}</strong>
        <label style="font-size:11px;color:var(--text-muted);">Lvl</label>
        <input type="number" min="1" max="5" class="input bp-ed-lvl" data-idx="${i}" value="${t.start_level || 3}" style="width:58px;padding:3px 6px;font-size:12px;" />
        <label style="font-size:11px;color:var(--text-muted);">Weight</label>
        <input type="number" step="0.2" min="0.2" max="5" class="input bp-ed-wt" data-idx="${i}" value="${t.weight || 1.5}" style="width:68px;padding:3px 6px;font-size:12px;" />
        <span style="font-size:11px;color:var(--text-muted);">Sample: <code>${esc(t.sample_question_id || "Auto")}</code></span>
      </div>`
    )
    .join("");

  wrap.innerHTML = `
    <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;margin-bottom:10px;">
      <div>
        <strong>${esc(bp.title)}</strong>
        <span class="badge badge-accent" style="margin-inline-start:6px;">Role: ${esc((bp.detected_role || "senior").toUpperCase())}</span>
        <span class="badge ${bp.coverage_score_pct >= 75 ? "badge-emerald" : "badge-amber"}" style="margin-inline-start:6px;">Bank Coverage: ${bp.coverage_score_pct}%</span>
      </div>
      <div style="display:flex;gap:6px;">
        ${bp.id ? `<button class="btn btn-secondary btn-sm" onclick="toggleBlueprintEditPanel()">✎ Review & Edit</button>` : ""}
        <button class="btn btn-primary btn-sm" onclick="applyLastBlueprintToInterview()">▶ Apply Blueprint to Interview Plan</button>
      </div>
    </div>
    ${aiModeBanner}
    ${bp.id ? `
    <div id="bpEditPanel" class="hidden" style="margin-bottom:12px;padding:10px 12px;background:var(--bg-elevated);border:1px solid var(--border-strong);border-radius:10px;">
      <div class="grid-2" style="margin-bottom:8px;">
        <div class="form-group" style="margin:0;">
          <label class="form-label">Blueprint Title</label>
          <input class="input" id="bpEditTitle" value="${esc(bp.title)}" style="padding:5px 8px;font-size:12.5px;" />
        </div>
        <div class="form-group" style="margin:0;">
          <label class="form-label">Target Role</label>
          <select class="select" id="bpEditRole" style="padding:5px 8px;font-size:12.5px;">
            ${["junior", "backend", "senior", "lead", "architect"].map((r) => `<option value="${r}" ${(bp.detected_role || "senior") === r ? "selected" : ""}>${r.toUpperCase()}</option>`).join("")}
          </select>
        </div>
      </div>
      <div style="margin-bottom:8px;">${planTopicsHtml}</div>
      <button class="btn btn-primary btn-sm" onclick="saveEditedBlueprint()">✓ Save Reviewed Blueprint</button>
    </div>` : ""}
    ${gapsHtml}
    <div style="overflow-x:auto;max-height:36vh;">
      <table class="data-table">
        <thead><tr><th>JD Requirement & Focus</th><th>Level</th><th>Coverage</th><th>Matched Bank Questions</th></tr></thead>
        <tbody>${rows}</tbody>
      </table>
    </div>
  `;
};

window.applyLastBlueprintToInterview = async function () {
  const bp = window._lastBlueprint;
  if (!bp || !bp.suggested_plan) return;
  closeModal();
  if (state.currentView !== "start") {
    navigate("start");
    await new Promise((r) => setTimeout(r, 350));
  }
  const plan = bp.suggested_plan;
  const planMap = {};
  (plan.topics || []).forEach((t) => {
    planMap[t.topic_slug] = t;
  });

  document.querySelectorAll(".st-topic-chk").forEach((cb) => {
    const slug = cb.getAttribute("data-slug");
    const matched = planMap[slug];
    cb.checked = Boolean(matched);
    if (matched) {
      const lvlEl = document.querySelector(`.st-topic-lvl[data-slug="${slug}"]`);
      const wEl = document.querySelector(`.st-topic-weight[data-slug="${slug}"]`);
      const sampEl = document.querySelector(`.st-topic-sample[data-slug="${slug}"]`);
      if (lvlEl) lvlEl.value = String(matched.start_level || 3);
      if (wEl) wEl.value = String(matched.weight || 1.5);
      if (sampEl && matched.sample_question_id) sampEl.value = matched.sample_question_id;
    }
  });
  const budgetEl = document.getElementById("budgetInput");
  if (budgetEl && plan.time_budget_min) budgetEl.value = String(plan.time_budget_min);
  toast(`Applied Blueprint "${bp.title}" (${(plan.topics || []).length} categories + sample questions) ✓`);
};

/* ==========================================================================
   PHASE 1 P0-D: MULTI-INTERVIEWER PANELS & BLIND HIRING DEBRIEF
   ========================================================================== */
async function renderPanelsWorkspace() {
  const wrap = document.getElementById("interviewsBody");
  const panels = await api("/api/panels");
  if (panels.length === 0) {
    wrap.innerHTML = `
      <div class="panel" style="text-align:center;padding:30px;">
        <h3 style="margin:0 0 8px;">👥 No Interview Panels Yet</h3>
        <p style="color:var(--text-secondary);font-size:13.5px;max-width:520px;margin:0 auto 14px;">
          Create a Multi-Interviewer Panel to assign Java Technical, System Design, Business/FinTech, and Engineering Manager rounds with blind independent scorecards and a structured Hiring Debrief.
        </p>
        ${can("interviews:conduct") ? `<button class="btn btn-primary" onclick="openCreatePanelModal()">+ Create First Interview Panel</button>` : ""}
      </div>`;
    return;
  }

  if (!state.selectedPanelId || !panels.some((p) => p.id === state.selectedPanelId)) {
    state.selectedPanelId = panels[0].id;
  }

  const leftList = panels
    .map(
      (p) => `
      <button class="master-item ${p.id === state.selectedPanelId ? "active" : ""}" onclick="selectPanel('${esc(p.id)}')">
        <div style="display:flex;justify-content:space-between;align-items:center;gap:6px;">
          <strong>${esc(p.candidate_name)}</strong>
          <span class="badge ${p.status === "closed" ? "badge-emerald" : p.status === "debrief" ? "badge-accent" : "badge-amber"}" style="font-size:10px;">${esc(p.status.toUpperCase())}</span>
        </div>
        <div style="font-size:12px;color:var(--text-secondary);margin-top:2px;">${esc(p.title)}</div>
        <div style="font-size:11px;color:var(--text-muted);margin-top:3px;">${p.submitted_count}/${p.panelist_count} scorecards submitted ${p.final_decision ? `· <strong>${esc(p.final_decision)}</strong>` : ""}</div>
      </button>`
    )
    .join("");

  wrap.innerHTML = `
    <div class="master-detail-grid">
      <div class="master-list">${leftList}</div>
      <div class="detail-pane" id="panelDetailPane">Loading panel...</div>
    </div>
  `;

  await renderPanelDetail(state.selectedPanelId);
}

window.selectPanel = function (panelId) {
  state.selectedPanelId = panelId;
  renderPanelsWorkspace();
};

async function renderPanelDetail(panelId) {
  const pane = document.getElementById("panelDetailPane");
  if (!pane) return;
  const data = await api(`/api/panels/${encodeURIComponent(panelId)}`);
  const p = data.panel;
  const assigns = data.assignments || [];
  const myAssign = assigns.find((a) => a.is_mine);

  const blindBanner = data.blind_active
    ? `<div class="alert-banner" style="margin-bottom:14px;">
        🔒 <strong>Blind Evaluation Active:</strong> Peer scores and recommendations are hidden until you submit your own independent scorecard below.
      </div>`
    : "";

  const cardsHtml = assigns
    .map((a) => {
      const badgeCls =
        a.status === "submitted"
          ? a.masked
            ? "badge-amber"
            : "badge-emerald"
          : "";
      return `
        <div class="lang-box" style="margin-bottom:10px;padding:12px 14px;">
          <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;">
            <div>
              <strong>👤 ${esc(a.interviewer_name)}</strong> ${a.is_mine ? `<span class="badge badge-accent" style="font-size:10px;">YOU</span>` : ""}
              <span class="badge" style="font-size:11px;margin-inline-start:6px;">${esc(a.focus_area)}</span>
            </div>
            <span class="badge ${badgeCls}">${a.masked ? "🔒 SUBMITTED (BLIND)" : esc(a.status.toUpperCase())}</span>
          </div>
          ${a.status === "submitted"
            ? a.masked
              ? `<div style="font-size:12.5px;color:var(--text-muted);margin-top:6px;">🔒 ${esc(a.rationale)}</div>`
              : `<div style="margin-top:8px;display:flex;gap:10px;align-items:center;flex-wrap:wrap;">
                  <span class="badge badge-accent">Score: ${Number(a.score_summary || 0).toFixed(2)} / 6</span>
                  <span class="badge badge-emerald">${esc(a.recommendation)}</span>
                  <span style="font-size:11.5px;color:var(--text-muted);">Submitted: ${esc((a.submitted_at || "").slice(0, 16).replace("T", " "))}</span>
                </div>
                <p style="margin:6px 0 0;font-size:13px;color:var(--text-secondary);">${esc(a.rationale)}</p>`
            : `<div style="font-size:12.5px;color:var(--text-muted);margin-top:6px;">Awaiting independent scorecard submission...</div>`}
        </div>`;
    })
    .join("");

  const myFormHtml =
    myAssign && p.status !== "closed" && can("interviews:conduct")
      ? `
      <div class="panel" style="margin-top:14px;background:var(--bg-elevated);">
        <h4 style="margin:0 0 10px;">✍ ${myAssign.status === "submitted" ? "Update Your Independent Scorecard" : "Submit Your Independent Scorecard"} (${esc(myAssign.focus_area)})</h4>
        <div class="grid-2">
          <div class="form-group">
            <label class="form-label">Score Summary (1.0 – 6.0)</label>
            <input class="input" id="panelMyScore" type="number" step="0.1" min="1" max="6" value="${myAssign.score_summary || 4.5}" />
          </div>
          <div class="form-group">
            <label class="form-label">Independent Recommendation</label>
            <select class="select" id="panelMyRec">
              <option value="STRONG_HIRE" ${myAssign.recommendation === "STRONG_HIRE" ? "selected" : ""}>Strong Hire</option>
              <option value="HIRE" ${!myAssign.recommendation || myAssign.recommendation === "HIRE" ? "selected" : ""}>Hire</option>
              <option value="LEAN_HIRE" ${myAssign.recommendation === "LEAN_HIRE" ? "selected" : ""}>Lean Hire</option>
              <option value="NO_HIRE" ${myAssign.recommendation === "NO_HIRE" ? "selected" : ""}>No Hire</option>
            </select>
          </div>
        </div>
        <div class="form-group">
          <label class="form-label">Evidence-Backed Rationale (Required)</label>
          <textarea class="textarea" id="panelMyRationale" rows="3" placeholder="Summarize demonstrated depth, production ownership, and any red flags...">${esc(myAssign.status === "submitted" ? myAssign.rationale : "")}</textarea>
        </div>
        <button class="btn btn-primary btn-sm" onclick="submitMyPanelEval('${esc(p.id)}')">✓ Submit Independent Evaluation</button>
      </div>`
      : "";

  const debriefCloseHtml =
    !data.blind_active && p.status !== "closed" && can("interviews:conduct")
      ? `
      <div class="panel" style="margin-top:14px;border:1px solid var(--accent);">
        <h4 style="margin:0 0 10px;">🏁 Final Hiring Debrief Decision</h4>
        <div class="grid-2">
          <div class="form-group">
            <label class="form-label">Final Panel Decision</label>
            <select class="select" id="panelFinalDec">
              <option value="STRONG_HIRE">Strong Hire</option>
              <option value="HIRE" selected>Hire</option>
              <option value="LEAN_HIRE">Lean Hire</option>
              <option value="NO_HIRE">No Hire</option>
            </select>
          </div>
          <div class="form-group">
            <label class="form-label">Consensus Avg Score</label>
            <input class="input" disabled value="${data.consensus_avg_score !== null && data.consensus_avg_score !== undefined ? `${Number(data.consensus_avg_score).toFixed(2)} / 6.00` : "Pending scores"}" />
          </div>
        </div>
        <div class="form-group">
          <label class="form-label">Debrief Consensus Summary</label>
          <textarea class="textarea" id="panelFinalSummary" rows="2" placeholder="Final synthesis of panel strengths, risks, and leveling recommendation..."></textarea>
        </div>
        <button class="btn btn-primary btn-sm" onclick="closePanelDecision('${esc(p.id)}')">✓ Finalize & Close Panel</button>
      </div>`
      : "";

  const closedBanner =
    p.status === "closed"
      ? `<div class="lang-box" style="margin-top:14px;border-inline-start:4px solid var(--emerald);">
          <strong>🏁 Final Panel Decision: ${esc(p.final_decision)}</strong>
          ${data.consensus_avg_score ? `<span class="badge badge-accent" style="margin-inline-start:8px;">Consensus: ${Number(data.consensus_avg_score).toFixed(2)} / 6</span>` : ""}
          <p style="margin:6px 0 0;font-size:13px;">${esc(p.final_summary)}</p>
        </div>`
      : "";

  pane.innerHTML = `
    <div style="display:flex;justify-content:space-between;align-items:flex-start;gap:10px;margin-bottom:14px;">
      <div>
        <h3 style="margin:0;">${esc(p.title)}</h3>
        <div style="font-size:12.5px;color:var(--text-secondary);margin-top:3px;">
          Candidate: <strong>${esc(p.candidate_name)}</strong> · Role: <strong>${esc(p.target_role.toUpperCase())}</strong>
          ${data.consensus_avg_score && !data.blind_active ? ` · Consensus Avg: <strong>${Number(data.consensus_avg_score).toFixed(2)} / 6</strong>` : ""}
        </div>
      </div>
      <span class="badge ${p.status === "closed" ? "badge-emerald" : p.status === "debrief" ? "badge-accent" : "badge-amber"}">${esc(p.status.toUpperCase())}</span>
    </div>
    ${blindBanner}
    ${cardsHtml}
    ${myFormHtml}
    ${debriefCloseHtml}
    ${closedBanner}
  `;
}

window.submitMyPanelEval = async function (panelId) {
  try {
    await api(`/api/panels/${encodeURIComponent(panelId)}/submit`, {
      method: "POST",
      body: JSON.stringify({
        score_summary: Number(document.getElementById("panelMyScore").value),
        recommendation: document.getElementById("panelMyRec").value,
        rationale: document.getElementById("panelMyRationale").value.trim(),
      }),
    });
    toast("Independent scorecard submitted — peer evaluations unlocked ✓");
    renderPanelsWorkspace();
  } catch (err) {
    toast(err.message);
  }
};

window.closePanelDecision = async function (panelId) {
  try {
    await api(`/api/panels/${encodeURIComponent(panelId)}/close`, {
      method: "POST",
      body: JSON.stringify({
        final_decision: document.getElementById("panelFinalDec").value,
        final_summary: document.getElementById("panelFinalSummary").value.trim(),
      }),
    });
    toast("Hiring Debrief finalized & panel closed ✓");
    renderPanelsWorkspace();
  } catch (err) {
    toast(err.message);
  }
};

window.openCreatePanelModal = async function () {
  const [candidates, interviewers] = await Promise.all([api("/api/candidates"), api("/api/interviewers")]);
  if (!candidates.length) {
    toast("Add a candidate first before creating a panel");
    return;
  }
  const candOpts = candidates
    .map((c) => `<option value="${esc(c.id)}">${esc(c.display_name)} (${esc(c.target_role)})</option>`)
    .join("");
  const ivChecks = interviewers
    .map(
      (iv, idx) => `
      <div style="display:flex;align-items:center;gap:8px;padding:6px 8px;border:1px solid var(--border-subtle);border-radius:8px;margin-bottom:6px;">
        <input type="checkbox" class="pn-iv-cb" value="${esc(iv.id)}" ${idx < 2 ? "checked" : ""} />
        <span style="flex:1;font-size:13px;"><strong>${esc(iv.display_name)}</strong> <span style="font-size:11px;color:var(--text-muted);">(${esc(iv.role)})</span></span>
        <input class="input pn-iv-focus" data-iv="${esc(iv.id)}" style="width:190px;padding:4px 8px;font-size:12px;" value="${idx === 0 ? "Java Core & Concurrency" : idx === 1 ? "System Design & FinTech" : "Leadership & Culture"}" />
      </div>`
    )
    .join("");

  openModal(
    "👥 Create Multi-Interviewer Panel",
    `
    <div class="grid-2">
      <div class="form-group">
        <label class="form-label">Candidate</label>
        <select class="select" id="pnCandSel">${candOpts}</select>
      </div>
      <div class="form-group">
        <label class="form-label">Target Role</label>
        <select class="select" id="pnRoleSel">
          <option value="senior">Senior</option>
          <option value="lead">Tech Lead</option>
          <option value="architect">Architect</option>
          <option value="backend">Backend</option>
        </select>
      </div>
    </div>
    <div class="form-group">
      <label class="form-label">Panel Title</label>
      <input class="input" id="pnTitleInp" value="Senior Java FinTech Hiring Loop" />
    </div>
    <div class="form-group">
      <label class="form-label">Assign Panelists & Competency Focus (Blind until each submits)</label>
      ${ivChecks}
    </div>
    <button class="btn btn-primary" id="pnCreateBtn">Create Interview Panel</button>
    `
  );

  document.getElementById("pnCreateBtn").addEventListener("click", async () => {
    const assignments = [];
    document.querySelectorAll(".pn-iv-cb:checked").forEach((cb) => {
      const ivId = cb.value;
      const focus = document.querySelector(`.pn-iv-focus[data-iv="${ivId}"]`)?.value?.trim() || "Technical Round";
      assignments.push({ interviewer_id: ivId, focus_area: focus, topic_slugs: [] });
    });
    if (!assignments.length) {
      toast("Select at least one panelist");
      return;
    }
    try {
      const created = await api("/api/panels", {
        method: "POST",
        body: JSON.stringify({
          candidate_id: document.getElementById("pnCandSel").value,
          title: document.getElementById("pnTitleInp").value.trim(),
          target_role: document.getElementById("pnRoleSel").value,
          assignments,
        }),
      });
      state.selectedPanelId = created.panel.id;
      state.interviewsTab = "panels";
      closeModal();
      toast("Interview panel created ✓");
      navigate("interviews");
    } catch (err) {
      toast(err.message);
    }
  });
};


/* ==========================================================================
   V6: CONFIGURABLE AI PROVIDER SETTINGS (BYOM), AI COCKPIT ASSIST, POSITIONS & COMPARE
   ========================================================================== */
async function renderAiSettingsView(box, tabBar, ar) {
  const cfg = await api("/api/ai/config");
  const canEdit = can("settings:manage");

  box.innerHTML = `
    ${tabBar}
    <div class="panel" style="max-width:780px;">
      <div class="panel-header" style="display:flex;justify-content:space-between;align-items:center;">
        <div>
          <h3 class="panel-title">🤖 ${ar ? "مزود الذكاء الاصطناعي القابل للتخصيص (BYOM)" : "Configurable AI Provider (Bring Your Own Model)"}</h3>
          <div style="font-size:12.5px;color:var(--text-secondary);margin-top:3px;">
            AI assists with contextual EN/AR follow-up probes, answer drafts, and Resume+JD analysis — always Human-in-the-Loop and strictly isolated from deterministic scores.
          </div>
        </div>
        <span class="badge ${cfg.enabled ? "badge-emerald" : "badge-amber"}">${cfg.enabled ? `ACTIVE · ${esc(cfg.provider.toUpperCase())}` : "DISABLED (OFFLINE)"}</span>
      </div>

      <div class="grid-2" style="margin-top:14px;">
        <div class="form-group">
          <label class="form-label">AI Provider</label>
          <select class="select" id="aiProvSel" ${canEdit ? "" : "disabled"} onchange="applyAiProviderPreset(this.value)">
            <option value="disabled" ${cfg.provider === "disabled" ? "selected" : ""}>Disabled (100% Offline Deterministic)</option>
            <option value="ollama" ${cfg.provider === "ollama" ? "selected" : ""}>Ollama (Local Free LLM · 127.0.0.1:11434)</option>
            <option value="openai" ${cfg.provider === "openai" ? "selected" : ""}>OpenAI-Compatible (OpenAI / Groq / LM Studio / vLLM)</option>
            <option value="gemini" ${cfg.provider === "gemini" ? "selected" : ""}>Google Gemini REST API</option>
          </select>
        </div>
        <div class="form-group">
          <label class="form-label">Model Name</label>
          <input class="input" id="aiModelInp" value="${esc(cfg.model)}" ${canEdit ? "" : "disabled"} placeholder="e.g. llama3.1 / gpt-4o-mini / gemini-2.5-flash" />
        </div>
      </div>

      <div class="grid-2">
        <div class="form-group">
          <label class="form-label">Base URL</label>
          <input class="input" id="aiBaseUrlInp" value="${esc(cfg.base_url)}" ${canEdit ? "" : "disabled"} placeholder="http://127.0.0.1:11434" />
        </div>
        <div class="form-group">
          <label class="form-label">API Key ${cfg.api_key_set ? `(🔐 AES-256-GCM Encrypted: ${esc(cfg.api_key_masked)})` : "(🔐 Stored AES-256-GCM Encrypted · Optional for Ollama)"}</label>
          <input class="input" id="aiApiKeyInp" type="password" ${canEdit ? "" : "disabled"} placeholder="${cfg.api_key_set ? "Leave blank to keep saved key" : "Optional API key..."}" />
        </div>
      </div>

      <div class="grid-2">
        <div class="form-group">
          <label class="form-label">Temperature (0.0 – 1.0)</label>
          <input class="input" id="aiTempInp" type="number" step="0.1" min="0" max="1" value="${cfg.temperature}" ${canEdit ? "" : "disabled"} />
        </div>
        <div class="form-group">
          <label class="form-label">Request Timeout (Seconds)</label>
          <input class="input" id="aiTimeoutInp" type="number" min="5" max="120" value="${cfg.timeout_sec}" ${canEdit ? "" : "disabled"} />
        </div>
      </div>

      ${canEdit
        ? `<div style="display:flex;gap:8px;align-items:center;margin-top:8px;">
            <button class="btn btn-primary" onclick="saveAiProviderSettings()">✓ Save AI Configuration</button>
            <button class="btn btn-secondary" onclick="runAiConnectionTest()">🔌 Test Connection</button>
          </div>`
        : `<span class="badge badge-amber">Read-Only (${esc(state.user?.role || "")})</span>`}
      <div id="aiTestResultBox" style="margin-top:12px;"></div>
    </div>
  `;
}

window.applyAiProviderPreset = function (prov) {
  const urlEl = document.getElementById("aiBaseUrlInp");
  const modEl = document.getElementById("aiModelInp");
  if (!urlEl || !modEl) return;
  if (prov === "ollama") {
    urlEl.value = "http://127.0.0.1:11434";
    modEl.value = "llama3.1";
  } else if (prov === "openai") {
    urlEl.value = "https://api.openai.com/v1";
    modEl.value = "gpt-4o-mini";
  } else if (prov === "gemini") {
    urlEl.value = "https://generativelanguage.googleapis.com";
    modEl.value = "gemini-2.5-flash";
  }
};

window.saveAiProviderSettings = async function () {
  try {
    await api("/api/ai/config", {
      method: "PUT",
      body: JSON.stringify({
        provider: document.getElementById("aiProvSel").value,
        base_url: document.getElementById("aiBaseUrlInp").value.trim(),
        model: document.getElementById("aiModelInp").value.trim(),
        api_key: document.getElementById("aiApiKeyInp").value.trim(),
        temperature: Number(document.getElementById("aiTempInp").value || 0.2),
        timeout_sec: Number(document.getElementById("aiTimeoutInp").value || 25),
      }),
    });
    toast("AI Provider configuration saved ✓");
    renderSettingsScreen();
  } catch (err) {
    toast(err.message);
  }
};

window.runAiConnectionTest = async function () {
  const out = document.getElementById("aiTestResultBox");
  if (out) out.innerHTML = `<div style="font-size:12.5px;color:var(--text-secondary);">Testing AI provider connection...</div>`;
  try {
    const res = await api("/api/ai/test", { method: "POST" });
    if (out) out.innerHTML = `<div class="alert-banner" style="border-color:var(--emerald);">✓ Connected to <strong>${esc(res.provider)}</strong> (${esc(res.model)})</div>`;
  } catch (err) {
    if (out) out.innerHTML = `<div class="alert-box alert-danger">✗ ${esc(err.message)}</div>`;
  }
};

window.openCockpitAiAssistModal = async function () {
  if (!state.sessionDetail) return;
  syncDraftFromDom();
  const curSq = state.sessionDetail.questions[state.activeSqIndex];
  if (!curSq) return;
  const q = curSq.snapshot;
  const cfg = await api("/api/ai/config").catch(() => ({ enabled: false, provider: "disabled" }));

  const disabledNotice = !cfg.enabled
    ? `<div class="alert-box alert-danger" style="margin-bottom:12px;">
        AI Provider is currently <strong>disabled</strong>. InterviewerIQ never fakes AI with hardcoded rules.
        <button class="btn btn-sm btn-secondary" style="margin-inline-start:8px;" onclick="closeModal(); state.settingsTab='ai'; navigate('settings');">Configure Local Ollama / Cloud AI →</button>
      </div>`
    : `<div style="font-size:12px;color:var(--text-muted);margin-bottom:10px;">Provider: <strong>${esc(cfg.provider.toUpperCase())}</strong> (${esc(cfg.model)}) · Human-in-the-Loop (deterministic score unchanged)</div>`;

  openModal(
    "🤖 AI Interviewer Assistant (Human-in-the-Loop)",
    `
    ${disabledNotice}
    <div class="form-group">
      <label class="form-label">Candidate Answer Summary / Notes</label>
      <textarea class="textarea" id="aiCandAnsInp" rows="3" placeholder="Paste or summarize what the candidate said...">${esc(state.evalDraft?.notes || state.evalDraft?.evidence_quote || "")}</textarea>
    </div>
    <div style="display:flex;gap:8px;flex-wrap:wrap;margin-bottom:12px;">
      <button class="btn btn-primary btn-sm" ${cfg.enabled ? "" : "disabled"} onclick="runCockpitAiFollowup()">⚡ Generate Contextual Follow-Up (EN + AR)</button>
      <button class="btn btn-secondary btn-sm" ${cfg.enabled ? "" : "disabled"} onclick="runCockpitAiEvalDraft()">🔬 Draft Multi-Dimensional Evidence Analysis</button>
    </div>
    <div id="aiCockpitOutput"></div>
    `
  );
  window._aiCtxQ = q;
};

window.runCockpitAiFollowup = async function () {
  const out = document.getElementById("aiCockpitOutput");
  const q = window._aiCtxQ;
  if (out) out.innerHTML = `<div style="font-size:13px;color:var(--text-secondary);">Generating targeted follow-up probe...</div>`;
  try {
    const res = await api("/api/ai/followup", {
      method: "POST",
      body: JSON.stringify({
        question_en: q.en?.question || "",
        question_ar: q.ar?.question || "",
        candidate_answer: document.getElementById("aiCandAnsInp").value,
        topic: q.topic || "",
        level: q.level || 3,
      }),
    });
    const r = res.result || {};
    out.innerHTML = `
      <div class="lang-box" style="border-inline-start:3px solid var(--accent);">
        <div style="font-size:11px;font-weight:800;color:var(--accent);margin-bottom:4px;">AI FOLLOW-UP PROBE (${esc(res.provider)} · ${esc(res.model)})</div>
        <p style="margin:4px 0;"><strong>EN:</strong> ${esc(r.followup_en || "")}</p>
        <p dir="rtl" style="margin:4px 0;"><strong>AR:</strong> ${esc(r.followup_ar || "")}</p>
        ${r.memorization_signal ? `<div style="font-size:12px;color:var(--amber);margin-top:6px;">⚑ Memorization Signal: ${esc(r.memorization_signal)}</div>` : ""}
      </div>`;
  } catch (err) {
    out.innerHTML = `<div class="alert-box alert-danger">${esc(err.message)}</div>`;
  }
};

window.runCockpitAiEvalDraft = async function () {
  const out = document.getElementById("aiCockpitOutput");
  const q = window._aiCtxQ;
  if (out) out.innerHTML = `<div style="font-size:13px;color:var(--text-secondary);">Drafting multi-dimensional analysis...</div>`;
  try {
    const res = await api("/api/ai/evaluate-draft", {
      method: "POST",
      body: JSON.stringify({
        question_en: q.en?.question || "",
        expected_answer_en: q.en?.expected_answer || "",
        candidate_answer: document.getElementById("aiCandAnsInp").value,
        knowledge_points: (q.knowledge_points || []).map((k) => k.label_en || k.code),
      }),
    });
    const d = res.draft || {};
    window._lastAiDraft = d;
    out.innerHTML = `
      <div class="lang-box" style="border-inline-start:3px solid var(--emerald);">
        <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:6px;">
          <strong style="font-size:12px;color:var(--emerald);">AI EVALUATION DRAFT (Human Approval Required)</strong>
          <span class="badge badge-accent">Suggested: ${esc(d.suggested_score_1_to_6 || "—")} / 6</span>
        </div>
        <div style="font-size:12.5px;margin-bottom:6px;"><strong>Evidence:</strong> ${esc(d.evidence_summary || "")}</div>
        ${d.misconception ? `<div style="font-size:12.5px;color:var(--rose);margin-bottom:4px;"><strong>⚠ Misconception:</strong> ${esc(d.misconception)}</div>` : ""}
        ${d.next_validation_probe ? `<div style="font-size:12.5px;color:var(--accent);margin-bottom:8px;"><strong>→ Next Probe:</strong> ${esc(d.next_validation_probe)}</div>` : ""}
        <button class="btn btn-sm btn-primary" onclick="applyAiDraftToEvidence()">✓ Copy Draft into Evidence Fields</button>
      </div>`;
  } catch (err) {
    out.innerHTML = `<div class="alert-box alert-danger">${esc(err.message)}</div>`;
  }
};

window.applyAiDraftToEvidence = function () {
  const d = window._lastAiDraft;
  if (!d || !state.evalDraft) return;
  state.evalDraft.evidence_quote = d.evidence_summary || state.evalDraft.evidence_quote;
  state.evalDraft.misconception = d.misconception || state.evalDraft.misconception;
  state.evalDraft.next_validation = d.next_validation_probe || state.evalDraft.next_validation;
  closeModal();
  paintFocusCockpit();
  toast("AI draft copied to Evidence fields (review & set your score) ✓");
};

/* ---------- JOB POSITIONS WORKSPACE ---------- */
async function renderPositionsWorkspace() {
  const wrap = document.getElementById("interviewsBody");
  const positions = await api("/api/positions");

  const rows = positions
    .map(
      (p) => `
      <tr>
        <td><strong>${esc(p.title)}</strong><div style="font-size:11.5px;color:var(--text-muted);">${esc(p.department)}</div></td>
        <td><span class="badge badge-accent">${esc(p.target_role.toUpperCase())}</span></td>
        <td><span class="badge ${p.status === "open" ? "badge-emerald" : "badge-amber"}">${esc(p.status.toUpperCase())}</span></td>
        <td>${p.candidate_count}</td>
        <td>
          <div style="display:flex;gap:6px;">
            ${p.jd_text ? `<button class="btn btn-sm btn-secondary" onclick='openPositionBlueprint(${JSON.stringify(p.title).replace(/'/g, "&#39;")}, ${JSON.stringify(p.jd_text).replace(/'/g, "&#39;")})'>📄 Blueprint</button>` : ""}
            ${can("candidates:delete") ? `<button class="btn btn-sm btn-ghost" onclick="deletePositionById('${esc(p.id)}')">🗑</button>` : ""}
          </div>
        </td>
      </tr>`
    )
    .join("");

  wrap.innerHTML = `
    <div class="panel">
      <div class="panel-header" style="display:flex;justify-content:space-between;align-items:center;">
        <div>
          <h3 class="panel-title">💼 Open Job Positions (${positions.length})</h3>
          <div style="font-size:12px;color:var(--text-muted);">Link Job Descriptions, Interview Blueprints, and candidates per role.</div>
        </div>
        ${can("candidates:write") ? `<button class="btn btn-primary btn-sm" onclick="openCreatePositionModal()">+ New Position</button>` : ""}
      </div>
      <div style="overflow-x:auto;">
        <table class="data-table">
          <thead><tr><th>Position</th><th>Target Level</th><th>Status</th><th>Candidates</th><th>Actions</th></tr></thead>
          <tbody>${rows || `<tr><td colspan="5" style="color:var(--text-muted);">No job positions yet. Create one to link JD Blueprints & candidates.</td></tr>`}</tbody>
        </table>
      </div>
    </div>
  `;
}

window.openCreatePositionModal = function () {
  openModal(
    "💼 Create Job Position",
    `
    <div class="grid-2">
      <div class="form-group">
        <label class="form-label">Position Title</label>
        <input class="input" id="posTitleInp" placeholder="e.g. Senior Java Payments Engineer" />
      </div>
      <div class="form-group">
        <label class="form-label">Department</label>
        <input class="input" id="posDeptInp" value="Core Banking & Payments" />
      </div>
    </div>
    <div class="form-group">
      <label class="form-label">Target Role</label>
      <select class="select" id="posRoleSel">
        <option value="senior">Senior</option>
        <option value="lead">Tech Lead</option>
        <option value="architect">Architect</option>
        <option value="backend">Mid / Backend</option>
        <option value="junior">Junior</option>
      </select>
    </div>
    <div class="form-group">
      <label class="form-label">Job Description (Optional)</label>
      <textarea class="textarea" id="posJdInp" rows="4" placeholder="Paste JD requirements for instant Blueprint generation..."></textarea>
    </div>
    <button class="btn btn-primary" id="posCreateSubmit">Create Position</button>
    `
  );
  document.getElementById("posCreateSubmit").addEventListener("click", async () => {
    try {
      await api("/api/positions", {
        method: "POST",
        body: JSON.stringify({
          title: document.getElementById("posTitleInp").value.trim(),
          department: document.getElementById("posDeptInp").value.trim(),
          target_role: document.getElementById("posRoleSel").value,
          jd_text: document.getElementById("posJdInp").value.trim(),
        }),
      });
      closeModal();
      toast("Position created ✓");
      renderPositionsWorkspace();
    } catch (err) {
      toast(err.message);
    }
  });
};

window.openPositionBlueprint = async function (title, jdText) {
  await openJdBlueprintModal();
  const tEl = document.getElementById("jdTitleInp");
  const jEl = document.getElementById("jdRawText");
  if (tEl) tEl.value = title;
  if (jEl) jEl.value = jdText;
};

window.deletePositionById = async function (id) {
  try {
    await api(`/api/positions/${encodeURIComponent(id)}`, { method: "DELETE" });
    toast("Position deleted ✓");
    renderPositionsWorkspace();
  } catch (err) {
    toast(err.message);
  }
};

/* ---------- SIDE-BY-SIDE CANDIDATE COMPARISON (WP-05 Evidence-Based) ---------- */
window.comparePositionFilter = "all";

async function renderCandidateComparisonWorkspace(positionIdOverride) {
  const wrap = document.getElementById("interviewsBody");
  const ar = isArUi();
  if (positionIdOverride !== undefined) {
    window.comparePositionFilter = positionIdOverride;
  }
  const qParam =
    window.comparePositionFilter && window.comparePositionFilter !== "all"
      ? `?position_id=${encodeURIComponent(window.comparePositionFilter)}`
      : "";
  const data = await api(`/api/candidates/compare${qParam}`);
  const cands = data.candidates || [];
  const topics = data.topics || [];
  const positions = data.positions || [];
  const compat = data.compatibility || { compatible: true, warnings: [] };

  const posOptions = [
    `<option value="all" ${window.comparePositionFilter === "all" ? "selected" : ""}>${ar ? "كل الوظائف (قد تتباين المعايير)" : "All Positions (may span rubrics)"}</option>`,
    ...positions.map(
      (p) =>
        `<option value="${esc(p.id)}" ${window.comparePositionFilter === p.id ? "selected" : ""}>${esc(p.title)} (${esc(p.target_role.toUpperCase())})</option>`
    ),
  ].join("");

  const filterHeader = `
    <div class="panel-header" style="flex-wrap:wrap;gap:10px;">
      <div>
        <h3 class="panel-title">📊 ${ar ? "مقارنة المرشحين بالأدلة" : "Evidence-Based Candidate Comparison"} (${cands.length})</h3>
        <div style="font-size:12px;color:var(--text-muted);margin-top:2px;">
          ${ar ? "مقارنة قائمة على الأدلة والكفاءات — بدون ترتيب برقم واحد مبهم." : "Structured evidence comparison across competencies — no opaque single-score ranking."}
        </div>
      </div>
      <div style="display:flex;align-items:center;gap:8px;">
        <label style="font-size:12px;color:var(--text-secondary);">${ar ? "الوظيفة:" : "Position:"}</label>
        <select class="select" style="min-width:220px;" onchange="renderCandidateComparisonWorkspace(this.value)">
          ${posOptions}
        </select>
      </div>
    </div>
  `;

  if (cands.length === 0) {
    wrap.innerHTML = `<div class="panel">${filterHeader}<p style="color:var(--text-secondary);margin-top:12px;">${ar ? "لا يوجد مرشحون مطابقون للمقارنة." : "No candidates found for this filter."}</p></div>`;
    return;
  }

  const warningBanner =
    !compat.compatible && (compat.warnings || []).length > 0
      ? `<div class="alert-banner" style="margin-bottom:14px;border-inline-start:4px solid var(--amber);">
          <strong>⚠ ${ar ? "تنبيه توافق معايير التقييم (Rubric / Blueprint Compatibility):" : "Rubric & Blueprint Compatibility Warning:"}</strong>
          <ul style="margin:6px 0 0 18px;font-size:12.5px;">
            ${compat.warnings.map((w) => `<li>${esc(w)}</li>`).join("")}
          </ul>
        </div>`
      : `<div style="margin-bottom:12px;font-size:12px;color:var(--emerald);">✓ ${ar ? "جميع المرشحين المقارنين متوافقون في الوظيفة ومعايير التقييم." : "Compared candidates share compatible position, role, and rubric criteria."}</div>`;

  const headCells = cands
    .map(
      (c) => `
      <th>
        <div><strong>${esc(c.display_name)}</strong></div>
        <div style="font-size:11px;font-weight:500;color:var(--text-muted);">${esc(c.target_role.toUpperCase())}${c.position_title ? ` · ${esc(c.position_title)}` : ""}${c.years_experience ? ` · ${c.years_experience}y` : ""}</div>
      </th>`
    )
    .join("");

  const readinessRow = cands
    .map((c) => {
      const rd = c.ai_and_system_guidance?.assessment_readiness;
      if (!rd) return "<td>—</td>";
      const cls = rd.status === "Sufficient Evidence" ? "badge-emerald" : rd.status === "Partially Assessed" ? "badge-amber" : "badge-rose";
      const cov = rd.coverage_pct != null ? `${rd.coverage_pct}%` : ar ? "غير كافية" : "N/A";
      return `<td><span class="badge ${cls}">${esc(ar ? rd.status_ar : rd.status)}</span><div style="font-size:11px;color:var(--text-muted);margin-top:3px;">${ar ? "التغطية:" : "Coverage:"} ${esc(cov)} · ${ar ? "الثقة:" : "Conf:"} <code>${esc(rd.overall_confidence)}</code></div></td>`;
    })
    .join("");

  const sysGuidanceRow = cands
    .map((c) => {
      const g = c.ai_and_system_guidance || {};
      return `<td><span class="badge badge-reviewed">${esc(g.recommended_role_level || "Insufficient Evidence")}</span></td>`;
    })
    .join("");

  const humanDecRow = cands
    .map((c) => {
      const hd = c.human_decisions || {};
      const rec = hd.latest_recommendation || c.latest_recommendation || "PENDING";
      const cls = rec === "HIRE" || rec === "STRONG_HIRE" ? "badge-emerald" : rec === "NO_HIRE" ? "badge-rose" : "badge-amber";
      const notes = (hd.interviewer_notes || []).slice(0, 2);
      return `<td>
        <span class="badge ${cls}">${esc(rec)}</span>
        ${hd.final_rationale ? `<div style="font-size:11.5px;margin-top:4px;color:var(--text-secondary);">${esc(hd.final_rationale)}</div>` : ""}
        ${notes.length ? `<ul style="margin:4px 0 0 14px;font-size:11px;color:var(--text-muted);">${notes.map((n) => `<li>${esc(n)}</li>`).join("")}</ul>` : ""}
      </td>`;
    })
    .join("");

  const strengthsWeakRow = cands
    .map((c) => {
      const ev = c.demonstrated_evidence || {};
      const st = (ev.strong_areas || []).slice(0, 2);
      const wk = (ev.weak_areas || []).slice(0, 2);
      const ms = (ev.missing_competencies || []).slice(0, 3);
      return `<td style="font-size:11.5px;">
        ${st.length ? `<div style="color:var(--emerald);"><strong>✓</strong> ${st.map((x) => esc(x)).join("<br/>")}</div>` : ""}
        ${wk.length ? `<div style="color:var(--rose);margin-top:4px;"><strong>✗</strong> ${wk.map((x) => esc(x)).join("<br/>")}</div>` : ""}
        ${ms.length ? `<div style="color:var(--amber);margin-top:4px;"><strong>○ ${ar ? "غير مقيّم:" : "Missing:"}</strong> ${ms.map((x) => esc(x)).join(", ")}</div>` : ""}
        ${!st.length && !wk.length && !ms.length ? "—" : ""}
      </td>`;
    })
    .join("");

  const resumeRow = cands
    .map((c) => {
      const rc = c.resume_claims || {};
      const sk = (rc.skills || []).slice(0, 6);
      return `<td style="font-size:11.5px;color:var(--text-muted);">
        ${sk.length ? sk.map((s) => `<span class="badge badge-draft" style="margin:2px;">${esc(s)}</span>`).join("") : ar ? "لا مهارات مسجلة" : "No skills listed"}
      </td>`;
    })
    .join("");

  const topicRows = topics
    .map(
      (tp) => `
      <tr>
        <td><strong>${esc(tp.name)}</strong></td>
        ${cands
          .map((c) => {
            const m = c.categories && c.categories[tp.slug];
            return `<td>${
              m
                ? `<strong>${Number(m.mean).toFixed(2)} / 6</strong> <span style="font-size:11px;color:var(--text-muted);">(${m.count}${m.ceiling_level ? ` · L${m.ceiling_level}` : ""} · ${esc(m.confidence || "low")})</span>`
                : `<span style="color:var(--text-muted);font-size:11.5px;">${ar ? "غير مقيّم" : "Not assessed"}</span>`
            }</td>`;
          })
          .join("")}
      </tr>`
    )
    .join("");

  wrap.innerHTML = `
    <div class="panel">
      ${filterHeader}
      ${warningBanner}
      <div style="overflow-x:auto;">
        <table class="data-table">
          <thead><tr><th>${ar ? "الكفاءة / بُعد التقييم" : "Competency / Evaluation Dimension"}</th>${headCells}</tr></thead>
          <tbody>
            <tr><td><strong>🛡️ ${ar ? "جاهزية التقييم وكفاية الأدلة" : "Assessment Readiness & Confidence"}</strong></td>${readinessRow}</tr>
            <tr><td><strong>👤 ${ar ? "القرار البشري وملاحظات المحاور" : "Human Decision & Evaluation Notes"}</strong></td>${humanDecRow}</tr>
            <tr><td><strong>🔬 ${ar ? "نقاط القوة والضعف والكفاءات المفقودة" : "Demonstrated Strengths, Weaknesses & Missing"}</strong></td>${strengthsWeakRow}</tr>
            ${topicRows}
            <tr><td><strong>🤖 ${ar ? "التوجيه الآلي للمستوى (منفصل عن القرار)" : "System Role Guidance (Separate from Decision)"}</strong></td>${sysGuidanceRow}</tr>
            <tr><td><strong>📄 ${ar ? "ادعاءات السيرة الذاتية (غير مثبتة)" : "Resume Claims (Unverified Self-Report)"}</strong></td>${resumeRow}</tr>
          </tbody>
        </table>
      </div>
    </div>
  `;
}


/* ==========================================================================
   P1: SAFE CLIENT-SIDE CODE REVIEW & DEBUGGING WORKSPACE + SPEECH DICTATION
   (Zero untrusted server-side execution — syntax highlighting, diff, evidence capture)
   ========================================================================== */
const CODE_REVIEW_CHALLENGES = [
  {
    id: "spring-tx-self-call",
    title: "Spring @Transactional Self-Invocation Bypass (Java)",
    lang: "java",
    buggy: `@Service
public class PaymentService {
    private final LedgerRepo ledgerRepo;

    public void processBatch(List<Transfer> batch) {
        for (Transfer t : batch) {
            applyTransfer(t); // BUG: self-invocation bypasses Spring AOP proxy!
        }
    }

    @Transactional(propagation = Propagation.REQUIRES_NEW)
    public void applyTransfer(Transfer t) {
        ledgerRepo.debit(t.fromAccount(), t.amount());
        ledgerRepo.credit(t.toAccount(), t.amount());
    }
}`,
    reference:
      "Spring AOP creates a proxy around PaymentService. Calling this.applyTransfer(t) inside processBatch() bypasses the proxy so @Transactional(REQUIRES_NEW) is silently ignored. Fix: extract applyTransfer() into a separate @Service bean (e.g. TransferExecutor) or inject TransactionTemplate.",
  },
  {
    id: "sql-double-spend",
    title: "Double-Spend Race Condition under READ COMMITTED (SQL)",
    lang: "sql",
    buggy: `-- Two concurrent withdrawal requests for account_id = 42 (balance = 100)
BEGIN;
SELECT balance FROM wallet WHERE account_id = 42;
-- Application checks: if (balance >= 80) -> proceeds!
UPDATE wallet SET balance = balance - 80 WHERE account_id = 42;
COMMIT;`,
    reference:
      "Under READ COMMITTED, both transactions read balance = 100 concurrently and both deduct 80, resulting in -60 (lost update / double-spend). Fix: use atomic conditional update (UPDATE wallet SET balance = balance - 80 WHERE account_id = 42 AND balance >= 80 RETURNING balance) OR SELECT ... FOR UPDATE row lock OR optimistic @Version with retry.",
  },
  {
    id: "kafka-dual-write",
    title: "Kafka Dual-Write Partial Failure (Java / Microservices)",
    lang: "java",
    buggy: `@Transactional
public Order placeOrder(OrderRequest req) {
    Order saved = orderRepo.save(Order.from(req));
    // BUG: DB commits but Kafka publish may fail (or vice versa)
    kafkaTemplate.send("orders.created", saved.getId(), saved);
    return saved;
}`,
    reference:
      "Database commit and Kafka publish are two separate distributed resources (dual-write problem). If Kafka is unreachable or the pod crashes after DB commit, downstream services miss the event permanently. Fix: Transactional Outbox Pattern (write event to outbox table in the SAME DB transaction + CDC/Debezium or polling relay + idempotent consumer).",
  },
  {
    id: "cf-commonpool",
    title: "CompletableFuture CommonPool Starvation (Java Concurrency)",
    lang: "java",
    buggy: `public List<Quote> fetchQuotes(List<String> banks) {
    List<CompletableFuture<Quote>> futures = banks.stream()
        .map(b -> CompletableFuture.supplyAsync(() -> httpClient.blockingGet(b)))
        .toList();
    return futures.stream().map(CompletableFuture::join).toList();
}`,
    reference:
      "supplyAsync() without an explicit Executor uses ForkJoinPool.commonPool() sized to (CPU cores - 1). Blocking HTTP I/O starves the shared pool across the entire JVM. Fix: pass a dedicated bounded ExecutorService (or Java 21 Virtual Threads: Executors.newVirtualThreadPerTaskExecutor()) with timeouts (orTimeout).",
  },
];

function highlightCodeSafe(code) {
  const tokenRe = /(\/\/.*$|--.*$|"(?:\\.|[^"\\])*"|@[A-Za-z_][A-Za-z0-9_]*|\b(?:public|private|class|void|return|for|if|new|final|SELECT|FROM|WHERE|UPDATE|SET|BEGIN|COMMIT|AND|RETURNING)\b)/gm;
  return code
    .split("\n")
    .map((line, idx) => {
      let out = "";
      let last = 0;
      for (const m of line.matchAll(tokenRe)) {
        const tok = m[0];
        const pos = m.index;
        out += esc(line.slice(last, pos));
        if (tok.startsWith("//") || tok.startsWith("--")) {
          out += `<span class="cr-cm">${esc(tok)}</span>`;
        } else if (tok.startsWith('"')) {
          out += `<span class="cr-str">${esc(tok)}</span>`;
        } else if (tok.startsWith("@")) {
          out += `<span class="cr-ann">${esc(tok)}</span>`;
        } else {
          out += `<span class="cr-kw">${esc(tok)}</span>`;
        }
        last = pos + tok.length;
      }
      out += esc(line.slice(last));
      return `<div><span class="cr-ln">${idx + 1}</span>${out}</div>`;
    })
    .join("");
}

function buildLineDiffHtml(origText, editedText) {
  const a = origText.split("\n");
  const b = editedText.split("\n");
  const max = Math.max(a.length, b.length);
  const out = [];
  for (let i = 0; i < max; i++) {
    const la = a[i];
    const lb = b[i];
    if (la === lb) {
      out.push(`<div><span class="cr-ln">${i + 1}</span> ${esc(la ?? "")}</div>`);
    } else {
      if (la !== undefined) out.push(`<span class="cr-diff-del">- ${esc(la)}</span>`);
      if (lb !== undefined) out.push(`<span class="cr-diff-add">+ ${esc(lb)}</span>`);
    }
  }
  return out.join("");
}

window.openCodeReviewWorkspaceModal = function () {
  const opts = CODE_REVIEW_CHALLENGES.map(
    (c, i) => `<option value="${esc(c.id)}" ${i === 0 ? "selected" : ""}>${esc(c.title)}</option>`
  ).join("");

  openModal(
    "💻 Safe Code Review & Debugging Workspace (Non-Executing)",
    `
    <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;margin-bottom:8px;">
      <select class="select" id="crChallengeSel" style="flex:1;min-width:260px;" onchange="loadCodeReviewChallenge(this.value)">
        ${opts}
      </select>
      <span class="badge badge-emerald" style="font-size:11px;">🛡 Safe Static Review (No Server Exec)</span>
    </div>

    <div class="code-review-grid">
      <div>
        <div style="font-size:11.5px;font-weight:800;color:var(--text-muted);margin-bottom:4px;">PRODUCTION CODE UNDER REVIEW</div>
        <pre class="code-review-pre" id="crHighlightedPre"></pre>
      </div>
      <div>
        <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:4px;">
          <span style="font-size:11.5px;font-weight:800;color:var(--text-muted);">CANDIDATE FIX / LIVE EDIT</span>
          <button type="button" class="btn btn-sm btn-ghost" style="padding:1px 7px;font-size:11px;" onclick="toggleCodeReviewDiff()">⚡ Toggle Diff</button>
        </div>
        <textarea class="textarea" id="crEditorBox" rows="13" style="font-family:ui-monospace,monospace;font-size:12px;direction:ltr;text-align:left;"></textarea>
        <pre class="code-review-pre hidden" id="crDiffPre"></pre>
      </div>
    </div>

    <details style="margin:8px 0 12px;padding:8px 10px;background:var(--bg-elevated);border-radius:8px;border:1px solid var(--border-subtle);">
      <summary style="cursor:pointer;font-size:12.5px;font-weight:700;color:var(--accent);">👁 Interviewer Reference Diagnosis (Spoiler)</summary>
      <p id="crRefBox" style="margin:6px 0 0;font-size:12.5px;color:var(--text-secondary);"></p>
    </details>

    <div class="form-group">
      <label class="form-label">Candidate Code Review Diagnosis / Findings</label>
      <input class="input" id="crDiagnosisInp" placeholder="e.g. Identified AOP self-invocation bypass and proposed separate @Service bean..." />
    </div>
    <button class="btn btn-primary btn-sm" onclick="saveCodeReviewToEvidence()">✓ Save Findings to Cockpit Evidence</button>
    `
  );
  loadCodeReviewChallenge(CODE_REVIEW_CHALLENGES[0].id);
};

window.loadCodeReviewChallenge = function (id) {
  const ch = CODE_REVIEW_CHALLENGES.find((x) => x.id === id) || CODE_REVIEW_CHALLENGES[0];
  window._activeCrChallenge = ch;
  const pre = document.getElementById("crHighlightedPre");
  const ed = document.getElementById("crEditorBox");
  const diff = document.getElementById("crDiffPre");
  const ref = document.getElementById("crRefBox");
  if (pre) pre.innerHTML = highlightCodeSafe(ch.buggy);
  if (ed) {
    ed.value = ch.buggy;
    ed.classList.remove("hidden");
  }
  if (diff) diff.classList.add("hidden");
  if (ref) ref.textContent = ch.reference;
};

window.toggleCodeReviewDiff = function () {
  const ch = window._activeCrChallenge;
  const ed = document.getElementById("crEditorBox");
  const diff = document.getElementById("crDiffPre");
  if (!ch || !ed || !diff) return;
  if (diff.classList.contains("hidden")) {
    diff.innerHTML = buildLineDiffHtml(ch.buggy, ed.value);
    ed.classList.add("hidden");
    diff.classList.remove("hidden");
  } else {
    diff.classList.add("hidden");
    ed.classList.remove("hidden");
  }
};

window.saveCodeReviewToEvidence = function () {
  const ch = window._activeCrChallenge;
  const diag = document.getElementById("crDiagnosisInp")?.value?.trim() || "";
  if (!diag) {
    toast("Enter the candidate's code review findings first");
    return;
  }
  if (state.evalDraft) {
    const entry = `[Code Review: ${ch?.title || "Snippet"}] ${diag}`;
    state.evalDraft.evidence_quote = state.evalDraft.evidence_quote
      ? `${state.evalDraft.evidence_quote} | ${entry}`
      : entry;
    state.evalDraft.notes = state.evalDraft.notes ? `${state.evalDraft.notes} | ${entry}` : entry;
    closeModal();
    paintFocusCockpit();
    toast("Code review findings saved to Evidence ✓");
  }
};

/* ---------- OPTIONAL BROWSER SPEECH DICTATION (AR / EN) ---------- */
let _speechRec = null;
let _speechActive = false;

window.toggleNoteSpeechDictation = function () {
  const SR = window.SpeechRecognition || window.webkitSpeechRecognition;
  if (!SR) {
    toast("Browser Speech Recognition is not supported in this browser.");
    return;
  }
  const btn = document.getElementById("btnSpeechDictate");
  if (_speechActive && _speechRec) {
    _speechRec.stop();
    _speechActive = false;
    if (btn) btn.textContent = "🎙";
    return;
  }
  const rec = new SR();
  rec.lang = isArUi() ? "ar-EG" : "en-US";
  rec.interimResults = false;
  rec.continuous = false;
  rec.onresult = (evt) => {
    const transcript = evt.results?.[0]?.[0]?.transcript || "";
    if (transcript && state.evalDraft) {
      const notesEl = document.getElementById("evalNotesBox");
      const next = ((notesEl ? notesEl.value : state.evalDraft.notes) + " " + transcript).trim();
      state.evalDraft.notes = next;
      if (notesEl) {
        notesEl.value = next;
        notesEl.dispatchEvent(new Event("input"));
      }
      toast(`Dictated (${rec.lang}) ✓`);
    }
  };
  rec.onend = () => {
    _speechActive = false;
    if (btn) btn.textContent = "🎙";
  };
  rec.onerror = () => {
    _speechActive = false;
    if (btn) btn.textContent = "🎙";
  };
  _speechRec = rec;
  _speechActive = true;
  if (btn) btn.textContent = "⏹";
  rec.start();
  toast(`Listening (${rec.lang})...`);
};


window.downloadAuthenticatedExport = async function (url, filename, openInTab) {
  try {
    const headers = {};
    if (state.token) headers["Authorization"] = `Bearer ${state.token}`;
    if (state.activeCompanyId && state.activeCompanyId !== "all") {
      headers["X-Company-Id"] = state.activeCompanyId;
    }
    const res = await fetch(url, { headers });
    if (!res.ok) {
      throw new Error(`Export failed (HTTP ${res.status})`);
    }
    const rawBlob = await res.blob();
    const contentType = res.headers.get("content-type") || rawBlob.type || "application/octet-stream";
    const blob = new Blob([rawBlob], { type: contentType });
    const objUrl = URL.createObjectURL(blob);
    if (openInTab) {
      window.open(objUrl, "_blank", "noopener");
      setTimeout(() => URL.revokeObjectURL(objUrl), 60000);
    } else {
      const a = document.createElement("a");
      a.href = objUrl;
      a.download = filename;
      document.body.appendChild(a);
      a.click();
      a.remove();
      setTimeout(() => URL.revokeObjectURL(objUrl), 5000);
    }
  } catch (err) {
    toast(err.message);
  }
};


window.openResumeJdAiModal = async function (candInfo) {
  const cfg = await api("/api/ai/config").catch(() => ({ enabled: false }));
  const disabledNotice = !cfg.enabled
    ? `<div class="alert-box alert-danger" style="margin-bottom:10px;">
        AI Provider is disabled. Configure Ollama / OpenAI / Gemini in
        <button class="btn btn-sm btn-secondary" style="margin-inline-start:6px;" onclick="closeModal(); state.settingsTab='ai'; navigate('settings');">Settings → AI Provider</button>
      </div>`
    : `<div style="font-size:12px;color:var(--text-muted);margin-bottom:8px;">Provider: <strong>${esc(cfg.provider.toUpperCase())}</strong> (${esc(cfg.model)})</div>`;

  openModal(
    `🤖 AI Resume vs Job Description · ${candInfo.name}`,
    `
    ${disabledNotice}
    <div class="form-group">
      <label class="form-label">Candidate Resume / CV Text</label>
      <textarea class="textarea" id="rjResumeInp" rows="4" placeholder="Paste candidate resume text...">${esc(candInfo.resume_text || "")}</textarea>
    </div>
    <div class="form-group">
      <label class="form-label">Target Job Description</label>
      <textarea class="textarea" id="rjJdInp" rows="4" placeholder="Paste job description requirements..."></textarea>
    </div>
    <button class="btn btn-primary btn-sm" ${cfg.enabled ? "" : "disabled"} id="rjAnalyzeBtn">⚡ Cross-Analyze Resume vs JD</button>
    <div id="rjOutputBox" style="margin-top:12px;"></div>
    `
  );
  document.getElementById("rjAnalyzeBtn")?.addEventListener("click", async () => {
    const out = document.getElementById("rjOutputBox");
    if (out) out.innerHTML = `<div style="font-size:12.5px;color:var(--text-secondary);">Analyzing resume against JD...</div>`;
    try {
      const res = await api("/api/ai/analyze-resume-jd", {
        method: "POST",
        body: JSON.stringify({
          resume_text: document.getElementById("rjResumeInp").value,
          jd_text: document.getElementById("rjJdInp").value,
          target_role: candInfo.role || "senior",
        }),
      });
      const a = res.analysis || {};
      out.innerHTML = `
        <div class="lang-box" style="border-inline-start:3px solid var(--accent);">
          <div style="font-size:12.5px;margin-bottom:6px;"><strong>Fit Summary:</strong> ${esc(a.fit_summary || "")}</div>
          ${(a.claims_to_verify || []).length ? `<div style="font-size:12.5px;margin-bottom:6px;"><strong>🔍 Experience Claims to Probe:</strong><ul>${a.claims_to_verify.map((x) => `<li>${esc(x)}</li>`).join("")}</ul></div>` : ""}
          ${(a.skill_gaps || []).length ? `<div style="font-size:12.5px;color:var(--amber);margin-bottom:6px;"><strong>⚠ Skill Gaps:</strong> ${a.skill_gaps.map(esc).join(", ")}</div>` : ""}
          ${(a.tailored_questions || []).length ? `<div style="font-size:12.5px;"><strong>🎯 Tailored Probes:</strong><ul>${a.tailored_questions.map((q) => `<li><strong>[${esc(q.topic)}]</strong> ${esc(q.question_en)} ${q.question_ar ? `<div dir="rtl" style="color:var(--text-secondary);">${esc(q.question_ar)}</div>` : ""}</li>`).join("")}</ul></div>` : ""}
        </div>`;
    } catch (err) {
      if (out) out.innerHTML = `<div class="alert-box alert-danger">${esc(err.message)}</div>`;
    }
  });
};


window.customizeQuestionCopy = async function (sourceId) {
  try {
    const copy = await api(`/api/questions/${encodeURIComponent(sourceId)}/customize`, {
      method: "POST",
    });
    state.selectedLibraryId = copy.id;
    toast(`Created company copy ${copy.id} ✓`);
    if (window.reloadQuestionBankTable) await window.reloadQuestionBankTable();
    openQuestionEditorModal(copy.id);
  } catch (err) {
    toast(err.message);
  }
};


window.toggleBlueprintEditPanel = function () {
  const el = document.getElementById("bpEditPanel");
  if (el) el.classList.toggle("hidden");
};

window.saveEditedBlueprint = async function () {
  const bp = window._lastBlueprint;
  if (!bp || !bp.id) return;
  const newTitle = document.getElementById("bpEditTitle")?.value?.trim() || bp.title;
  const newRole = document.getElementById("bpEditRole")?.value || bp.detected_role || "senior";
  const updatedTopics = (bp.suggested_plan?.topics || []).map((t, i) => ({
    topic_slug: t.topic_slug,
    start_level: Number(document.querySelector(`.bp-ed-lvl[data-idx="${i}"]`)?.value || t.start_level || 3),
    weight: Number(document.querySelector(`.bp-ed-wt[data-idx="${i}"]`)?.value || t.weight || 1.5),
    sample_question_id: t.sample_question_id || null,
  }));
  const updatedPlan = {
    target_role: newRole,
    time_budget_min: bp.suggested_plan?.time_budget_min || 75,
    topics: updatedTopics,
    sample_question_ids: updatedTopics.map((t) => t.sample_question_id).filter(Boolean),
  };
  try {
    await api(`/api/blueprints/${encodeURIComponent(bp.id)}`, {
      method: "PUT",
      body: JSON.stringify({
        title: newTitle,
        target_role: newRole,
        suggested_plan: updatedPlan,
      }),
    });
    bp.title = newTitle;
    bp.detected_role = newRole;
    bp.suggested_plan = updatedPlan;
    renderBlueprintResult(bp);
    toast("Blueprint updated ✓");
  } catch (err) {
    toast(err.message);
  }
};
