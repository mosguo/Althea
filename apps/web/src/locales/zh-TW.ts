const zhTW = {
  app: {
    localeLabel: "語言",
    localeOptions: {
      en: "English",
      "zh-TW": "繁體中文",
      "zh-CN": "簡體中文",
    },
  },
  hero: {
    eyebrow: "Althea Web",
    title: "Assistant、conversation、connector 與 queue 流程已可支援 MVP 展示。",
    lede:
      "目前前端已涵蓋 auth fallback、assistant catalog、conversation threads、connector sync、task snapshots、briefing views、notifications，以及在後端服務不可用時仍可運作的 admin queue dashboard。",
  },
  auth: {
    loading: "正在載入登入狀態...",
    signedInAs: "目前登入者：{name}",
    demoMode: "目前為 Demo 登入模式",
    notSignedIn: "尚未登入",
    logout: "登出",
    loginWithGoogle: "使用 Google 登入",
  },
  nav: {
    dashboard: "總覽",
    assistants: "助理型錄",
    myAssistants: "我的助理",
    conversation: "對話",
    connectors: "連接器",
    tasks: "任務",
    briefing: "簡報摘要",
    notifications: "通知",
    admin: "管理台",
  },
  dashboard: {
    authEyebrow: "Auth",
    authDemoReady: "可離線展示的登入流程",
    authLive: "已有正式 session",
    authSignedIn: "{name} 可以使用 assistant、conversation、connector 與 admin 流程。",
    authOffline: "即使 OAuth 暫時不可用，Althea 仍能完整展示產品故事。",
    assistantsEyebrow: "Assistants",
    assistantsTitle: "已載入 {count} 個型錄項目",
    assistantsBody: "目前有 {count} 個 assistant instance 可供建立對話與展示。",
    conversationEyebrow: "Conversation",
    conversationTitle: "已載入 {count} 條對話",
    conversationBody: "目前使用者情境下有 {count} 筆 memory 可使用。",
    governanceEyebrow: "Governance",
    governanceTitle: "目前有 {count} 筆待決核准",
    governanceBody: "Admin 畫面目前可讀取 {count} 筆近期 audit event。",
    queueEyebrow: "Queue",
    queueTitle: "目前有 {count} 筆排隊工作",
    queueBody: "目前 dashboard 每分鐘處理 {count} 筆 jobs。",
    auditEyebrow: "Audit Log",
    auditTitle: "近期活動",
    adminEyebrow: "Admin Ready",
    adminTitle: "Queue dashboard 已完成接線",
    adminBody:
      "Queue metrics、recent jobs、settings 與 job relations 都已進入 Admin 畫面，且保留完整 demo fallback。",
  },
} as const;

export default zhTW;
