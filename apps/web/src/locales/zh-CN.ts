const zhCN = {
  app: {
    localeLabel: "语言",
    localeOptions: {
      en: "English",
      "zh-TW": "繁体中文",
      "zh-CN": "简体中文",
    },
  },
  hero: {
    eyebrow: "Althea Web",
    title: "Assistant、conversation、connector 与 queue 流程已可支撑 MVP 演示。",
    lede:
      "前端目前已经覆盖 auth fallback、assistant catalog、conversation threads、connector sync、task snapshots、briefing views、notifications，以及在后端服务不可用时仍可运行的 admin queue dashboard。",
  },
  auth: {
    loading: "正在加载登录状态...",
    signedInAs: "当前登录者：{name}",
    demoMode: "当前为 Demo 登录模式",
    notSignedIn: "尚未登录",
    logout: "登出",
    loginWithGoogle: "使用 Google 登录",
  },
  nav: {
    dashboard: "总览",
    assistants: "助理目录",
    myAssistants: "我的助理",
    conversation: "对话",
    connectors: "连接器",
    tasks: "任务",
    briefing: "简报摘要",
    notifications: "通知",
    admin: "管理台",
  },
  dashboard: {
    authEyebrow: "Auth",
    authDemoReady: "可离线演示的登录流程",
    authLive: "已有正式 session",
    authSignedIn: "{name} 可以使用 assistant、conversation、connector 与 admin 流程。",
    authOffline: "即使 OAuth 暂时不可用，Althea 仍能完整展示产品故事。",
    assistantsEyebrow: "Assistants",
    assistantsTitle: "已加载 {count} 个目录项目",
    assistantsBody: "当前有 {count} 个 assistant instance 可用于建立对话与演示。",
    conversationEyebrow: "Conversation",
    conversationTitle: "已加载 {count} 条对话",
    conversationBody: "当前用户上下文下有 {count} 条 memory 可用。",
    governanceEyebrow: "Governance",
    governanceTitle: "当前有 {count} 条待决批准",
    governanceBody: "Admin 页面当前可读取 {count} 条近期 audit event。",
    queueEyebrow: "Queue",
    queueTitle: "当前有 {count} 条排队任务",
    queueBody: "当前 dashboard 每分钟处理 {count} 条 jobs。",
    auditEyebrow: "Audit Log",
    auditTitle: "近期活动",
    adminEyebrow: "Admin Ready",
    adminTitle: "Queue dashboard 已完成接线",
    adminBody:
      "Queue metrics、recent jobs、settings 与 job relations 都已进入 Admin 页面，并保留完整 demo fallback。",
  },
} as const;

export default zhCN;
