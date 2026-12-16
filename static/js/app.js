/* ==========================================================================
   InterviewIQ — Complete SPA Controller (Vanilla ES6, Offline-First, RTL/LTR)
   ========================================================================== */

const state = {
  uiLang: localStorage.getItem("iq_ui_lang") || "en",
  qMode: localStorage.getItem("iq_q_mode") || "both", // both | en | ar
  candLang: "both",
  theme: localStorage.getItem("iq_theme") || "dark",
  currentView: "dashboard",
  activeSessionId: localStorage.getItem("iq_active_session") || null,
  sessionDetail: null,
  activeSqIndex: -1,
  topics: [],
  templates: [],
  domains: [],
  timerHandle: null,
  autosaveHandle: null,
  evalDraft: null,
  cheatTab: "all", // all | answer | hints
  qbShowAnswers: false,
};

function t(key) {
  return (window.I18N[state.uiLang] && window.I18N[state.uiLang][key]) || key;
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
  const res = await fetch(path, Object.assign({}, opts, { headers }));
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
  setTimeout(() => el.remove(), 3400);
}

function applyLocaleAndTheme() {
  const html = document.documentElement;
  html.setAttribute("lang", state.uiLang);
  html.setAttribute("dir", state.uiLang === "ar" ? "rtl" : "ltr");
  html.setAttribute("data-theme", state.theme);

  document.getElementById("uiLangLabel").textContent =
    state.uiLang === "ar" ? "English (LTR)" : "العربية (RTL)";
  document.getElementById("themeToggle").textContent = state.theme === "dark" ? "☀" : "☾";

  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const k = el.getAttribute("data-i18n");
    el.textContent = t(k);
  });

  document.querySelectorAll("[data-qmode]").forEach((btn) => {
    btn.classList.toggle("active", btn.getAttribute("data-qmode") === state.qMode);
  });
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

function navigate(view, params = {}) {
  state.currentView = view;
  document.querySelectorAll(".nav-item").forEach((b) => {
    b.classList.toggle("active", b.getAttribute("data-view") === view);
  });
  document.getElementById("sidebar").classList.remove("open");

  const titles = {
    dashboard: t("nav_dashboard"),
    start: t("nav_start"),
    active: t("nav_active"),
    bank: t("nav_bank"),
    topics: t("nav_topics"),
    candidates: t("nav_candidates"),
    reports: t("nav_reports"),
    settings: t("nav_settings"),
  };
  document.getElementById("pageTitle").textContent = titles[view] || "InterviewIQ";

  if (view === "dashboard") renderDashboard();
  else if (view === "start") renderStartInterview();
  else if (view === "active") renderActiveCockpit(params.sessionId || state.activeSessionId);
  else if (view === "bank") renderQuestionBank(params);
  else if (view === "topics") renderTopicsScreen();
  else if (view === "candidates") renderCandidatesScreen();
  else if (view === "reports") renderReportsScreen(params.sessionId);
  else if (view === "settings") renderSettingsScreen();
}

/* ==========================================================================
   1. DASHBOARD VIEW
   ========================================================================== */
async function renderDashboard() {
  const box = document.getElementById("viewContainer");
  const data = await api("/api/dashboard");
  const s = data.stats;

  document.getElementById("activeBadge").classList.toggle("hidden", s.active_sessions === 0);

  const rows = data.recent_sessions
    .map(
      (r) => `
      <tr>
        <td><strong>${esc(r.candidate_name)}</strong></td>
        <td><span class="badge badge-level">${esc(r.target_role.toUpperCase())}</span></td>
        <td><span class="badge ${r.status === "completed" ? "badge-reviewed" : "badge-draft"}">${esc(r.status)}</span></td>
        <td>${r.asked_count}</td>
        <td>${esc(r.final_recommendation || "—")}</td>
        <td>
          <button class="btn btn-sm btn-primary" onclick="resumeSession('${esc(r.id)}')">
            ${state.uiLang === "ar" ? "فتح الجلسة" : "Open Cockpit"}
          </button>
          <button class="btn btn-sm btn-ghost" onclick="navigate('reports', {sessionId:'${esc(r.id)}'})">
            ${state.uiLang === "ar" ? "التقرير" : "Report"}
          </button>
        </td>
      </tr>`
    )
    .join("");

  box.innerHTML = `
    <div class="alert-banner">${esc(t("understanding_guardrail"))}</div>

    <div class="stats-grid">
      <div class="stat-card">
        <div class="stat-label">${esc(t("stat_questions"))}</div>
        <div class="stat-value">${s.total_questions}</div>
        <div class="stat-sub">14 Topics + Optional Modules (EN + AR)</div>
      </div>
      <div class="stat-card">
        <div class="stat-label">${esc(t("stat_reviewed"))}</div>
        <div class="stat-value">${s.reviewed_questions} <span style="font-size:15px;color:var(--text-secondary)">/ ${s.draft_questions} draft</span></div>
        <div class="stat-sub">Needs verification: ${s.needs_verification}</div>
      </div>
      <div class="stat-card">
        <div class="stat-label">${esc(t("stat_candidates"))}</div>
        <div class="stat-value">${s.total_candidates}</div>
        <div class="stat-sub">Fairness-guarded profiles</div>
      </div>
      <div class="stat-card">
        <div class="stat-label">${esc(t("stat_sessions"))}</div>
        <div class="stat-value">${s.active_sessions} <span style="font-size:15px;color:var(--text-secondary)">/ ${s.completed_sessions} done</span></div>
        <div class="stat-sub">Auto-backed-up SQLite WAL</div>
      </div>
    </div>

    <div class="panel">
      <div class="panel-header">
        <h2 class="panel-title">${esc(t("recent_sessions"))}</h2>
        <div style="display:flex;gap:10px;flex-wrap:wrap;">
          <button class="btn btn-primary" onclick="navigate('start')">▶ ${esc(t("btn_new_interview"))}</button>
          <button class="btn" onclick="navigate('bank')">❖ ${esc(t("btn_browse_bank"))}</button>
        </div>
      </div>
      ${
        data.recent_sessions.length === 0
          ? `<p style="color:var(--text-secondary)">${esc(t("no_sessions"))}</p>`
          : `<table class="data-table">
              <thead>
                <tr>
                  <th>${state.uiLang === "ar" ? "المرشح" : "Candidate"}</th>
                  <th>${state.uiLang === "ar" ? "الدور" : "Role"}</th>
                  <th>${state.uiLang === "ar" ? "الحالة" : "Status"}</th>
                  <th>${state.uiLang === "ar" ? "الأسئلة" : "Questions"}</th>
                  <th>${state.uiLang === "ar" ? "القرار" : "Decision"}</th>
                  <th></th>
                </tr>
              </thead>
              <tbody>${rows}</tbody>
            </table>`
      }
    </div>
  `;
}

window.resumeSession = function (id) {
  state.activeSessionId = id;
  localStorage.setItem("iq_active_session", id);
  navigate("active", { sessionId: id });
};

/* ==========================================================================
   2. START NEW INTERVIEW VIEW
   ========================================================================== */
async function renderStartInterview() {
  await bootstrapReferenceData();
  const candidates = await api("/api/candidates");
  const box = document.getElementById("viewContainer");

  const candOpts = candidates
    .map((c) => `<option value="${esc(c.id)}">${esc(c.display_name)} (${esc(c.target_role)})</option>`)
    .join("");

  const tplOpts = state.templates
    .map(
      (tp) =>
        `<option value="${esc(tp.slug)}" data-role="${esc(tp.target_role)}" data-budget="${tp.default_time_budget_min}">
          ${esc(state.uiLang === "ar" ? tp.name_ar : tp.name_en)} (${tp.default_time_budget_min}m)
        </option>`
    )
    .join("");

  const topicRows = state.topics
    .map(
      (tp) => `
      <tr>
        <td>
          <label style="display:flex;align-items:center;gap:8px;cursor:pointer;">
            <input type="checkbox" class="st-topic-chk" data-slug="${esc(tp.slug)}" ${!tp.is_optional ? "checked" : ""} />
            <strong>${esc(state.uiLang === "ar" ? tp.name_ar : tp.name_en)}</strong>
            <span class="badge badge-topic">${tp.question_count} Q</span>
          </label>
        </td>
        <td>
          <input type="number" step="0.2" min="0.2" max="5" class="input st-topic-weight" data-slug="${esc(tp.slug)}" value="1.5" style="max-width:95px" />
        </td>
        <td>
          <select class="select st-topic-lvl" data-slug="${esc(tp.slug)}" style="max-width:110px">
            <option value="1">L1 Basic</option>
            <option value="2">L2 Practical</option>
            <option value="3" selected>L3 Advanced</option>
            <option value="4">L4 Production</option>
            <option value="5">L5 Architect</option>
          </select>
        </td>
      </tr>`
    )
    .join("");

  box.innerHTML = `
    <div class="grid-2">
      <div class="panel">
        <div class="panel-header">
          <h2 class="panel-title">1. ${state.uiLang === "ar" ? "بيانات المرشح والقالب" : "Candidate & Role Profile"}</h2>
        </div>

        <div class="form-group">
          <label class="form-label">${esc(t("lbl_select_existing"))}</label>
          <select class="select" id="existingCandSelect">
            <option value="">${state.uiLang === "ar" ? "— إنشاء مرشح جديد بالأسفل —" : "— Create new candidate below —"}</option>
            ${candOpts}
          </select>
        </div>

        <div id="newCandFields">
          <div class="form-group">
            <label class="form-label">${esc(t("lbl_candidate_name"))}</label>
            <input class="input" id="candNameInput" placeholder="e.g. Ahmed M. / Candidate-104" />
          </div>
          <div class="grid-2">
            <div class="form-group">
              <label class="form-label">${esc(t("lbl_years_exp"))}</label>
              <input type="number" min="0" max="40" class="input" id="candExpInput" placeholder="6" />
            </div>
            <div class="form-group">
              <label class="form-label">${esc(t("lbl_ref_code"))}</label>
              <input class="input" id="candRefInput" placeholder="REQ-JAVA-2026" />
            </div>
          </div>
        </div>

        <div class="form-group">
          <label class="form-label">${esc(t("lbl_target_role"))}</label>
          <select class="select" id="tplSelect">${tplOpts}</select>
        </div>

        <div class="form-group">
          <label class="form-label">${esc(t("lbl_time_budget"))}</label>
          <input type="number" class="input" id="budgetInput" value="75" min="15" max="240" />
        </div>

        <button class="btn btn-primary" style="width:100%;padding-block:12px;font-size:15px;" id="launchSessionBtn">
          ⚡ ${esc(t("btn_create_and_start"))}
        </button>
      </div>

      <div class="panel">
        <div class="panel-header">
          <h2 class="panel-title">2. ${state.uiLang === "ar" ? "خطة المواضيع والأوزان ومستوى البداية" : "Topic Plan, Weights & Starting Levels"}</h2>
        </div>
        <div style="max-height:520px;overflow-y:auto;" class="table-scroll">
          <table class="data-table">
            <thead>
              <tr>
                <th>${state.uiLang === "ar" ? "الموضوع" : "Topic"}</th>
                <th>${state.uiLang === "ar" ? "الوزن" : "Weight"}</th>
                <th>${state.uiLang === "ar" ? "مستوى البداية" : "Start Level"}</th>
              </tr>
            </thead>
            <tbody>${topicRows}</tbody>
          </table>
        </div>
      </div>
    </div>
  `;

  const tplSelect = document.getElementById("tplSelect");
  const syncTemplateToTable = () => {
    const slug = tplSelect.value;
    const tpl = state.templates.find((x) => x.slug === slug);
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
  tplSelect.addEventListener("change", syncTemplateToTable);
  syncTemplateToTable();

  document.getElementById("existingCandSelect").addEventListener("change", (e) => {
    document.getElementById("newCandFields").classList.toggle("hidden", Boolean(e.target.value));
  });

  document.getElementById("launchSessionBtn").addEventListener("click", async () => {
    try {
      let candId = document.getElementById("existingCandSelect").value;
      const tpl = state.templates.find((x) => x.slug === tplSelect.value);
      const role = tpl ? tpl.target_role : "senior";

      if (!candId) {
        const name = document.getElementById("candNameInput").value.trim();
        if (!name) {
          toast(state.uiLang === "ar" ? "يرجى إدخال اسم أو رمز المرشح" : "Please enter candidate name/alias");
          return;
        }
        const expRaw = document.getElementById("candExpInput").value;
        const created = await api("/api/candidates", {
          method: "POST",
          body: JSON.stringify({
            display_name: name,
            target_role: role,
            years_experience: expRaw ? Number(expRaw) : null,
            reference_code: document.getElementById("candRefInput").value.trim(),
            notes: "",
          }),
        });
        candId = created.id;
      }

      const chosenTopics = [];
      document.querySelectorAll(".st-topic-chk:checked").forEach((chk) => {
        const s = chk.getAttribute("data-slug");
        const w = Number(document.querySelector(`.st-topic-weight[data-slug="${s}"]`).value || 1.0);
        const l = Number(document.querySelector(`.st-topic-lvl[data-slug="${s}"]`).value || 2);
        chosenTopics.push({ topic_slug: s, weight: w, start_level: l });
      });

      const session = await api("/api/sessions", {
        method: "POST",
        body: JSON.stringify({
          candidate_id: candId,
          target_role: role,
          template_slug: tplSelect.value,
          ui_lang: state.qMode,
          time_budget_min: Number(document.getElementById("budgetInput").value || 60),
          topics: chosenTopics,
        }),
      });

      state.activeSessionId = session.session.id;
      state.activeSqIndex = -1;
      state.evalDraft = null;
      localStorage.setItem("iq_active_session", state.activeSessionId);

      // Automatically ask the top adaptive opening suggestion if available
      if (session.adaptive && session.adaptive.suggestions && session.adaptive.suggestions.length > 0) {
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
   3. ACTIVE INTERVIEW COCKPIT
   ========================================================================== */
async function renderActiveCockpit(sessionId) {
  clearInterval(state.timerHandle);
  const box = document.getElementById("viewContainer");
  if (!sessionId) {
    box.innerHTML = `
      <div class="panel" style="text-align:center;padding:48px;">
        <h2>${state.uiLang === "ar" ? "لا توجد مقابلة نشطة محددة" : "No Active Interview Selected"}</h2>
        <p style="color:var(--text-secondary)">${state.uiLang === "ar" ? "ابدأ مقابلة جديدة أو افتح جلسة سابقة من لوحة التحكم." : "Start a new interview or resume one from the Dashboard."}</p>
        <button class="btn btn-primary" onclick="navigate('start')">▶ ${esc(t("btn_new_interview"))}</button>
      </div>`;
    return;
  }

  try {
    const detail = await api(`/api/sessions/${sessionId}`);
    state.sessionDetail = detail;
    if (state.activeSqIndex < 0 || state.activeSqIndex >= detail.questions.length) {
      state.activeSqIndex = detail.questions.length - 1;
    }
    paintCockpit();
    startSessionTimer();
  } catch (err) {
    box.innerHTML = `<div class="panel"><p>${esc(err.message)}</p><button class="btn btn-primary" onclick="navigate('start')">${esc(t("btn_new_interview"))}</button></div>`;
  }
}

function startSessionTimer() {
  clearInterval(state.timerHandle);
  if (!state.sessionDetail || state.sessionDetail.session.status === "completed") return;
  state.timerHandle = setInterval(() => {
    if (!state.sessionDetail) return;
    state.sessionDetail.session.elapsed_sec = (state.sessionDetail.session.elapsed_sec || 0) + 1;
    const el = document.getElementById("liveTimerChip");
    if (el) {
      el.textContent = `${fmtClock(state.sessionDetail.session.elapsed_sec)} / ${state.sessionDetail.session.time_budget_min}:00`;
    }
  }, 1000);
}

function paintCockpit() {
  const d = state.sessionDetail;
  const s = d.session;
  const box = document.getElementById("viewContainer");
  const curSq = d.questions[state.activeSqIndex] || null;

  // Initialize evalDraft ONLY when switching to a different session_question_id so in-progress clicks/notes are never wiped!
  if (curSq) {
    if (!state.evalDraft || state.evalDraft.sq_id !== curSq.session_question_id) {
      const ev = curSq.evaluation;
      const kps = (curSq.question.knowledge_points || []).map((k) => {
        const found = ev && ev.kp_results ? ev.kp_results.find((x) => x.kp_code === k.id) : null;
        return { kp_code: k.id, status: found ? found.status : "hit" };
      });
      state.evalDraft = {
        sq_id: curSq.session_question_id,
        outcome: ev ? ev.outcome : "STRONG",
        score: ev ? ev.score : 4,
        practical_rating: ev ? ev.practical_rating : null,
        problem_solving_rating: ev ? ev.problem_solving_rating : null,
        depth_rating: ev ? ev.depth_rating : null,
        communication_rating: ev ? ev.communication_rating : null,
        memorization_flag: ev ? ev.memorization_flag : "none",
        twist_asked: ev ? ev.twist_asked : false,
        twist_passed: ev ? ev.twist_passed : null,
        hints_used: ev ? ev.hints_used : 0,
        notes: ev ? ev.notes : "",
        kp_results: kps,
      };
    }
  } else {
    state.evalDraft = null;
  }

  const topicStrip = d.topics
    .map(
      (tp) => `
      <button class="topic-pill ${tp.topic_slug === d.current_topic_slug ? "current" : ""} ${tp.status === "closed" ? "closed" : ""}"
              onclick="switchTopicCursor('${esc(tp.topic_slug)}')">
        <span>${esc(state.uiLang === "ar" ? tp.name_ar : tp.name_en)}</span>
        <span class="badge badge-level">L${tp.current_level} · Ceil L${tp.ceiling_level}</span>
      </button>`
    )
    .join("");

  const qTabs = d.questions
    .map(
      (q, idx) => `
      <button class="btn btn-sm ${idx === state.activeSqIndex ? "btn-primary" : "btn-ghost"}"
              onclick="selectSessionQuestion(${idx})">
        Q${idx + 1}: ${esc(q.question.id || "ADHOC")} ${q.evaluation ? `(${q.evaluation.score}/6)` : "•"}
      </button>`
    )
    .join("");

  const closeBanner =
    d.adaptive && d.adaptive.should_close_topic
      ? `<div class="alert-banner" style="display:flex;justify-content:space-between;align-items:center;gap:12px;">
          <span>⚠ ${esc(state.uiLang === "ar" ? d.adaptive.close_reason_ar : d.adaptive.close_reason_en)}</span>
          <button class="btn btn-sm" onclick="closeCurrentTopic('${esc(d.current_topic_slug)}')">
            ${state.uiLang === "ar" ? "إغلاق هذا الموضوع" : "Close Topic"}
          </button>
        </div>`
      : "";

  const suggestionsHtml = (d.adaptive.suggestions || [])
    .map(
      (sg) => `
      <div class="suggestion-card">
        <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;">
          <div>
            <code dir="ltr">${esc(sg.question_id)}</code>
            <span class="badge badge-level">L${sg.level}</span>
            <span class="badge badge-topic">${esc(sg.question_type)}</span>
          </div>
          <button class="btn btn-sm btn-primary" onclick="askQuestionById('${esc(sg.question_id)}', 'suggested')">
            ${state.uiLang === "ar" ? "اطرح هذا السؤال ←" : "Ask Next →"}
          </button>
        </div>
        <div style="font-size:13px;">${esc(state.uiLang === "ar" ? sg.title_ar : sg.title_en)}</div>
        <div class="suggestion-reason">↳ ${esc(state.uiLang === "ar" ? sg.reason_ar : sg.reason_en)}</div>
      </div>`
    )
    .join("");

  box.innerHTML = `
    <!-- Header Bar -->
    <div class="panel" style="margin-block-end:16px;padding:14px 18px;">
      <div style="display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:12px;">
        <div style="display:flex;align-items:center;gap:12px;flex-wrap:wrap;">
          <strong style="font-size:17px;">${esc(s.candidate_name)}</strong>
          <span class="badge badge-level">${esc(s.target_role.toUpperCase())}</span>
          <span class="timer-chip" id="liveTimerChip">${fmtClock(s.elapsed_sec)} / ${s.time_budget_min}:00</span>
          <span class="badge badge-reviewed">
            Tech: ${d.live_scores.technical_overall !== null ? d.live_scores.technical_overall.toFixed(2) + "/6" : "—"}
          </span>
        </div>
        <div style="display:flex;flex-wrap:wrap;gap:8px;">
          <button class="btn btn-sm" onclick="openCandidateScreenShare()">🖥 ${esc(t("btn_candidate_view"))}</button>
          <button class="btn btn-sm" onclick="openManualPickerModal()">❖ ${esc(t("btn_pick_manual"))}</button>
          <button class="btn btn-sm" onclick="openAdhocModal()">${esc(t("btn_adhoc"))}</button>
          <button class="btn btn-sm" onclick="openDomainAssessmentModal()">🏢 ${esc(t("btn_domain_mod"))}</button>
          <button class="btn btn-sm" onclick="openSysDesignModal()">🏗 ${esc(t("btn_sysdesign_mod"))}</button>
          <button class="btn btn-sm btn-success" onclick="openWrapupModal()">✓ ${esc(t("btn_wrapup"))}</button>
        </div>
      </div>
    </div>

    ${closeBanner}

    <!-- Topic Progress Cursors -->
    <div class="topic-strip">${topicStrip}</div>

    <!-- Asked Questions Timeline Tabs -->
    <div style="display:flex;flex-wrap:wrap;gap:6px;margin-block-end:16px;">${qTabs}</div>

    <div class="cockpit-grid">
      <!-- LEFT: Question, Twist, Incident Steps, Indicators -->
      <div>
        ${curSq ? renderActiveQuestionCard(curSq) : renderEmptyQuestionCard()}
      </div>

      <!-- RIGHT: Sticky Evaluation Dock & Deterministic Suggestions -->
      <div class="cockpit-side">
        ${curSq ? renderEvaluationPanel(curSq) : ""}
        <div class="panel">
          <div class="panel-header">
            <h3 class="panel-title">${esc(t("suggestions_title"))}</h3>
          </div>
          ${
            suggestionsHtml ||
            `<p style="color:var(--text-secondary)">${state.uiLang === "ar" ? "لا توجد أسئلة متبقية مطابقة؛ اختر يدوياً من البنك أو انتقل للتقرير." : "No remaining unasked matches; pick manually from bank or wrap up."}</p>`
          }
        </div>
      </div>
    </div>
  `;

  bindEvaluationHandlers();
}

function renderEmptyQuestionCard() {
  return `
    <div class="panel" style="padding:36px;text-align:center;">
      <h3>${state.uiLang === "ar" ? "اختر سؤال البداية من الاقتراحات على الجانب أو من بنك الأسئلة" : "Pick your opening question from the suggestions panel or Question Bank"}</h3>
      <button class="btn btn-primary" onclick="openManualPickerModal()">❖ ${esc(t("btn_pick_manual"))}</button>
    </div>`;
}

function getInteractionPlaybook(qType, isAr) {
  const typeCueEn = {
    troubleshooting: "Ask for hypotheses first, then ask which exact command, log, or metric proves each hypothesis before jumping to fixes.",
    "code-reading": "Let the candidate trace the snippet line-by-line out loud; stay quiet when they pause and watch if they catch subtle runtime bugs.",
    "trade-off": "Challenge their first choice by changing one scale or consistency constraint — strong engineers name when NOT to use their pick.",
    "failure-mode": "Push them to trace the exact blast radius step-by-step when the dependency hangs or crashes mid-flight.",
    "staged-incident": "Do NOT reveal the next clue early! Ask what they check first and log their conclusion before clicking 'Reveal Next Clue'.",
    "teach-back": "Play the role of a curious junior developer — ask naive 'Wait, why?' follow-ups to test whether they truly own the mental model.",
    experience: "Listen for 'I' vs 'We' — gently ask which exact class, query, or production bug THEY personally authored and fixed.",
    scenario: "Ask them to map concepts directly to the scenario rather than reciting textbook definitions.",
  };
  const typeCueAr = {
    troubleshooting: "اطلب منه الفرضيات أولاً، ثم اسأله عن الأمر أو السجل أو المقياس الذي يثبت كل فرضية قبل القفز للحل.",
    "code-reading": "دع المرشح يتتبع الكود سطراً بسطر بصوت عالٍ؛ لا تقاطعه وراقب هل يلتقط أخطاء وقت التشغيل الدقيقة.",
    "trade-off": "تحدّ اختياره الأول بتغيير قيد واحد في الحمل أو الاتساق — المهندس الحقيقي يعرف متى لا يستخدم أداته المفضلة.",
    "failure-mode": "اطلب منه تتبع نطاق الأثر خطوة بخطوة لحظة تعطل أو بطء الخدمة التابعة في منتصف العملية.",
    "staged-incident": "لا تكشف الدليل التالي مبكراً! اسأله ماذا يفحص أولاً وسجّل استنتاجه قبل الضغط على 'Reveal Next Clue'.",
    "teach-back": "تقمّص دور مطور مبتدئ واسأل 'لماذا؟' لتتأكد أنه يفهم الآلية بعمق ولا يردد تعريفاً محفوظاً.",
    experience: "انتبه لـ 'أنا' مقابل 'نحن' — اسأله بلطف عن الجزء أو الاستعلام أو الخطأ الذي كتبه وأصلحه بنفسه.",
    scenario: "اطلب منه ربط المفاهيم مباشرة بالسيناريو المطروح بدلاً من سرد تعريفات نظرية عامة.",
  };

  if (isAr) {
    return [
      { title: "1. اطرح السيناريو واصمت 5–10 ثوانٍ", body: typeCueAr[qType] || typeCueAr.scenario },
      { title: "2. اسأل 'لماذا؟' (آلية العمل)", body: "إذا ذكر مصطلحاً (مثل volatile أو Outbox)، اسأله: 'اشرح لي ما يحدث داخلياً خطوة بخطوة'." },
      { title: "3. وجّهه بالتلميحات عند التعثر", body: "إذا توقف لأكثر من 30 ثانية، قدّم التلميح رقم 1 أدناه واضغط (+1 تلميح) دون قراءة الإجابة النموذجية." },
      { title: "4. اختبره بسؤال Twist والتحقق", body: "اطرح سؤال الالتفاف (Twist) ثم اسأله: 'ما الأداة أو المقياس الذي يؤكد ذلك في الإنتاج؟'" },
    ];
  }
  return [
    { title: "1. Present & Pause (5–10s)", body: typeCueEn[qType] || typeCueEn.scenario },
    { title: "2. Probe the Mechanism (WHY)", body: "If they name a buzzword (e.g., volatile, Outbox), ask: 'Walk me through what happens under the hood step by step.'" },
    { title: "3. Nudge with Hints if Stuck", body: "If stalled >30s, share Hint #1 below and click (+1 Hint). Never read the Answer Key aloud." },
    { title: "4. Deliver Twist & Verify", body: "Ask the Twist Probe, then verify: 'What command, metric, or log confirms this in production?'" },
  ];
}

window.recordHintUsed = function () {
  if (!state.evalDraft) return;
  syncDraftFromDom();
  state.evalDraft.hints_used = (state.evalDraft.hints_used || 0) + 1;
  paintCockpit();
  toast(
    state.uiLang === "ar"
      ? `تم تسجيل استخدام تلميح (المجموع: ${state.evalDraft.hints_used})`
      : `Logged hint used (Total: ${state.evalDraft.hints_used})`
  );
};

window.setCheatTab = function (tab) {
  syncDraftFromDom();
  state.cheatTab = tab;
  paintCockpit();
};

function renderActiveQuestionCard(sq) {
  const q = sq.question;
  const showEn = state.qMode === "both" || state.qMode === "en";
  const showAr = state.qMode === "both" || state.qMode === "ar";
  const singleCol = !(showEn && showAr);

  const easierBtns = ((q.links && q.links.easier) || [])
    .map((id) => `<button class="btn btn-sm btn-ghost" onclick="askQuestionById('${esc(id)}','manual')">↓ Easier: ${esc(id)}</button>`)
    .join("");
  const harderBtns = ((q.links && q.links.harder) || [])
    .map((id) => `<button class="btn btn-sm btn-ghost" onclick="askQuestionById('${esc(id)}','manual')">↑ Harder: ${esc(id)}</button>`)
    .join("");

  // Staged Incident Simulation Progressive Clues
  let stagedHtml = "";
  if (q.scenario_steps && q.scenario_steps.length > 0) {
    const revealed = Math.max(1, sq.revealed_steps || 1);
    const stepsCards = q.scenario_steps
      .slice(0, revealed)
      .map((st, idx) => {
        const noteVal = (sq.step_notes && sq.step_notes[idx]) || "";
        return `
          <div class="lang-box" style="margin-block-end:10px;border-inline-start:3px solid var(--rose);">
            <strong>${esc(state.uiLang === "ar" ? st.title_ar : st.title_en)}</strong>
            <p style="margin:6px 0;">${formatCodeInline(state.uiLang === "ar" ? st.clue_ar : st.clue_en)}</p>
            ${st.expected_inquiry_en ? `<div style="font-size:12px;color:var(--emerald)">Interviewer look-for: ${esc(st.expected_inquiry_en)}</div>` : ""}
            <input class="input incident-step-note" data-step-idx="${idx}" placeholder="${state.uiLang === "ar" ? "سجّل ما طلبه المرشح واستنتاجه في هذه الخطوة..." : "Log what candidate asked for & concluded at this step..."}" value="${esc(noteVal)}" style="margin-top:8px;" />
          </div>`;
      })
      .join("");

    const canRevealMore = revealed < q.scenario_steps.length;
    stagedHtml = `
      <div class="twist-box" style="background:var(--rose-soft);border-color:rgba(244,63,94,0.35);">
        <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:10px;">
          <strong>🚨 Staged Production Incident Clues (${revealed} / ${q.scenario_steps.length})</strong>
          <div style="display:flex;gap:8px;">
            <button class="btn btn-sm" onclick="saveIncidentSteps('${esc(sq.session_question_id)}', ${revealed})">Save Step Notes</button>
            ${
              canRevealMore
                ? `<button class="btn btn-sm btn-primary" onclick="saveIncidentSteps('${esc(sq.session_question_id)}', ${revealed + 1})">Reveal Next Clue (${revealed + 1}/${q.scenario_steps.length})</button>`
                : ""
            }
          </div>
        </div>
        ${stepsCards}
      </div>`;
  }

  const twistHas = q.twist_probe && (q.twist_probe.en || q.twist_probe.ar);
  const twistHtml = twistHas
    ? `
      <div class="twist-box">
        <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;">
          <strong>⚡ ${esc(t("twist_title"))}</strong>
          <div style="display:flex;gap:8px;align-items:center;">
            <label style="font-size:12.5px;cursor:pointer;">
              <input type="checkbox" id="twistAskedChk" ${state.evalDraft.twist_asked ? "checked" : ""} />
              ${state.uiLang === "ar" ? "تم طرح الـ Twist" : "Twist Asked"}
            </label>
            <select class="select" id="twistPassedSel" style="width:auto;padding:3px 8px;font-size:12px;">
              <option value="" ${state.evalDraft.twist_passed === null ? "selected" : ""}>— Result —</option>
              <option value="true" ${state.evalDraft.twist_passed === true ? "selected" : ""}>✓ Adapted / Passed</option>
              <option value="false" ${state.evalDraft.twist_passed === false ? "selected" : ""}>✕ Broke / Memorized</option>
            </select>
          </div>
        </div>
        ${showEn && q.twist_probe.en ? `<p lang="en" dir="ltr" style="margin:8px 0 4px;">${formatCodeInline(q.twist_probe.en)}</p>` : ""}
        ${showAr && q.twist_probe.ar ? `<p lang="ar" dir="rtl" style="margin:4px 0 0;">${formatCodeInline(q.twist_probe.ar)}</p>` : ""}
      </div>`
    : "";

  const strongList = (q.strong_indicators || []).map((x) => `<li>${formatCodeInline(x)}</li>`).join("");
  const weakList = (q.weak_indicators || [])
    .concat((q.misconceptions || []).map((m) => `Misconception: ${m}`))
    .map((x) => `<li>${formatCodeInline(x)}</li>`)
    .join("");
  const isArUi = state.uiLang === "ar";
  const kpAnswerList = (q.knowledge_points || [])
    .map((k) => `<li><code dir="ltr">${esc(k.id)}</code> — ${formatCodeInline(k.text)}</li>`)
    .join("");
  const criteriaList = (q.evaluation_criteria || [])
    .map((c) => `<li>${formatCodeInline(c)}</li>`)
    .join("");

  const rawHintsEn = (q.hints && q.hints.en) || [];
  const rawHintsAr = (q.hints && q.hints.ar) || [];
  const activeHints =
    state.qMode === "ar"
      ? rawHintsAr.length ? rawHintsAr : rawHintsEn
      : state.qMode === "en"
        ? rawHintsEn.length ? rawHintsEn : rawHintsAr
        : isArUi
          ? rawHintsAr.length ? rawHintsAr : rawHintsEn
          : rawHintsEn.length ? rawHintsEn : rawHintsAr;

  const hintsRowsHtml = activeHints
    .map(
      (h, idx) => `
      <div class="hint-row">
        <div><strong>#${idx + 1}:</strong> ${formatCodeInline(h)}</div>
        <button type="button" class="btn btn-sm btn-ghost" onclick="recordHintUsed()" title="${isArUi ? "سجّل أنك أعطيت هذا التلميح للمرشح" : "Log that you gave this hint to the candidate"}">
          ${isArUi ? "+1 تلميح" : "+1 Hint"}
        </button>
      </div>`
    )
    .join("");

  const playbookHtml = getInteractionPlaybook(q.type, isArUi)
    .map(
      (step) => `
      <div class="playbook-step">
        <strong>${esc(step.title)}</strong>
        <div>${esc(step.body)}</div>
      </div>`
    )
    .join("");

  return `
    <div class="panel">
      <div class="panel-header">
        <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
          <code dir="ltr" style="font-size:13.5px;font-weight:800;">${esc(q.id)}</code>
          <span class="badge badge-level">Level ${q.level}</span>
          <span class="badge badge-topic">${esc(q.topic)} / ${esc(q.subtopic)}</span>
          <span class="badge badge-draft">${esc(q.type)}</span>
          <span class="badge badge-medium">Origin: ${esc(sq.origin)}</span>
        </div>
        <div style="display:flex;gap:6px;flex-wrap:wrap;">${easierBtns}${harderBtns}</div>
      </div>

      <!-- Bilingual Question & Scenario -->
      <div class="bilingual-grid ${singleCol ? "single-col" : ""}">
        ${
          showEn
            ? `<div class="lang-box" lang="en" dir="ltr">
                <span class="lang-tag">English (LTR)</span>
                ${q.en.scenario ? `<div class="scenario-strip">${formatCodeInline(q.en.scenario)}</div>` : ""}
                <p class="question-main-text">${formatCodeInline(q.en.question)}</p>
              </div>`
            : ""
        }
        ${
          showAr
            ? `<div class="lang-box" lang="ar" dir="rtl">
                <span class="lang-tag">العربية (RTL)</span>
                ${q.ar.scenario ? `<div class="scenario-strip">${formatCodeInline(q.ar.scenario)}</div>` : ""}
                <p class="question-main-text">${formatCodeInline(q.ar.question)}</p>
              </div>`
            : ""
        }
      </div>

      <!-- Depth Probe Ladder -->
      <div class="ladder-steps" title="${esc(t("ladder_title"))}">
        <span class="ladder-chip">1. WHAT happens</span>
        <span class="ladder-chip">2. WHY (Mechanism)</span>
        <span class="ladder-chip" style="border-color:var(--amber);color:var(--amber)">3. WHAT IF (Twist)</span>
        <span class="ladder-chip">4. HOW TO VERIFY (Tool / Metric / Log)</span>
        <span class="ladder-chip">5. WHEN NOT TO USE</span>
      </div>

      ${stagedHtml}
      ${twistHtml}

      <!-- Tabbed Interviewer-Only Cheat Sheet (Hidden in Candidate View) -->
      <div style="margin-block-start:18px;">
        <div class="cheat-tabs" role="tablist">
          <button type="button" class="cheat-tab ${state.cheatTab === "all" ? "active" : ""}" onclick="setCheatTab('all')">
            ${isArUi ? "الكل (دليل المحاور)" : "All Guidance"}
          </button>
          <button type="button" class="cheat-tab ${state.cheatTab === "answer" ? "active" : ""}" onclick="setCheatTab('answer')">
            ✅ ${isArUi ? "الإجابة الصحيحة و Twist" : "Answer Key & Indicators"}
          </button>
          <button type="button" class="cheat-tab ${state.cheatTab === "hints" ? "active" : ""}" onclick="setCheatTab('hints')">
            💡 ${isArUi ? `التلميحات وكيف تتفاعل (${activeHints.length})` : `Hints & How to Interact (${activeHints.length})`}
          </button>
        </div>

        ${
          state.cheatTab === "all" || state.cheatTab === "answer"
            ? `<!-- 1. Expected Correct Answer & Twist Key -->
               <div class="answer-key-box">
                 <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:6px;margin-bottom:6px;">
                   <strong style="color:var(--emerald)">✅ ${isArUi ? "مفتاح الإجابة الصحيحة المتوقعة وإجابة الـ Twist (للمحاور فقط — لا تقرأه حرفياً)" : "Expected Correct Answer & Twist Key (Interviewer Reference — Never Read Aloud)"}</strong>
                 </div>
                 ${
                   kpAnswerList
                     ? `<div style="font-size:12.5px;font-weight:700;margin-top:4px;">${isArUi ? "عناصر الإجابة الصحيحة الأساسية:" : "Core Correct Answer Outline:"}</div>
                        <ul style="margin:4px 0 8px;padding-inline-start:18px;font-size:13px;">${kpAnswerList}</ul>`
                     : ""
                 }
                 ${
                   criteriaList
                     ? `<div style="font-size:12.5px;font-weight:700;color:var(--amber);">${isArUi ? "إجابة سؤال الـ Twist ومعيار الاجتياز:" : "Expected Twist Answer & Passing Criteria:"}</div>
                        <ul style="margin:4px 0 0;padding-inline-start:18px;font-size:13px;">${criteriaList}</ul>`
                     : ""
                 }
               </div>

               <!-- 2. Strong vs Weak Indicators -->
               <div class="grid-2" style="margin-bottom:12px;">
                 <div class="lang-box" style="border-inline-start:3px solid var(--emerald);">
                   <strong style="color:var(--emerald)">✓ ${esc(t("strong_title"))}</strong>
                   <ul style="margin:8px 0 0;padding-inline-start:18px;font-size:13px;">${strongList || "<li>Explains causal mechanism and verification steps</li>"}</ul>
                 </div>
                 <div class="lang-box" style="border-inline-start:3px solid var(--rose);">
                   <strong style="color:var(--rose)">⚑ ${esc(t("weak_title"))}</strong>
                   <ul style="margin:8px 0 0;padding-inline-start:18px;font-size:13px;">${weakList || "<li>Recites textbook definition without trade-offs</li>"}</ul>
                 </div>
               </div>`
            : ""
        }

        ${
          state.cheatTab === "all" || state.cheatTab === "hints"
            ? `<!-- 3. Question-Specific Coaching Hints + How to Interact Playbook -->
               <div class="playbook-box">
                 <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;margin-bottom:6px;">
                   <strong style="color:var(--accent)">💡 ${isArUi ? "تلميحات توجيه المرشح (إذا تعثر) وكيف تتفاعل معه" : "Coaching Hints (If Candidate Stalls) & How to Interact"}</strong>
                   <span class="badge badge-topic">${isArUi ? `التلميحات المستخدمة: ${state.evalDraft.hints_used}` : `Hints Used: ${state.evalDraft.hints_used}`}</span>
                 </div>
                 ${
                   hintsRowsHtml ||
                   `<div class="hint-row"><div>${isArUi ? "اطلب من المرشح تتبع الحالة خطوة بخطوة وتسمية الأداة التي سيتحقق بها في الإنتاج." : "Ask the candidate to trace the failure step-by-step and name the exact production tool/metric they would inspect."}</div><button type="button" class="btn btn-sm btn-ghost" onclick="recordHintUsed()">+1 Hint</button></div>`
                 }
                 <div style="font-size:12px;font-weight:700;margin-top:12px;color:var(--text-secondary);">
                   🧭 ${isArUi ? `دليل التفاعل مع المرشح (نمط السؤال: ${q.type}):` : `How to Interact with the Candidate (${q.type} flow):`}
                 </div>
                 <div class="playbook-steps">${playbookHtml}</div>
               </div>`
            : ""
        }
      </div>
    </div>
  `;
}

function renderEvaluationPanel(sq) {
  const q = sq.question;
  const ed = state.evalDraft;
  const outcomes = [
    ["EXCEPTIONAL", "Exceptional"],
    ["STRONG", "Strong"],
    ["CORRECT", "Correct (Shallow)"],
    ["PARTIAL", "Partial"],
    ["MEMORIZED", "Memorized ⚑"],
    ["INCORRECT", "Incorrect"],
    ["NO_ANSWER", "No Answer / Skip"],
  ];

  const outBtns = outcomes
    .map(
      ([code, lbl]) => `
      <button type="button" class="choice-btn outcome-btn ${code === "MEMORIZED" ? "memo-warn" : ""} ${ed.outcome === code ? "selected" : ""}"
              data-outcome="${code}">${esc(lbl)}</button>`
    )
    .join("");

  const scoreBtns = [1, 2, 3, 4, 5, 6]
    .map((n) => {
      const tone = n <= 2 ? "score-low" : n === 3 ? "score-mid" : n >= 5 ? "score-high" : "";
      return `
      <button type="button" class="choice-btn score-btn ${tone} ${ed.score === n ? "selected" : ""}"
              data-score="${n}" title="${esc(window.SCORE_LABELS[state.uiLang][n])}">
        ${esc(window.SCORE_LABELS[state.uiLang][n])}
      </button>`;
    })
    .join("");

  const kpRows = (q.knowledge_points || [])
    .map((k) => {
      const cur = (ed.kp_results.find((x) => x.kp_code === k.id) || { status: "hit" }).status;
      return `
        <div class="kp-row">
          <span><code dir="ltr">${esc(k.id)}</code> ${esc(k.text)}</span>
          <div class="kp-toggles">
            <button type="button" class="kp-btn ${cur === "hit" ? "active-hit" : ""}" data-kp="${esc(k.id)}" data-st="hit">Hit</button>
            <button type="button" class="kp-btn ${cur === "partial" ? "active-partial" : ""}" data-kp="${esc(k.id)}" data-st="partial">Partial</button>
            <button type="button" class="kp-btn ${cur === "missed" ? "active-missed" : ""}" data-kp="${esc(k.id)}" data-st="missed">Missed</button>
          </div>
        </div>`;
    })
    .join("");

  const dimSelect = (id, label, val) => `
    <div class="form-group" style="margin-bottom:8px;">
      <label class="form-label">${esc(label)}</label>
      <select class="select dim-sel" id="${id}" style="padding:6px 8px;font-size:12.5px;">
        <option value="">— Optional —</option>
        ${[1, 2, 3, 4, 5, 6].map((n) => `<option value="${n}" ${val === n ? "selected" : ""}>${esc(window.SCORE_LABELS[state.uiLang][n])}</option>`).join("")}
      </select>
    </div>`;

  return `
    <div class="panel">
      <div class="panel-header">
        <h3 class="panel-title">${esc(t("eval_title"))}</h3>
        <span style="font-size:11.5px;color:var(--text-secondary)" id="autosaveStatus">Ready</span>
      </div>

      <label class="form-label">${esc(t("outcome_lbl"))}</label>
      <div class="outcome-grid">${outBtns}</div>

      <label class="form-label" style="margin-top:8px;display:block;">${esc(t("score_lbl"))}</label>
      <div class="score-grid">${scoreBtns}</div>

      ${
        kpRows
          ? `<div style="margin-block:12px;">
              <label class="form-label">${esc(t("kp_title"))}</label>
              ${kpRows}
            </div>`
          : ""
      }

      <div class="grid-2" style="margin-top:10px;">
        <div class="form-group">
          <label class="form-label">${esc(t("memo_lbl"))}</label>
          <select class="select" id="memoFlagSel">
            <option value="none" ${ed.memorization_flag === "none" ? "selected" : ""}>None</option>
            <option value="suspected" ${ed.memorization_flag === "suspected" ? "selected" : ""}>Suspected Memorization</option>
            <option value="confirmed" ${ed.memorization_flag === "confirmed" ? "selected" : ""}>Confirmed (Failed Twist)</option>
          </select>
        </div>
        <div class="form-group">
          <label class="form-label">${state.uiLang === "ar" ? "التلميحات المستخدمة" : "Hints Used"}</label>
          <input type="number" min="0" max="10" class="input" id="hintsUsedInp" value="${ed.hints_used}" />
        </div>
      </div>

      <details style="margin-block-end:12px;">
        <summary style="cursor:pointer;font-size:12.5px;font-weight:700;color:var(--text-secondary);margin-bottom:8px;">
          + Optional Dimension Ratings (Communication isolated from Technical)
        </summary>
        <div class="grid-2">
          ${dimSelect("dimPractical", "Practical Understanding", ed.practical_rating)}
          ${dimSelect("dimProblem", "Problem-Solving", ed.problem_solving_rating)}
          ${dimSelect("dimDepth", "Depth of Knowledge", ed.depth_rating)}
          ${dimSelect("dimComm", "Communication (Separate!)", ed.communication_rating)}
        </div>
      </details>

      <div class="form-group">
        <label class="form-label">${esc(t("notes_lbl"))}</label>
        <textarea class="textarea" id="evalNotesBox" placeholder="${state.uiLang === "ar" ? "سجّل أمثلة المرشح، الأدوات التي ذكرها، أو سبب الاشتباه بالحفظ..." : "Record concrete evidence, commands mentioned, or failed twist details..."}">${esc(ed.notes)}</textarea>
      </div>

      <button class="btn btn-primary" style="width:100%;padding-block:11px;" id="submitEvalBtn">
        ✓ ${esc(t("btn_save_eval"))}
      </button>
    </div>
  `;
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
  const memoSel = document.getElementById("memoFlagSel");
  const hintsInp = document.getElementById("hintsUsedInp");
  const notesBox = document.getElementById("evalNotesBox");

  if (twistChk) ed.twist_asked = twistChk.checked;
  if (twistSel) ed.twist_passed = twistSel.value !== "" ? twistSel.value === "true" : null;
  if (memoSel) ed.memorization_flag = memoSel.value;
  if (hintsInp) ed.hints_used = Number(hintsInp.value || 0);
  if (notesBox) ed.notes = notesBox.value;
  if (document.getElementById("dimPractical")) ed.practical_rating = readOptInt("dimPractical");
  if (document.getElementById("dimProblem")) ed.problem_solving_rating = readOptInt("dimProblem");
  if (document.getElementById("dimDepth")) ed.depth_rating = readOptInt("dimDepth");
  if (document.getElementById("dimComm")) ed.communication_rating = readOptInt("dimComm");
}

function bindEvaluationHandlers() {
  if (!state.evalDraft) return;

  document.querySelectorAll(".outcome-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      syncDraftFromDom();
      state.evalDraft.outcome = btn.getAttribute("data-outcome");
      if (state.evalDraft.outcome === "MEMORIZED") {
        state.evalDraft.score = 2;
        state.evalDraft.memorization_flag = "suspected";
      } else if (state.evalDraft.outcome === "EXCEPTIONAL") {
        state.evalDraft.score = 6;
      } else if (state.evalDraft.outcome === "STRONG" && state.evalDraft.score < 5) {
        state.evalDraft.score = 5;
      } else if (state.evalDraft.outcome === "INCORRECT") {
        state.evalDraft.score = 1;
      }
      paintCockpit();
    });
  });

  document.querySelectorAll(".score-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      syncDraftFromDom();
      state.evalDraft.score = Number(btn.getAttribute("data-score"));
      paintCockpit();
    });
  });

  document.querySelectorAll(".kp-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      syncDraftFromDom();
      const code = btn.getAttribute("data-kp");
      const st = btn.getAttribute("data-st");
      const item = state.evalDraft.kp_results.find((x) => x.kp_code === code);
      if (item) item.status = st;
      paintCockpit();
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
          if (st) st.textContent = "Autosaved ✓";
        } catch (_) {}
      }, 650);
    });
  }

  const submitBtn = document.getElementById("submitEvalBtn");
  if (submitBtn) {
    submitBtn.addEventListener("click", submitCurrentEvaluation);
  }
}

async function submitCurrentEvaluation() {
  if (!state.evalDraft || !state.sessionDetail) return;
  const ed = state.evalDraft;
  const readOptInt = (id) => {
    const el = document.getElementById(id);
    return el && el.value ? Number(el.value) : null;
  };
  const twistChk = document.getElementById("twistAskedChk");
  const twistSel = document.getElementById("twistPassedSel");
  const memoSel = document.getElementById("memoFlagSel");
  const hintsInp = document.getElementById("hintsUsedInp");
  const notesBox = document.getElementById("evalNotesBox");

  ed.twist_asked = twistChk ? twistChk.checked : false;
  ed.twist_passed = twistSel && twistSel.value !== "" ? twistSel.value === "true" : null;
  if (memoSel) ed.memorization_flag = memoSel.value;
  if (ed.twist_asked && ed.twist_passed === false && ed.memorization_flag === "none") {
    ed.memorization_flag = "confirmed";
  }
  if (hintsInp) ed.hints_used = Number(hintsInp.value || 0);
  if (notesBox) ed.notes = notesBox.value;
  ed.practical_rating = readOptInt("dimPractical");
  ed.problem_solving_rating = readOptInt("dimProblem");
  ed.depth_rating = readOptInt("dimDepth");
  ed.communication_rating = readOptInt("dimComm");

  try {
    const updated = await api(
      `/api/sessions/${state.sessionDetail.session.id}/questions/${ed.sq_id}/evaluate`,
      {
        method: "POST",
        body: JSON.stringify(ed),
      }
    );
    state.sessionDetail = updated;
    paintCockpit();
    toast(state.uiLang === "ar" ? "تم حفظ التقييم وتحديث الاقتراحات" : "Evaluation saved & next questions updated");
  } catch (err) {
    toast(err.message);
  }
}

window.selectSessionQuestion = function (idx) {
  state.activeSqIndex = idx;
  paintCockpit();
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
    closeModal();
    paintCockpit();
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
  const nextQ =
    bank.find((q) => !askedIds.has(q.id) && q.level === targetLvl) ||
    bank.find((q) => !askedIds.has(q.id));
  if (nextQ) {
    await window.askQuestionById(nextQ.id, "manual");
  } else {
    toast(state.uiLang === "ar" ? "تم طرح كل أسئلة هذا الموضوع؛ يمكنك إضافة سؤال فوري" : "All bank questions in this topic were asked; add an Ad-Hoc question");
  }
};

window.closeCurrentTopic = async function (topicSlug) {
  if (!state.sessionDetail) return;
  const updated = await api(`/api/sessions/${state.sessionDetail.session.id}/topics/${topicSlug}`, {
    method: "PUT",
    body: JSON.stringify({ status: "closed" }),
  });
  state.sessionDetail = updated;
  paintCockpit();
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
  paintCockpit();
  toast("Incident progress updated");
};

/* Candidate Screen-Share Clean View */
window.openCandidateScreenShare = function () {
  if (!state.sessionDetail) return;
  const sq = state.sessionDetail.questions[state.activeSqIndex];
  if (!sq) return;
  state.candLang = state.qMode;
  renderCandidateOverlayContent();
  document.getElementById("candidateOverlay").classList.remove("hidden");
};

function renderCandidateOverlayContent() {
  const sq = state.sessionDetail && state.sessionDetail.questions[state.activeSqIndex];
  if (!sq) return;
  const q = sq.question;
  const showEn = state.candLang === "both" || state.candLang === "en";
  const showAr = state.candLang === "both" || state.candLang === "ar";

  let clues = "";
  if (q.scenario_steps && q.scenario_steps.length > 0) {
    const rev = Math.max(1, sq.revealed_steps || 1);
    clues = q.scenario_steps
      .slice(0, rev)
      .map(
        (st) => `
        <div class="candidate-prompt-card" style="font-size:18px;">
          <strong>${esc(showAr && !showEn ? st.title_ar : st.title_en)}</strong>
          <p>${formatCodeInline(showAr && !showEn ? st.clue_ar : st.clue_en)}</p>
        </div>`
      )
      .join("");
  }

  document.getElementById("candidateOverlayBody").innerHTML = `
    ${
      showEn
        ? `<div class="candidate-prompt-card" lang="en" dir="ltr">
            ${q.en.scenario ? `<div class="scenario-strip" style="font-size:16px;">${formatCodeInline(q.en.scenario)}</div>` : ""}
            <div>${formatCodeInline(q.en.question)}</div>
          </div>`
        : ""
    }
    ${
      showAr
        ? `<div class="candidate-prompt-card" lang="ar" dir="rtl">
            ${q.ar.scenario ? `<div class="scenario-strip" style="font-size:16px;">${formatCodeInline(q.ar.scenario)}</div>` : ""}
            <div>${formatCodeInline(q.ar.question)}</div>
          </div>`
        : ""
    }
    ${clues}
  `;
}

/* ==========================================================================
   MODALS: Manual Picker, Ad-Hoc, Business Domain (6 Stages + Payments), System Design, Wrap-Up
   ========================================================================== */
function openModal(title, html) {
  document.getElementById("modalTitle").textContent = title;
  document.getElementById("modalBody").innerHTML = html;
  document.getElementById("modalBackdrop").classList.remove("hidden");
}

window.closeCandidateScreenShare = function () {
  document.getElementById("candidateOverlay").classList.add("hidden");
};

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

  const topicOpts = state.topics
    .map((tp) => `<option value="${esc(tp.slug)}">${esc(state.uiLang === "ar" ? tp.name_ar : tp.name_en)}</option>`)
    .join("");

  openModal(
    state.uiLang === "ar" ? "اختيار سؤال يدوي من البنك" : "Manual Question Picker",
    `
    <div class="filter-bar">
      <input class="input" id="mpSearch" placeholder="Search ID, topic, keyword..." />
      <select class="select" id="mpTopic"><option value="">All Topics</option>${topicOpts}</select>
      <select class="select" id="mpLevel">
        <option value="">All Levels</option>
        <option value="1">L1</option><option value="2">L2</option><option value="3">L3</option><option value="4">L4</option><option value="5">L5</option>
      </select>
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
              <code dir="ltr">${esc(q.id)}</code>
              <span class="badge badge-level">L${q.level}</span>
              <span class="badge badge-topic">${esc(q.topic)}</span>
              ${asked.has(q.id) ? `<span class="badge badge-draft">Asked</span>` : ""}
            </div>
            <button class="btn btn-sm btn-primary" onclick="askQuestionById('${esc(q.id)}','manual')">Ask</button>
          </div>
          <div style="font-size:13px;">${esc(state.uiLang === "ar" ? q.ar.question : q.en.question)}</div>
        </div>`
      )
      .join("");
    document.getElementById("mpResults").innerHTML = rows || "<p>No matching questions.</p>";
  };

  ["mpSearch", "mpTopic", "mpLevel"].forEach((id) =>
    document.getElementById(id).addEventListener("input", renderList)
  );
  renderList();
};

window.openAdhocModal = async function () {
  await bootstrapReferenceData();
  const topicOpts = state.topics
    .map((tp) => `<option value="${esc(tp.slug)}" ${tp.slug === state.sessionDetail?.current_topic_slug ? "selected" : ""}>${esc(tp.name_en)}</option>`)
    .join("");
  openModal(
    state.uiLang === "ar" ? "إضافة سؤال فوري مخصص للجلسة" : "Ask Ad-Hoc Interviewer Question",
    `
    <div class="grid-2">
      <div class="form-group">
        <label class="form-label">Topic</label>
        <select class="select" id="adhocTopic">${topicOpts}</select>
      </div>
      <div class="form-group">
        <label class="form-label">Level (1–5)</label>
        <input type="number" min="1" max="5" value="3" class="input" id="adhocLevel" />
      </div>
    </div>
    <div class="form-group">
      <label class="form-label">Question (English)</label>
      <textarea class="textarea" id="adhocEn" placeholder="Type your spontaneous follow-up question..."></textarea>
    </div>
    <div class="form-group">
      <label class="form-label">السؤال (بالعربية — اختياري)</label>
      <textarea class="textarea" id="adhocAr" dir="rtl" placeholder="اكتب السؤال الفوري بالعربية..."></textarea>
    </div>
    <button class="btn btn-primary" id="adhocSubmitBtn">Log &amp; Ask Ad-Hoc Question</button>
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
      closeModal();
      paintCockpit();
    } catch (err) {
      toast(err.message);
    }
  });
};

/* Section 10: 6-Stage Business Domain + Payments Extension */
window.openDomainAssessmentModal = async function () {
  await bootstrapReferenceData();
  const sid = state.sessionDetail.session.id;
  const saved = await api(`/api/sessions/${sid}/business`);

  const domOpts = state.domains
    .map(
      (d) =>
        `<option value="${esc(d.slug)}" ${(saved.domain_slug || "payments") === d.slug ? "selected" : ""}>
          ${esc(state.uiLang === "ar" ? d.name_ar : d.name_en)}
        </option>`
    )
    .join("");

  openModal(
    state.uiLang === "ar" ? "تقييم فهم مجال العمل (6 مراحل + المدفوعات)" : "Business-Domain Assessment (6 Stages + Payments Extension)",
    `
    <div class="grid-2">
      <div class="form-group">
        <label class="form-label">Domain Template</label>
        <select class="select" id="bizDomainSel">${domOpts}</select>
      </div>
      <div class="form-group">
        <label class="form-label">Candidate's Real Project Name (<code>{project}</code>)</label>
        <input class="input" id="bizProjectInp" value="${esc(saved.project_name || "Core Wallet Engine")}" />
      </div>
      <div class="form-group">
        <label class="form-label">Main Business Entity (<code>{main_entity}</code>)</label>
        <input class="input" id="bizEntityInp" value="${esc(saved.main_entity || "Payment Transaction")}" />
      </div>
      <div class="form-group">
        <label class="form-label">Candidate's Claimed Role</label>
        <input class="input" id="bizRoleInp" value="${esc(saved.candidate_role || "Senior Backend Engineer")}" />
      </div>
    </div>
    <div id="bizStagesContainer"></div>
    <div class="form-group" style="margin-top:12px;">
      <label class="form-label">Domain Consistency &amp; 'I vs We' Verification Notes</label>
      <textarea class="textarea" id="bizNotesInp">${esc(saved.notes || "")}</textarea>
    </div>
    <button class="btn btn-primary" id="saveBizBtn">Save Business Domain Score</button>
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
        const prompts = (state.uiLang === "ar" ? st.prompts_ar : st.prompts_en)
          .map((p) => `<li>${esc(interp(p))}</li>`)
          .join("");
        const cur = stageScores[st.slug] || "";
        return `
          <div class="lang-box" style="margin-bottom:10px;">
            <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;">
              <strong>${esc(state.uiLang === "ar" ? st.title_ar : st.title_en)}</strong>
              <select class="select biz-stage-sel" data-slug="${esc(st.slug)}" style="width:auto;padding:4px 8px;">
                <option value="">— Score 1–6 —</option>
                ${[1, 2, 3, 4, 5, 6].map((n) => `<option value="${n}" ${Number(cur) === n ? "selected" : ""}>${esc(window.SCORE_LABELS[state.uiLang][n])}</option>`).join("")}
              </select>
            </div>
            <ul style="margin:6px 0 0;padding-inline-start:18px;font-size:13px;">${prompts}</ul>
          </div>`;
      })
      .join("");

    const extHtml =
      dom.extensions && dom.extensions.length
        ? `<h4 style="margin:14px 0 8px;color:var(--amber)">💳 Payments &amp; FinTech Deep-Dive Extension</h4>` +
          dom.extensions
            .map((ex) => {
              const cur = payScores[ex.code] || "";
              return `
                <div class="lang-box" style="margin-bottom:8px;border-inline-start:3px solid var(--amber);">
                  <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;">
                    <strong>${esc(state.uiLang === "ar" ? ex.title_ar : ex.title_en)}</strong>
                    <select class="select biz-pay-sel" data-code="${esc(ex.code)}" style="width:auto;padding:4px 8px;">
                      <option value="">— Score 1–6 —</option>
                      ${[1, 2, 3, 4, 5, 6].map((n) => `<option value="${n}" ${Number(cur) === n ? "selected" : ""}>${esc(window.SCORE_LABELS[state.uiLang][n])}</option>`).join("")}
                    </select>
                  </div>
                  <p style="margin:5px 0 0;font-size:13px;">${esc(state.uiLang === "ar" ? ex.probe_ar : ex.probe_en)}</p>
                </div>`;
            })
            .join("")
        : "";

    document.getElementById("bizStagesContainer").innerHTML = stagesHtml + extHtml;

    document.querySelectorAll(".biz-stage-sel").forEach((el) =>
      el.addEventListener("change", () => {
        if (el.value) stageScores[el.getAttribute("data-slug")] = Number(el.value);
      })
    );
    document.querySelectorAll(".biz-pay-sel").forEach((el) =>
      el.addEventListener("change", () => {
        if (el.value) payScores[el.getAttribute("data-code")] = Number(el.value);
      })
    );
  };

  ["bizDomainSel", "bizProjectInp", "bizEntityInp"].forEach((id) =>
    document.getElementById(id).addEventListener("input", renderStages)
  );
  renderStages();

  document.getElementById("saveBizBtn").addEventListener("click", async () => {
    try {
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
      paintCockpit();
      toast("Business Domain assessment saved ✓");
    } catch (err) {
      toast(err.message);
    }
  });
};

/* Section 11: 9-Dimension System Design & Leadership Rubric */
window.openSysDesignModal = async function () {
  const sid = state.sessionDetail.session.id;
  const saved = await api(`/api/sessions/${sid}/sysdesign`);
  const rScores = saved.rubric_scores || {};
  const lScores = saved.leadership_scores || {};

  const sdCriteria = [
    ["requirements", "1. Requirements & Constraints Clarification"],
    ["estimation", "2. Capacity & Scale Estimation"],
    ["high_level", "3. High-Level Architecture Decomposition"],
    ["data_model", "4. Data Model, Storage & Consistency Choice"],
    ["scaling", "5. Bottlenecks & Horizontal Scaling (10x Growth)"],
    ["failure_handling", "6. Failure Modes, Timeouts, Idempotency & DLQ"],
    ["tradeoffs", "7. Explicit Trade-Off Reasoning"],
    ["observability", "8. Metrics, Tracing, SLIs/SLOs & Alerting"],
    ["security", "9. AuthN/AuthZ, Secrets & Data Protection"],
  ];

  const leadCriteria = [
    ["tech_debt", "1. Pragmatic Technical Debt vs Deadline Trade-offs"],
    ["code_review", "2. Code Review Rigor & Mentoring Empathy"],
    ["conflict", "3. Resolving Senior Disagreements (ADR / Disagree & Commit)"],
    ["incident_cmd", "4. Production Incident Triage & Calm Mitigation"],
  ];

  const renderRows = (items, cls, store) =>
    items
      .map(
        ([k, lbl]) => `
        <div class="kp-row">
          <span>${esc(lbl)}</span>
          <select class="select ${cls}" data-key="${k}" style="width:auto;padding:4px 8px;">
            <option value="">— 1..6 —</option>
            ${[1, 2, 3, 4, 5, 6].map((n) => `<option value="${n}" ${Number(store[k]) === n ? "selected" : ""}>${esc(window.SCORE_LABELS[state.uiLang][n])}</option>`).join("")}
          </select>
        </div>`
      )
      .join("");

  openModal(
    state.uiLang === "ar" ? "تقييم تصميم الأنظمة والقيادة التقنية" : "System Design (9-Criteria Rubric) & Leadership Assessment",
    `
    <div class="form-group">
      <label class="form-label">System Design Scenario Title</label>
      <input class="input" id="sdTitleInp" value="${esc(saved.scenario_title || "Multi-AZ Wallet Ledger & Guaranteed Notification Service")}" />
    </div>
    <div class="grid-2">
      <div class="lang-box">
        <strong>🏗 System Design Rubric (1–6)</strong>
        ${renderRows(sdCriteria, "sd-rubric-sel", rScores)}
      </div>
      <div class="lang-box">
        <strong>🧭 Technical Leadership Rubric (1–6)</strong>
        ${renderRows(leadCriteria, "lead-rubric-sel", lScores)}
      </div>
    </div>
    <div class="form-group" style="margin-top:12px;">
      <label class="form-label">Architecture &amp; Leadership Evidence Notes</label>
      <textarea class="textarea" id="sdNotesInp">${esc(saved.notes || "")}</textarea>
    </div>
    <button class="btn btn-primary" id="saveSdBtn">Save System Design &amp; Leadership Scores</button>
    `
  );

  document.getElementById("saveSdBtn").addEventListener("click", async () => {
    const rub = {};
    const lead = {};
    document.querySelectorAll(".sd-rubric-sel").forEach((el) => {
      if (el.value) rub[el.getAttribute("data-key")] = Number(el.value);
    });
    document.querySelectorAll(".lead-rubric-sel").forEach((el) => {
      if (el.value) lead[el.getAttribute("data-key")] = Number(el.value);
    });
    try {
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
      paintCockpit();
      toast("System Design & Leadership scores saved ✓");
    } catch (err) {
      toast(err.message);
    }
  });
};

/* Wrap-Up Modal: Feeling Score (1-10) + Final Recommendation + Mandatory Rationale */
window.openWrapupModal = function () {
  const s = state.sessionDetail.session;
  const sc = state.sessionDetail.live_scores;
  openModal(
    state.uiLang === "ar" ? "إنهاء المقابلة والقرار النهائي" : "Interview Wrap-Up, Feeling Score & Final Decision",
    `
    <div class="alert-banner">
      <strong>Rule-Based Evidence Level:</strong> ${esc(sc.recommended_role_level)} —
      ${esc(state.uiLang === "ar" ? sc.recommended_role_evidence_ar : sc.recommended_role_evidence_en)}
    </div>
    <div class="grid-2">
      <div class="form-group">
        <label class="form-label">Interviewer Feeling Score (1–10 · Stored separately, NEVER used in math)</label>
        <input type="number" min="1" max="10" class="input" id="wrapFeelingInp" value="${s.feeling_score || 7}" />
      </div>
      <div class="form-group">
        <label class="form-label">Final Recommendation</label>
        <select class="select" id="wrapRecSel">
          <option value="STRONG_HIRE" ${s.final_recommendation === "STRONG_HIRE" ? "selected" : ""}>Strong Hire</option>
          <option value="HIRE" ${s.final_recommendation === "HIRE" || !s.final_recommendation ? "selected" : ""}>Hire</option>
          <option value="MAYBE" ${s.final_recommendation === "MAYBE" ? "selected" : ""}>Maybe / Additional Interview</option>
          <option value="NO_HIRE" ${s.final_recommendation === "NO_HIRE" ? "selected" : ""}>No Hire</option>
        </select>
      </div>
    </div>
    <div class="form-group">
      <label class="form-label">Written Rationale (Mandatory — link decision to recorded evidence)</label>
      <textarea class="textarea" id="wrapRationaleInp" placeholder="Summarize why you chose this recommendation based on ceiling levels, twist probes, and production judgment...">${esc(s.final_rationale || "")}</textarea>
    </div>
    <button class="btn btn-success" id="finalizeInterviewBtn">Complete Interview &amp; Open Evidence Report</button>
    `
  );

  document.getElementById("finalizeInterviewBtn").addEventListener("click", async () => {
    try {
      const sid = s.id;
      await api(`/api/sessions/${sid}/wrapup`, {
        method: "PUT",
        body: JSON.stringify({
          feeling_score: Number(document.getElementById("wrapFeelingInp").value || 7),
          final_recommendation: document.getElementById("wrapRecSel").value,
          final_rationale: document.getElementById("wrapRationaleInp").value,
          elapsed_sec: state.sessionDetail.session.elapsed_sec,
          status: "completed",
        }),
      });
      closeModal();
      clearInterval(state.timerHandle);
      navigate("reports", { sessionId: sid });
    } catch (err) {
      toast(err.message);
    }
  });
};

/* ==========================================================================
   4. QUESTION BANK MANAGEMENT (CRUD, Side-by-Side EN/AR, Versioning, Review, Import/Export)
   ========================================================================== */
async function renderQuestionBank(initialFilter = {}) {
  await bootstrapReferenceData();
  const box = document.getElementById("viewContainer");

  const topicOpts = state.topics
    .map(
      (tp) =>
        `<option value="${esc(tp.slug)}" ${initialFilter.topic === tp.slug ? "selected" : ""}>
          ${esc(state.uiLang === "ar" ? tp.name_ar : tp.name_en)} (${tp.question_count})
        </option>`
    )
    .join("");

  box.innerHTML = `
    <div class="panel">
      <div class="panel-header">
        <h2 class="panel-title">${esc(t("nav_bank"))}</h2>
        <div style="display:flex;flex-wrap:wrap;gap:8px;">
          <button class="btn btn-sm ${state.qbShowAnswers ? "btn-success" : ""}" id="qbToggleAllAnswersBtn">
            ${state.qbShowAnswers
              ? (state.uiLang === "ar" ? "🙈 إخفاء كل الإجابات" : "🙈 Hide All Answers")
              : (state.uiLang === "ar" ? "👁 إظهار كل الإجابات" : "👁 Show All Answers")}
          </button>
          <button class="btn btn-sm btn-primary" onclick="openQuestionEditorModal(null)">${esc(t("btn_add_question"))}</button>
          <button class="btn btn-sm" onclick="openImportBankModal()">📥 ${esc(t("btn_import"))}</button>
          <a class="btn btn-sm" href="/api/questions/export?format=yaml" download>📤 YAML</a>
          <a class="btn btn-sm" href="/api/questions/export?format=json" download>📤 JSON</a>
          <a class="btn btn-sm" href="/api/questions/export?format=csv" download>📤 CSV</a>
          <button class="btn btn-sm" onclick="runLiveBankValidation()">✓ ${esc(t("btn_validate"))}</button>
        </div>
      </div>

      <div class="filter-bar">
        <input class="input" id="qbSearch" placeholder="Search ID, question text, concept..." />
        <select class="select" id="qbTopic"><option value="">All Topics</option>${topicOpts}</select>
        <select class="select" id="qbLevel">
          <option value="">All Levels</option>
          <option value="1">Level 1 (Basic)</option>
          <option value="2">Level 2 (Practical)</option>
          <option value="3">Level 3 (Advanced)</option>
          <option value="4">Level 4 (Production)</option>
          <option value="5">Level 5 (Architect/Lead)</option>
        </select>
        <select class="select" id="qbStatus">
          <option value="">All Review States</option>
          <option value="draft">Draft</option>
          <option value="reviewed">Reviewed</option>
          <option value="needs_ver">Needs Verification</option>
          <option value="ar_rev">Arabic Needs Review</option>
        </select>
      </div>

      <div id="qbValidationBanner"></div>
      <div id="qbTableWrap"></div>
    </div>
  `;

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
    if (st === "ar_rev") params.set("ar_needs_review", "true");

    const ar = state.uiLang === "ar";
    const list = await api(`/api/questions?${params.toString()}`);
    const rows = list
      .map((q) => {
        const kpsHtml = (q.knowledge_points || [])
          .map((k) => `<li><code dir="ltr">${esc(k.id)}</code> — ${formatCodeInline(k.text)}</li>`)
          .join("");
        const critHtml = (q.evaluation_criteria || [])
          .map((c) => `<li>${formatCodeInline(c)}</li>`)
          .join("");
        const hintsArr = (ar ? q.hints?.ar : q.hints?.en) || q.hints?.en || [];
        const hintsHtml = hintsArr.map((h) => `<li>${formatCodeInline(h)}</li>`).join("");
        const weakHtml = (q.weak_indicators || []).map((w) => `<li>${formatCodeInline(w)}</li>`).join("");
        const twistTxt = ar && q.twist_probe?.ar ? q.twist_probe.ar : q.twist_probe?.en || "";

        return `
        <tr>
          <td><code dir="ltr">${esc(q.id)}</code><div style="font-size:11px;color:var(--text-muted)">v${q.version_num || 1}</div></td>
          <td><span class="badge badge-topic">${esc(q.topic)}</span><div style="font-size:11.5px;color:var(--text-secondary)">${esc(q.subtopic)}</div></td>
          <td><span class="badge badge-level">L${q.level}</span> <span class="badge badge-medium">${esc(q.type)}</span></td>
          <td style="min-width:340px;max-width:540px;">
            <div lang="en" dir="ltr" style="font-size:13px;font-weight:500;">${formatCodeInline(q.en.question)}</div>
            <div lang="ar" dir="rtl" style="font-size:13px;color:var(--text-secondary);margin-top:4px;">${formatCodeInline(q.ar.question)}</div>
            <details class="qb-answer-inline" ${state.qbShowAnswers ? "open" : ""}>
              <summary>${ar ? "✅ عرض الإجابة الصحيحة والـ Twist والتلميحات" : "✅ View Expected Answer, Twist Key & Hints"}</summary>
              <div class="qb-answer-body">
                <div>
                  <strong style="color:var(--emerald)">${ar ? "الإجابة الصحيحة المتوقعة:" : "Expected Correct Answer:"}</strong>
                  <ul>${kpsHtml}</ul>
                </div>
                ${
                  twistTxt
                    ? `<div><strong style="color:var(--amber)">⚡ Twist:</strong> ${formatCodeInline(twistTxt)}</div>`
                    : ""
                }
                ${
                  critHtml
                    ? `<div><strong style="color:var(--amber)">${ar ? "إجابة الـ Twist ومعيار الاجتياز:" : "Twist Answer & Passing Criteria:"}</strong><ul>${critHtml}</ul></div>`
                    : ""
                }
                ${
                  hintsHtml
                    ? `<div><strong style="color:var(--accent)">💡 ${ar ? "تلميحات المحاور:" : "Interviewer Hints:"}</strong><ul>${hintsHtml}</ul></div>`
                    : ""
                }
                ${
                  weakHtml
                    ? `<div><strong style="color:var(--rose)">⚑ ${ar ? "علامات الحفظ والإنذار:" : "Red Flags:"}</strong><ul>${weakHtml}</ul></div>`
                    : ""
                }
              </div>
            </details>
          </td>
          <td>
            <span class="badge ${q.status === "reviewed" ? "badge-reviewed" : "badge-draft"}">${esc(q.status)}</span>
            ${q.needs_verification ? `<span class="badge badge-low">needs_verification</span>` : ""}
          </td>
          <td>
            <div style="display:flex;gap:5px;flex-wrap:wrap;">
              <button class="btn btn-sm btn-primary" onclick="openQuestionGuideModal('${esc(q.id)}')" title="Open full Answer Key, Hints &amp; Interaction Playbook">
                ${ar ? "💡 الدليل" : "💡 Guide"}
              </button>
              ${
                q.status !== "reviewed"
                  ? `<button class="btn btn-sm btn-success" onclick="markReviewed('${esc(q.id)}')" title="One-click Mark Reviewed">✓ Review</button>`
                  : ""
              }
              <button class="btn btn-sm" onclick="openQuestionEditorModal('${esc(q.id)}')">Edit</button>
              <button class="btn btn-sm btn-danger" onclick="retireQuestionById('${esc(q.id)}')">Retire</button>
            </div>
          </td>
        </tr>`;
      })
      .join("");

    document.getElementById("qbTableWrap").innerHTML = `
      <div style="margin-bottom:8px;font-size:12.5px;color:var(--text-secondary)">${state.uiLang === "ar" ? `عرض ${list.length} سؤال` : `Showing ${list.length} question(s)`}</div>
      <div class="table-scroll">
        <table class="data-table">
          <thead><tr><th>ID / Ver</th><th>Topic</th><th>Lvl / Type</th><th>EN + AR Question</th><th>Status</th><th>Actions</th></tr></thead>
          <tbody>${rows}</tbody>
        </table>
      </div>`;
  };

  window.reloadQuestionBankTable = loadList;
  document.getElementById("qbToggleAllAnswersBtn").addEventListener("click", () => {
    state.qbShowAnswers = !state.qbShowAnswers;
    const btn = document.getElementById("qbToggleAllAnswersBtn");
    btn.classList.toggle("btn-success", state.qbShowAnswers);
    btn.textContent = state.qbShowAnswers
      ? state.uiLang === "ar"
        ? "🙈 إخفاء كل الإجابات"
        : "🙈 Hide All Answers"
      : state.uiLang === "ar"
        ? "👁 إظهار كل الإجابات"
        : "👁 Show All Answers";
    document.querySelectorAll(".qb-answer-inline").forEach((d) => {
      d.open = state.qbShowAnswers;
    });
  });
  ["qbSearch", "qbTopic", "qbLevel", "qbStatus"].forEach((id) =>
    document.getElementById(id).addEventListener("input", loadList)
  );
  loadList();
}

window.openQuestionGuideModal = async function (id) {
  const q = await api(`/api/questions/${encodeURIComponent(id)}`);
  const ar = state.uiLang === "ar";
  const kps = (q.knowledge_points || [])
    .map((k) => `<li><code dir="ltr">${esc(k.id)}</code> — ${formatCodeInline(k.text)}</li>`)
    .join("");
  const crit = (q.evaluation_criteria || []).map((c) => `<li>${formatCodeInline(c)}</li>`).join("");
  const strong = (q.strong_indicators || []).map((x) => `<li>${formatCodeInline(x)}</li>`).join("");
  const weak = (q.weak_indicators || [])
    .concat((q.misconceptions || []).map((m) => `Misconception: ${m}`))
    .map((x) => `<li>${formatCodeInline(x)}</li>`)
    .join("");
  const hints = ((ar ? q.hints?.ar : q.hints?.en) || q.hints?.en || [])
    .map((h, i) => `<div class="hint-row"><div><strong>#${i + 1}:</strong> ${formatCodeInline(h)}</div></div>`)
    .join("");
  const steps = getInteractionPlaybook(q.type, ar)
    .map((s) => `<div class="playbook-step"><strong>${esc(s.title)}</strong><div>${esc(s.body)}</div></div>`)
    .join("");

  openModal(
    `${q.id} — ${ar ? "دليل المحاور والإجابة الصحيحة والتلميحات" : "Interviewer Guide, Answer Key & Hints"}`,
    `
    <div class="bilingual-grid" style="margin-bottom:14px;">
      <div class="lang-box" lang="en" dir="ltr">
        <span class="lang-tag">English (LTR)</span>
        <p style="margin:0;font-weight:600;">${formatCodeInline(q.en.question)}</p>
      </div>
      <div class="lang-box" lang="ar" dir="rtl">
        <span class="lang-tag">العربية (RTL)</span>
        <p style="margin:0;font-weight:600;">${formatCodeInline(q.ar.question)}</p>
      </div>
    </div>

    <div class="answer-key-box">
      <strong style="color:var(--emerald)">✅ ${ar ? "مفتاح الإجابة الصحيحة المتوقعة وإجابة الـ Twist" : "Expected Correct Answer & Twist Key"}</strong>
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
      <strong style="color:var(--accent)">💡 ${ar ? "التلميحات التوجيهية وكيف تتفاعل مع المرشح" : "Coaching Hints & How to Interact"}</strong>
      ${hints}
      <div class="playbook-steps">${steps}</div>
    </div>
    `
  );
};

window.markReviewed = async function (id) {
  await api(`/api/questions/${encodeURIComponent(id)}/review`, { method: "POST" });
  toast(`${id} marked as reviewed ✓`);
  if (window.reloadQuestionBankTable) window.reloadQuestionBankTable();
};

window.retireQuestionById = async function (id) {
  await api(`/api/questions/${encodeURIComponent(id)}`, { method: "DELETE" });
  toast(`${id} soft-retired (past session snapshots preserved)`);
  if (window.reloadQuestionBankTable) window.reloadQuestionBankTable();
};

window.runLiveBankValidation = async function () {
  const rep = await api("/api/questions/validate");
  const el = document.getElementById("qbValidationBanner");
  el.innerHTML = `
    <div class="alert-banner" style="border-inline-start-color:${rep.valid ? "var(--emerald)" : "var(--rose)"}">
      <strong>Validator Result:</strong> ${rep.valid ? "✓ VALID (0 errors)" : `✕ ${rep.errors.length} error(s)`}
      across ${rep.question_count} active questions · ${rep.warnings.length} progression/duplicate warning(s).
      ${rep.errors.length ? `<ul>${rep.errors.map((e) => `<li>${esc(e)}</li>`).join("")}</ul>` : ""}
    </div>`;
};

window.openQuestionEditorModal = async function (questionId) {
  await bootstrapReferenceData();
  let q = {
    id: "JAVA-NEW-L2-01",
    topic: "java-core",
    subtopic: "concurrency",
    level: 2,
    type: "scenario",
    roles: ["backend", "senior", "lead", "architect"],
    status: "draft",
    needs_verification: false,
    ar_needs_review: false,
    source: "custom",
    en: { question: "", scenario: "" },
    ar: { question: "", scenario: "" },
    knowledge_points: [{ id: "kp-mechanism", text: "" }],
    strong_indicators: [""],
    weak_indicators: [""],
    misconceptions: [],
    twist_probe: { en: "", ar: "" },
    hints: { en: [], ar: [] },
    links: { easier: [], harder: [], followups: [], alternative: [] },
    evaluation_criteria: [],
  };
  if (questionId) {
    q = await api(`/api/questions/${encodeURIComponent(questionId)}`);
  }

  const topicOpts = state.topics
    .map((tp) => `<option value="${esc(tp.slug)}" ${tp.slug === q.topic ? "selected" : ""}>${esc(tp.slug)}</option>`)
    .join("");

  openModal(
    questionId ? `Edit Question ${q.id} (Creates Immutable New Version)` : "Author New Bilingual Question",
    `
    <div class="grid-2">
      <div class="form-group">
        <label class="form-label">Question ID (Stable)</label>
        <input class="input" id="qeId" value="${esc(q.id)}" ${questionId ? "readonly" : ""} />
      </div>
      <div class="grid-2">
        <div class="form-group">
          <label class="form-label">Topic</label>
          <select class="select" id="qeTopic">${topicOpts}</select>
        </div>
        <div class="form-group">
          <label class="form-label">Subtopic Slug</label>
          <input class="input" id="qeSubtopic" value="${esc(q.subtopic)}" />
        </div>
      </div>
      <div class="grid-2">
        <div class="form-group">
          <label class="form-label">Level (1–5)</label>
          <input type="number" min="1" max="5" class="input" id="qeLevel" value="${q.level}" />
        </div>
        <div class="form-group">
          <label class="form-label">Question Type</label>
          <select class="select" id="qeType">
            ${["scenario", "troubleshooting", "code-reading", "trade-off", "failure-mode", "teach-back", "experience", "staged-incident"]
              .map((tp) => `<option value="${tp}" ${q.type === tp ? "selected" : ""}>${tp}</option>`)
              .join("")}
          </select>
        </div>
      </div>
      <div class="grid-2">
        <div class="form-group">
          <label class="form-label">Easier Links (comma IDs)</label>
          <input class="input" id="qeEasier" value="${esc((q.links?.easier || []).join(", "))}" />
        </div>
        <div class="form-group">
          <label class="form-label">Harder Links (comma IDs)</label>
          <input class="input" id="qeHarder" value="${esc((q.links?.harder || []).join(", "))}" />
        </div>
      </div>
    </div>

    <!-- Side by Side EN & AR Authoring -->
    <div class="grid-2">
      <div class="lang-box" lang="en" dir="ltr">
        <span class="lang-tag">English Version (LTR)</span>
        <div class="form-group">
          <label class="form-label">Scenario Context (EN)</label>
          <input class="input" id="qeEnScen" value="${esc(q.en.scenario)}" />
        </div>
        <div class="form-group">
          <label class="form-label">Situation Question (EN — No 'What is X' on L2+)</label>
          <textarea class="textarea" id="qeEnQ">${esc(q.en.question)}</textarea>
        </div>
        <div class="form-group">
          <label class="form-label">Twist Probe (EN — Mandatory L2+)</label>
          <textarea class="textarea" id="qeEnTwist">${esc(q.twist_probe?.en || "")}</textarea>
        </div>
      </div>

      <div class="lang-box" lang="ar" dir="rtl">
        <span class="lang-tag">النسخة العربية (RTL)</span>
        <div class="form-group">
          <label class="form-label">السيناريو (عربي)</label>
          <input class="input" id="qeArScen" value="${esc(q.ar.scenario)}" />
        </div>
        <div class="form-group">
          <label class="form-label">نص السؤال الموقفي (عربي)</label>
          <textarea class="textarea" id="qeArQ">${esc(q.ar.question)}</textarea>
        </div>
        <div class="form-group">
          <label class="form-label">سؤال الالتفاف Twist (عربي — إلزامي لمستوى 2+)</label>
          <textarea class="textarea" id="qeArTwist">${esc(q.twist_probe?.ar || "")}</textarea>
        </div>
      </div>
    </div>

    <div class="form-group" style="margin-top:12px;">
      <label class="form-label">Knowledge Points (One per line: <code>kp-id: description</code>)</label>
      <textarea class="textarea" id="qeKps">${esc((q.knowledge_points || []).map((k) => `${k.id}: ${k.text}`).join("\n"))}</textarea>
    </div>

    <div class="grid-2">
      <div class="form-group">
        <label class="form-label">Strong Understanding Indicators (One per line)</label>
        <textarea class="textarea" id="qeStrong">${esc((q.strong_indicators || []).join("\n"))}</textarea>
      </div>
      <div class="form-group">
        <label class="form-label">Weak / Memorization Red Flags (One per line)</label>
        <textarea class="textarea" id="qeWeak">${esc((q.weak_indicators || []).join("\n"))}</textarea>
      </div>
    </div>

    <div class="grid-2">
      <div class="form-group">
        <label class="form-label">Interviewer Coaching Hints (EN — One per line)</label>
        <textarea class="textarea" id="qeHintsEn">${esc((q.hints?.en || []).join("\n"))}</textarea>
      </div>
      <div class="form-group">
        <label class="form-label">تلميحات المحاور للمرشح (AR — سطر لكل تلميح)</label>
        <textarea class="textarea" id="qeHintsAr" dir="rtl">${esc((q.hints?.ar || []).join("\n"))}</textarea>
      </div>
    </div>

    <div class="form-group">
      <label class="form-label">Expected Twist Answer &amp; Evaluation Criteria (One per line)</label>
      <textarea class="textarea" id="qeCriteria">${esc((q.evaluation_criteria || []).join("\n"))}</textarea>
    </div>

    <div style="display:flex;gap:16px;margin-bottom:14px;">
      <label><input type="checkbox" id="qeNeedsVer" ${q.needs_verification ? "checked" : ""}/> Needs Fact Verification</label>
      <label><input type="checkbox" id="qeArRev" ${q.ar_needs_review ? "checked" : ""}/> Arabic Needs Review</label>
    </div>

    <button class="btn btn-primary" id="qeSaveBtn">Validate &amp; Save Question Version</button>
    `
  );

  document.getElementById("qeSaveBtn").addEventListener("click", async () => {
    const lines = (id) =>
      document
        .getElementById(id)
        .value.split("\n")
        .map((s) => s.trim())
        .filter(Boolean);
    const commas = (id) =>
      document
        .getElementById(id)
        .value.split(",")
        .map((s) => s.trim())
        .filter(Boolean);

    const kps = lines("qeKps").map((line, i) => {
      const idx = line.indexOf(":");
      if (idx > 0) {
        return { id: line.slice(0, idx).trim(), text: line.slice(idx + 1).trim() };
      }
      return { id: `kp-${i + 1}`, text: line };
    });

    const payload = Object.assign({}, q, {
      id: document.getElementById("qeId").value.trim(),
      topic: document.getElementById("qeTopic").value,
      subtopic: document.getElementById("qeSubtopic").value.trim(),
      level: Number(document.getElementById("qeLevel").value || 2),
      type: document.getElementById("qeType").value,
      needs_verification: document.getElementById("qeNeedsVer").checked,
      ar_needs_review: document.getElementById("qeArRev").checked,
      en: {
        scenario: document.getElementById("qeEnScen").value.trim(),
        question: document.getElementById("qeEnQ").value.trim(),
      },
      ar: {
        scenario: document.getElementById("qeArScen").value.trim(),
        question: document.getElementById("qeArQ").value.trim(),
      },
      twist_probe: {
        en: document.getElementById("qeEnTwist").value.trim(),
        ar: document.getElementById("qeArTwist").value.trim(),
      },
      knowledge_points: kps,
      strong_indicators: lines("qeStrong"),
      weak_indicators: lines("qeWeak"),
      hints: {
        en: lines("qeHintsEn"),
        ar: lines("qeHintsAr"),
      },
      evaluation_criteria: lines("qeCriteria"),
      links: {
        easier: commas("qeEasier"),
        harder: commas("qeHarder"),
        followups: q.links?.followups || [],
        alternative: q.links?.alternative || [],
      },
    });

    try {
      if (questionId) {
        await api(`/api/questions/${encodeURIComponent(questionId)}`, {
          method: "PUT",
          body: JSON.stringify(payload),
        });
      } else {
        await api("/api/questions", { method: "POST", body: JSON.stringify(payload) });
      }
      closeModal();
      toast("Question validated & saved ✓");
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
    <div class="form-group">
      <label class="form-label">Format</label>
      <select class="select" id="impFmt">
        <option value="yaml">YAML</option>
        <option value="json">JSON</option>
        <option value="csv">CSV</option>
      </select>
    </div>
    <div class="form-group">
      <label class="form-label">Paste Bank Content (Validated by Graph &amp; Schema Validator)</label>
      <textarea class="textarea" id="impContent" style="min-height:220px;font-family:monospace;"></textarea>
    </div>
    <button class="btn btn-primary" id="impRunBtn">Validate &amp; Import</button>
    `
  );
  document.getElementById("impRunBtn").addEventListener("click", async () => {
    try {
      const res = await api("/api/questions/import", {
        method: "POST",
        body: JSON.stringify({
          format: document.getElementById("impFmt").value,
          content: document.getElementById("impContent").value,
        }),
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
   5. TOPICS & CATEGORIES SCREEN
   ========================================================================== */
async function renderTopicsScreen() {
  await bootstrapReferenceData();
  const box = document.getElementById("viewContainer");

  const cards = state.topics
    .map((tp) => {
      const subs = tp.subtopics
        .map(
          (st) =>
            `<span class="badge badge-medium" style="margin:3px;">${esc(state.uiLang === "ar" ? st.name_ar : st.name_en)} (${st.question_count})</span>`
        )
        .join("");
      return `
        <div class="panel">
          <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:8px;">
            <strong>${esc(state.uiLang === "ar" ? tp.name_ar : tp.name_en)}</strong>
            <span class="badge badge-level">${tp.question_count} Questions</span>
          </div>
          <div style="font-size:12px;color:var(--text-muted);margin-bottom:10px;">
            Slug: <code dir="ltr">${esc(tp.slug)}</code> · Category: ${esc(tp.category)} ${tp.is_optional ? "· Optional Module" : ""}
          </div>
          <div style="margin-bottom:12px;">${subs}</div>
          <button class="btn btn-sm btn-ghost" onclick="navigate('bank', {topic:'${esc(tp.slug)}'})">
            ${state.uiLang === "ar" ? "عرض أسئلة الموضوع ←" : "Browse Questions →"}
          </button>
        </div>`;
    })
    .join("");

  box.innerHTML = `
    <div class="panel" style="margin-bottom:20px;">
      <div class="panel-header">
        <h2 class="panel-title">${state.uiLang === "ar" ? "إضافة موضوع مخصص جديد" : "Add Custom Topic & Subtopic"}</h2>
      </div>
      <div class="filter-bar">
        <input class="input" id="ntSlug" placeholder="slug (e.g. graphql)" />
        <input class="input" id="ntEn" placeholder="English Name" />
        <input class="input" id="ntAr" dir="rtl" placeholder="الاسم بالعربية" />
        <button class="btn btn-primary" id="ntAddBtn" style="flex:0 0 auto;">+ Add Topic</button>
      </div>
    </div>
    <div class="grid-2">${cards}</div>
  `;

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
      renderTopicsScreen();
    } catch (err) {
      toast(err.message);
    }
  });
}

/* ==========================================================================
   6. CANDIDATE HISTORY & PRIVACY GUARDRAIL DELETE
   ========================================================================== */
async function renderCandidatesScreen() {
  const candidates = await api("/api/candidates");
  const box = document.getElementById("viewContainer");

  const rows = candidates
    .map(
      (c) => `
      <tr>
        <td><strong>${esc(c.display_name)}</strong></td>
        <td><span class="badge badge-level">${esc(c.target_role)}</span></td>
        <td>${c.years_experience ?? "—"}</td>
        <td><code dir="ltr">${esc(c.reference_code || "—")}</code></td>
        <td>${c.session_count}</td>
        <td>${esc(c.created_at)}</td>
        <td>
          <button class="btn btn-sm btn-danger" onclick="deleteCandidateCascade('${esc(c.id)}')">
            Delete Candidate &amp; Data
          </button>
        </td>
      </tr>`
    )
    .join("");

  box.innerHTML = `
    <div class="panel">
      <div class="panel-header">
        <h2 class="panel-title">${esc(t("nav_candidates"))}</h2>
        <span style="font-size:12.5px;color:var(--text-secondary)">Fairness Guardrail: Zero demographic attributes collected · Full right-to-erasure supported</span>
      </div>
      ${
        candidates.length === 0
          ? "<p style='color:var(--text-secondary)'>No candidates recorded yet.</p>"
          : `<table class="data-table">
              <thead><tr><th>Name / Alias</th><th>Target Role</th><th>Years Exp</th><th>Ref</th><th>Sessions</th><th>Created</th><th>Privacy</th></tr></thead>
              <tbody>${rows}</tbody>
            </table>`
      }
    </div>`;
}

window.deleteCandidateCascade = async function (id) {
  await api(`/api/candidates/${encodeURIComponent(id)}`, { method: "DELETE" });
  if (state.sessionDetail && state.sessionDetail.session.candidate_id === id) {
    state.activeSessionId = null;
    state.sessionDetail = null;
    localStorage.removeItem("iq_active_session");
  }
  toast("Candidate and all associated sessions permanently deleted ✓");
  renderCandidatesScreen();
};

/* ==========================================================================
   7. INTERVIEW REPORTS & BILINGUAL EXPORTS (MD / HTML-PDF / JSON / CSV)
   ========================================================================== */
async function renderReportsScreen(selectedSessionId) {
  const sessions = await api("/api/sessions");
  const box = document.getElementById("viewContainer");

  if (sessions.length === 0) {
    box.innerHTML = `<div class="panel"><p>${esc(t("no_sessions"))}</p></div>`;
    return;
  }

  const targetId = selectedSessionId || state.activeSessionId || sessions[0].id;
  const rep = await api(`/api/sessions/${targetId}/report`);
  const sc = rep.scores;

  const sessionOpts = sessions
    .map(
      (s) =>
        `<option value="${esc(s.id)}" ${s.id === targetId ? "selected" : ""}>
          ${esc(s.candidate_name)} — ${esc(s.target_role.toUpperCase())} (${esc(s.started_at)})
        </option>`
    )
    .join("");

  const fmt = (v) =>
    v !== null && v !== undefined
      ? `<span class="ltr-num">${Number(v).toFixed(2)} / 6.00</span>`
      : "—";
  const ar = state.uiLang === "ar";
  const divNotice = ar ? sc.feeling_divergence_notice_ar : sc.feeling_divergence_notice_en;
  const alignNotice = ar ? sc.recommendation_alignment_notice_ar : sc.recommendation_alignment_notice_en;

  const topicRows = sc.topic_summaries
    .map((tp) => {
      const pct = tp.mean_score !== null && tp.mean_score !== undefined ? Math.min(100, Math.round((tp.mean_score / 6) * 100)) : 0;
      return `
      <tr>
        <td>
          <strong>${esc(ar ? tp.topic_name_ar : tp.topic_name_en)}</strong>
          ${tp.answer_count > 0 ? `<div class="meter-track"><div class="meter-fill" style="width:${pct}%"></div></div>` : ""}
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
              `<li><code dir="ltr">${esc(e.question_id)}</code> (L${e.level}, Score ${e.score}/6): ${esc(ar ? e.summary_ar : e.summary_en)} ${e.notes ? `— <em>${esc(e.notes)}</em>` : ""}</li>`
          )
          .join("");

  box.innerHTML = `
    <div class="panel" style="margin-bottom:18px;">
      <div class="panel-header">
        <div style="display:flex;align-items:center;gap:12px;flex-wrap:wrap;">
          <h2 class="panel-title">${esc(t("nav_reports"))}</h2>
          <select class="select" id="repSessionSel" style="width:auto;min-width:280px;">${sessionOpts}</select>
        </div>
        <div style="display:flex;flex-wrap:wrap;gap:8px;">
          <a class="btn btn-sm btn-primary" href="/api/sessions/${esc(targetId)}/export?format=html&lang=en" target="_blank">🖨 HTML/PDF (EN)</a>
          <a class="btn btn-sm btn-primary" href="/api/sessions/${esc(targetId)}/export?format=html&lang=ar" target="_blank">🖨 HTML/PDF (عربي)</a>
          <a class="btn btn-sm" href="/api/sessions/${esc(targetId)}/export?format=md&lang=en" download>⬇ MD (EN)</a>
          <a class="btn btn-sm" href="/api/sessions/${esc(targetId)}/export?format=md&lang=ar" download>⬇ MD (عربي)</a>
          <a class="btn btn-sm" href="/api/sessions/${esc(targetId)}/export?format=json&lang=en" download>⬇ JSON</a>
          <a class="btn btn-sm" href="/api/sessions/${esc(targetId)}/export?format=csv&lang=en" download>⬇ CSV</a>
        </div>
      </div>

      ${divNotice ? `<div class="alert-banner">⚠ ${esc(divNotice)}</div>` : ""}
      ${alignNotice ? `<div class="alert-banner">ℹ ${esc(alignNotice)}</div>` : ""}

      <div class="stats-grid">
        <div class="stat-card">
          <div class="stat-label">${ar ? "المعدل التقني العام" : "Technical Overall"}</div>
          <div class="stat-value">${fmt(sc.technical_overall)}</div>
          <div class="stat-sub">${ar ? "المواضيع التقنية الموزونة فقط" : "Weighted technical topics only"}</div>
        </div>
        <div class="stat-card">
          <div class="stat-label">${ar ? "فهم مجال العمل" : "Business Domain"}</div>
          <div class="stat-value">${fmt(sc.business_understanding)}</div>
          <div class="stat-sub">${ar ? "مستوى الثقة" : "Confidence"}: ${esc(sc.business_confidence)}</div>
        </div>
        <div class="stat-card">
          <div class="stat-label">${ar ? "تصميم الأنظمة والقيادة" : "System Design & Leadership"}</div>
          <div class="stat-value" style="font-size:20px;">SD: ${fmt(sc.system_design)}<br/>Lead: ${fmt(sc.leadership)}</div>
        </div>
        <div class="stat-card">
          <div class="stat-label">${ar ? "التواصل (منفصل تماماً)" : "Communication (Isolated)"}</div>
          <div class="stat-value">${fmt(sc.communication_separate)}</div>
          <div class="stat-sub">${ar ? "انطباع المحاور" : "Feeling"}: <span class="ltr-num">${sc.feeling_score ? sc.feeling_score + " / 10" : "—"}</span></div>
        </div>
      </div>

      <div class="lang-box" style="margin-bottom:18px;">
        <div><strong>${ar ? "المستوى الوظيفي المقترح بالأدلة:" : "Rule-Based Recommended Role Level:"}</strong> <span class="badge badge-reviewed">${esc(sc.recommended_role_level)}</span> — ${esc(ar ? sc.recommended_role_evidence_ar : sc.recommended_role_evidence_en)}</div>
        <div style="margin-top:6px;"><strong>${ar ? "القرار النهائي للمحاور:" : "Interviewer Final Recommendation:"}</strong> <span class="badge badge-level">${esc(rep.final_recommendation || "Pending Wrap-Up")}</span> — ${esc(rep.final_rationale || "—")}</div>
      </div>

      <h3>${ar ? "درجات المواضيع وسقف المستوى والثقة" : "Topic Scores, Ceilings & Confidence"}</h3>
      <div class="table-scroll">
        <table class="data-table" style="margin-bottom:20px;">
          <thead><tr><th>${ar ? "الموضوع" : "Topic"}</th><th>${ar ? "الأسئلة" : "Answers"}</th><th>${ar ? "المعدل" : "Mean"}</th><th>${ar ? "السقف" : "Ceiling"}</th><th>${ar ? "الثقة" : "Confidence"}</th><th>${ar ? "السبب" : "Reason"}</th></tr></thead>
          <tbody>${topicRows}</tbody>
        </table>
      </div>

      <div class="grid-2">
        <div class="lang-box" style="border-inline-start:3px solid var(--emerald);">
          <strong>✓ ${ar ? "نقاط القوة المرتبطة بالأدلة" : "Strong Areas (Evidence-Linked)"}</strong>
          <ul>${evidenceList(sc.strong_areas, ar ? "لا توجد إجابات قوية مسجلة بعد." : "No strong/expert answers recorded yet.")}</ul>
        </div>
        <div class="lang-box" style="border-inline-start:3px solid var(--rose);">
          <strong>⚑ ${ar ? "اشتباه الحفظ النظري وفشل الـ Twist" : "Suspected Memorized Answers & Failed Twists"}</strong>
          <ul>${evidenceList(sc.memorized_suspects, ar ? "لا يوجد أي اشتباه حفظ نظري." : "Zero memorization flags triggered.")}</ul>
        </div>
        <div class="lang-box">
          <strong>${ar ? "الفجوات المعرفية" : "Knowledge Gaps"}</strong>
          <ul>${evidenceList(sc.knowledge_gaps, ar ? "لا توجد نقاط معرفة فائتة." : "No missed knowledge points recorded.")}</ul>
        </div>
        <div class="lang-box">
          <strong>${ar ? "جوانب تحتاج إلى تحقق إضافي" : "Areas Requiring Further Verification"}</strong>
          <ul>${
            sc.needs_further_verification.length
              ? sc.needs_further_verification.map((x) => `<li>${esc(x)}</li>`).join("")
              : `<li>${ar ? "تغطية المواضيع المقيّمة كافية." : "All assessed topics have adequate confidence."}</li>`
          }</ul>
        </div>
      </div>
    </div>
  `;

  document.getElementById("repSessionSel").addEventListener("change", (e) => {
    renderReportsScreen(e.target.value);
  });
}

/* ==========================================================================
   8. SETTINGS & TRANSPARENT SCORING FORMULAS
   ========================================================================== */
async function renderSettingsScreen() {
  const data = await api("/api/settings");
  const box = document.getElementById("viewContainer");

  const inputs = Object.entries(data.settings)
    .map(
      ([k, v]) => `
      <div class="form-group">
        <label class="form-label"><code dir="ltr">${esc(k)}</code></label>
        <input class="input setting-inp" data-key="${esc(k)}" value="${esc(v)}" />
      </div>`
    )
    .join("");

  const formulas = Object.entries(data.formulas)
    .map(([k, v]) => `<div class="lang-box" style="margin-bottom:10px;"><strong><code dir="ltr">${esc(k)}</code></strong><p style="margin:6px 0 0;font-size:13px;">${esc(v)}</p></div>`)
    .join("");

  box.innerHTML = `
    <div class="grid-2">
      <div class="panel">
        <div class="panel-header">
          <h2 class="panel-title">Configurable Thresholds &amp; Role Bars</h2>
          <button class="btn btn-primary btn-sm" id="saveSettingsBtn">Save Settings</button>
        </div>
        <div class="grid-2">${inputs}</div>
      </div>
      <div class="panel">
        <div class="panel-header">
          <h2 class="panel-title">Transparent Scoring &amp; Fairness Formulas</h2>
        </div>
        ${formulas}
      </div>
    </div>
  `;

  document.getElementById("saveSettingsBtn").addEventListener("click", async () => {
    const map = {};
    document.querySelectorAll(".setting-inp").forEach((el) => {
      map[el.getAttribute("data-key")] = el.value.trim();
    });
    await api("/api/settings", { method: "PUT", body: JSON.stringify(map) });
    toast("Settings updated ✓");
  });
}

/* ==========================================================================
   GLOBAL EVENT LISTENERS & KEYBOARD SHORTCUTS
   ========================================================================== */
document.addEventListener("DOMContentLoaded", async () => {
  applyLocaleAndTheme();
  await bootstrapReferenceData();

  document.querySelectorAll(".nav-item").forEach((btn) => {
    btn.addEventListener("click", () => navigate(btn.getAttribute("data-view")));
  });

  document.getElementById("mobileMenuBtn").addEventListener("click", () => {
    document.getElementById("sidebar").classList.toggle("open");
  });

  document.querySelectorAll("[data-qmode]").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.qMode = btn.getAttribute("data-qmode");
      localStorage.setItem("iq_q_mode", state.qMode);
      applyLocaleAndTheme();
      if (state.currentView === "active" && state.sessionDetail) paintCockpit();
    });
  });

  document.getElementById("uiLangToggle").addEventListener("click", () => {
    state.uiLang = state.uiLang === "en" ? "ar" : "en";
    localStorage.setItem("iq_ui_lang", state.uiLang);
    applyLocaleAndTheme();
    navigate(state.currentView);
  });

  document.getElementById("themeToggle").addEventListener("click", () => {
    state.theme = state.theme === "dark" ? "light" : "dark";
    localStorage.setItem("iq_theme", state.theme);
    applyLocaleAndTheme();
  });

  document.getElementById("modalCloseBtn").addEventListener("click", closeModal);
  document.getElementById("modalBackdrop").addEventListener("click", (e) => {
    if (e.target.id === "modalBackdrop") closeModal();
  });

  document.getElementById("closeCandidateView").addEventListener("click", () => {
    document.getElementById("candidateOverlay").classList.add("hidden");
  });

  document.getElementById("candLangToggle").addEventListener("click", () => {
    const order = ["both", "en", "ar"];
    state.candLang = order[(order.indexOf(state.candLang) + 1) % order.length];
    renderCandidateOverlayContent();
  });

  // Keyboard shortcuts: Esc closes overlays; keys 1..6 set score in Active Cockpit when not typing in input
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      document.getElementById("candidateOverlay").classList.add("hidden");
      closeModal();
      return;
    }
    const tag = (e.target && e.target.tagName) || "";
    if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return;
    if (state.currentView === "active" && state.evalDraft && /^[1-6]$/.test(e.key)) {
      syncDraftFromDom();
      state.evalDraft.score = Number(e.key);
      paintCockpit();
      toast(`Score shortcut: ${e.key}/6`);
    }
  });

  navigate("dashboard");
});
