/* Bilingual Dictionary (Single Unified Language Switch: EN | EN+ع | عربي) */
window.I18N = {
  en: {
    brand_sub: "Prepare · Run · Decide",
    nav_today: "Today",
    nav_active: "Live Interview",
    nav_interviews: "Interviews",
    nav_library: "Question Library",
    nav_settings: "Settings",
    offline_ready: "100% Local · Offline SQLite",

    btn_new_interview: "Start New Interview",
    btn_add_question: "+ New Question",
    btn_import: "Import YAML / JSON / CSV",
    btn_validate: "Run Graph Validator",

    strong_title: "Signs of Genuine Understanding",
    weak_title: "Red Flags & Memorization Signs",
  },
  ar: {
    brand_sub: "حضّر · أجرِ · قرّر",
    nav_today: "اليوم",
    nav_active: "المقابلة الجارية",
    nav_interviews: "المقابلات والمرشحون",
    nav_library: "مكتبة الأسئلة",
    nav_settings: "الإعدادات",
    offline_ready: "محلي 100% · بدون إنترنت SQLite",

    btn_new_interview: "بدء مقابلة جديدة",
    btn_add_question: "+ سؤال جديد",
    btn_import: "استيراد YAML / JSON / CSV",
    btn_validate: "فحص سلامة البنك والروابط",

    strong_title: "مؤشرات الفهم الحقيقي",
    weak_title: "علامات الحفظ السطحي والإنذار",
  },
};

window.SCORE_LABELS = {
  en: {
    1: "1 · Poor",
    2: "2 · Weak",
    3: "3 · Basic",
    4: "4 · Good",
    5: "5 · Strong",
    6: "6 · Expert",
  },
  ar: {
    1: "1 · ضعيف جداً",
    2: "2 · ضعيف",
    3: "3 · أساسي",
    4: "4 · جيد",
    5: "5 · قوي",
    6: "6 · خبير",
  },
};

window.SETTINGS_META = {
  confidence_high_min_answers: {
    group: "confidence",
    en: "Minimum scored answers for High confidence",
    ar: "أقل عدد إجابات مقيّمة للوصول إلى ثقة عالية (High)",
  },
  confidence_high_min_levels: {
    group: "confidence",
    en: "Minimum distinct difficulty levels for High confidence",
    ar: "أقل عدد مستويات صعوبة مختلفة للثقة العالية",
  },
  confidence_high_max_spread: {
    group: "confidence",
    en: "Maximum score spread allowed for High confidence",
    ar: "أقصى تباين مسموح في الدرجات للثقة العالية",
  },
  confidence_low_max_answers: {
    group: "confidence",
    en: "Maximum answers still classified as Low confidence",
    ar: "عدد الإجابات الذي يظل التقييم عنده بثقة منخفضة (Low)",
  },
  divergence_high_feeling: {
    group: "divergence",
    en: "High interviewer feeling threshold (out of 10)",
    ar: "حد الانطباع المرتفع للمحاور (من 10)",
  },
  divergence_low_tech: {
    group: "divergence",
    en: "Low technical score threshold paired with high feeling",
    ar: "حد الدرجة التقنية المنخفضة عند ارتفاع الانطباع",
  },
  divergence_low_feeling: {
    group: "divergence",
    en: "Low interviewer feeling threshold (out of 10)",
    ar: "حد الانطباع المنخفض للمحاور (من 10)",
  },
  divergence_high_tech: {
    group: "divergence",
    en: "Strong technical score threshold paired with low feeling",
    ar: "حد الدرجة التقنية المرتفعة عند انخفاض الانطباع",
  },
  role_senior_min_tech: {
    group: "roles",
    en: "Minimum technical score for Senior Engineer",
    ar: "الحد الأدنى للمعدل التقني لمستوى Senior",
  },
  role_senior_min_ceiling: {
    group: "roles",
    en: "Minimum core topic ceiling level for Senior Engineer",
    ar: "أقل سقف مستوى (Ceiling) لمستوى Senior",
  },
  role_lead_min_tech: {
    group: "roles",
    en: "Minimum technical score for Technical Lead",
    ar: "الحد الأدنى للمعدل التقني لمستوى Tech Lead",
  },
  role_lead_min_leadership: {
    group: "roles",
    en: "Minimum leadership score for Technical Lead",
    ar: "الحد الأدنى لدرجة القيادة لمستوى Tech Lead",
  },
  role_architect_min_sysdesign: {
    group: "roles",
    en: "Minimum system design score for Software Architect",
    ar: "الحد الأدنى لدرجة تصميم الأنظمة لمستوى Architect",
  },
};
