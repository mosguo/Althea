const en = {
  app: {
    localeLabel: "Language",
    localeOptions: {
      en: "English",
      "zh-TW": "Traditional Chinese",
      "zh-CN": "Simplified Chinese",
    },
  },
  hero: {
    eyebrow: "Althea Web",
    title: "Assistant, conversation, connector, and queue flows are now wired for MVP demos.",
    lede:
      "The web layer now covers auth fallback, assistant catalog actions, conversation threads, connector sync, task snapshots, briefing views, notification surfaces, and an admin queue dashboard that still works when backend services are unavailable.",
  },
  auth: {
    loading: "Loading auth...",
    signedInAs: "Signed in as {name}",
    demoMode: "Demo auth mode active",
    notSignedIn: "Not signed in",
    logout: "Logout",
    loginWithGoogle: "Login with Google",
  },
  nav: {
    dashboard: "Dashboard",
    assistants: "Assistant Catalog",
    myAssistants: "My Assistants",
    conversation: "Conversation",
    connectors: "Connectors",
    tasks: "Tasks",
    briefing: "Briefing",
    notifications: "Notifications",
    admin: "Admin",
  },
  dashboard: {
    authEyebrow: "Auth",
    authDemoReady: "Demo-ready sign-in",
    authLive: "Live session available",
    authSignedIn:
      "{name} can access assistant, conversation, connector, and admin flows.",
    authOffline:
      "The UI can still present a full Althea story when OAuth is offline.",
    assistantsEyebrow: "Assistants",
    assistantsTitle: "{count} catalog entries",
    assistantsBody:
      "{count} assistant instances are ready for catalog actions and conversation attachment.",
    conversationEyebrow: "Conversation",
    conversationTitle: "{count} threads loaded",
    conversationBody:
      "{count} memory records are available for the current user context.",
    governanceEyebrow: "Governance",
    governanceTitle: "{count} pending approvals",
    governanceBody:
      "{count} recent audit events are available for the admin surface.",
    queueEyebrow: "Queue",
    queueTitle: "{count} queued jobs",
    queueBody:
      "{count} jobs processed per minute in the current dashboard view.",
    auditEyebrow: "Audit Log",
    auditTitle: "Recent activity",
    adminEyebrow: "Admin readiness",
    adminTitle: "Queue dashboard is now wired",
    adminBody:
      "Queue metrics, recent jobs, settings, and job relations now flow into the Admin surface, while still preserving a coherent demo fallback.",
  },
} as const;

export default en;
