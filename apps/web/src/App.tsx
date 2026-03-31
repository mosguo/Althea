import { useMemo, useState, type ReactNode } from "react";
import { Link, Route, Routes } from "react-router-dom";
import { getAssistantCapabilityLabel, getAssistantWorkTypeLabel } from "./assistants";
import { useAdmin } from "./useAdmin";
import { useAssistants } from "./useAssistants";
import { useAuth } from "./useAuth";
import { useConnectors } from "./useConnectors";
import { useConversation } from "./useConversation";
import { useI18n } from "./i18n";
import { useQueue } from "./useQueue";

const pageCopy = {
  en: {
    demoStory: "Demo storyline",
    demoBody: "Even when API, DB, Redis, OAuth, or connectors are unavailable, Althea still presents one continuous product story across assistants, conversations, sync, queue, and governance.",
    create: "Create",
    refresh: "Refresh",
    send: "Send",
    sync: "Sync",
    revoke: "Revoke",
    approve: "Approve",
    reject: "Reject",
    assistantInstances: "Assistant instances",
    conversationSummary: "Conversation summary",
    memories: "Memories",
    timeline: "Timeline",
    latestTasks: "Latest tasks",
    latestBriefing: "Latest briefing",
    latestNotifications: "Latest notifications",
    approvals: "Approvals",
    auditLogs: "Audit logs",
    queueMetrics: "Queue metrics",
    selectedJob: "Selected job",
    walkthrough: "Walkthrough",
    queueHealth: "Queue health",
    queueSettings: "Queue settings",
    relationConnector: "Connector",
    relationTask: "Task snapshot",
    relationBriefing: "Briefing snapshot",
    relationNotification: "Notification",
    dashboardLead: "A tighter dashboard for demo day",
    dashboardBody: "The shell now prioritizes readiness, queue health, and the story we need to tell in a live walkthrough.",
    steps: [
      "Open Dashboard and confirm demo readiness plus queue health.",
      "Show Assistant Catalog, then create or reuse one assistant instance.",
      "Move to Conversation and send a message that updates summary and memory.",
      "Run a connector sync, then open Tasks, Briefing, and Notifications.",
      "Finish in Admin to review approvals, metrics, and job relations.",
    ],
  },
  "zh-TW": {
    demoStory: "Demo 故事線",
    demoBody: "即使 API、DB、Redis、OAuth 或 connector 暫時不可用，Althea 仍能用同一條產品故事串起 assistant、conversation、sync、queue 與 governance。",
    create: "建立",
    refresh: "重新整理",
    send: "送出",
    sync: "同步",
    revoke: "解除",
    approve: "核准",
    reject: "駁回",
    assistantInstances: "助理實例",
    conversationSummary: "對話摘要",
    memories: "記憶",
    timeline: "時間軸",
    latestTasks: "最新任務",
    latestBriefing: "最新摘要",
    latestNotifications: "最新通知",
    approvals: "核准清單",
    auditLogs: "稽核紀錄",
    queueMetrics: "Queue 指標",
    selectedJob: "選取中的工作",
    walkthrough: "展示流程",
    queueHealth: "Queue 健康度",
    queueSettings: "Queue 設定",
    relationConnector: "連接器",
    relationTask: "任務快照",
    relationBriefing: "摘要快照",
    relationNotification: "通知",
    dashboardLead: "更適合展示日的首頁",
    dashboardBody: "現在首頁會優先呈現 readiness、queue 健康度，以及現場 walkthrough 最需要說清楚的主線。",
    steps: [
      "先開 Dashboard，確認 demo readiness 與 queue health。",
      "切到 Assistant Catalog，建立或選用一個 assistant instance。",
      "進 Conversation 送出訊息，展示 summary 與 memory 會更新。",
      "執行 connector sync，再打開 Tasks、Briefing 與 Notifications。",
      "最後進 Admin，檢視 approvals、metrics 與 job relations。",
    ],
  },
  "zh-CN": {
    demoStory: "Demo 故事线",
    demoBody: "即使 API、DB、Redis、OAuth 或 connector 暂时不可用，Althea 仍能用同一条产品故事串起 assistant、conversation、sync、queue 与 governance。",
    create: "创建",
    refresh: "刷新",
    send: "发送",
    sync: "同步",
    revoke: "解除",
    approve: "批准",
    reject: "驳回",
    assistantInstances: "助理实例",
    conversationSummary: "对话摘要",
    memories: "记忆",
    timeline: "时间轴",
    latestTasks: "最新任务",
    latestBriefing: "最新摘要",
    latestNotifications: "最新通知",
    approvals: "批准清单",
    auditLogs: "审计记录",
    queueMetrics: "Queue 指标",
    selectedJob: "当前工作",
    walkthrough: "演示流程",
    queueHealth: "Queue 健康度",
    queueSettings: "Queue 设置",
    relationConnector: "连接器",
    relationTask: "任务快照",
    relationBriefing: "摘要快照",
    relationNotification: "通知",
    dashboardLead: "更适合演示日的首页",
    dashboardBody: "现在首页会优先呈现 readiness、queue 健康度，以及现场 walkthrough 最需要讲清楚的主线。",
    steps: [
      "先打开 Dashboard，确认 demo readiness 与 queue health。",
      "切到 Assistant Catalog，创建或选用一个 assistant instance。",
      "进入 Conversation 发送消息，展示 summary 与 memory 会更新。",
      "执行 connector sync，再打开 Tasks、Briefing 与 Notifications。",
      "最后进入 Admin，查看 approvals、metrics 与 job relations。",
    ],
  },
} as const;

type PageShellProps = { title: string; actions?: ReactNode; children: ReactNode };

function PageShell({ title, actions, children }: PageShellProps) {
  return (
    <section className="panel">
      <div className="panel-header">
        <h2>{title}</h2>
        <div className="row">{actions}</div>
      </div>
      {children}
    </section>
  );
}

function MetricBars({
  metrics,
  formatDateTime,
}: {
  metrics: Array<{ metric_name: string; metric_value: number; recorded_at: string }>;
  formatDateTime: (value: string) => string;
}) {
  const max = Math.max(...metrics.map((metric) => metric.metric_value), 1);
  return (
    <div className="stack">
      {metrics.map((metric) => (
        <div key={`${metric.metric_name}-${metric.recorded_at}`} className="metric-bar">
          <div className="row spread">
            <strong>{metric.metric_name}</strong>
            <span>{metric.metric_value}</span>
          </div>
          <div className="metric-bar-track">
            <div className="metric-bar-fill" style={{ width: `${(metric.metric_value / max) * 100}%` }} />
          </div>
          <small>{formatDateTime(metric.recorded_at)}</small>
        </div>
      ))}
    </div>
  );
}

export default function App() {
  const { locale, setLocale, t, formatDate, formatDateTime } = useI18n();
  const copy = pageCopy[locale];
  const auth = useAuth();
  const assistants = useAssistants();
  const conversation = useConversation({
    userId: auth.context?.user.id ?? null,
    assistantInstances: assistants.instances,
  });
  const connectors = useConnectors();
  const queue = useQueue();
  const admin = useAdmin();
  const [draftTitle, setDraftTitle] = useState("Inbox follow-up");
  const [draftMessage, setDraftMessage] = useState("remember: prioritize executive inbox");

  const dashboardCards = useMemo(
    () => [
      [t("dashboard.authEyebrow"), auth.demo ? t("dashboard.authDemoReady") : t("dashboard.authLive"), auth.context ? t("dashboard.authSignedIn", { name: auth.context.user.name }) : t("dashboard.authOffline")],
      [t("dashboard.assistantsEyebrow"), t("dashboard.assistantsTitle", { count: assistants.catalog.length }), t("dashboard.assistantsBody", { count: assistants.instances.length })],
      [t("dashboard.conversationEyebrow"), t("dashboard.conversationTitle", { count: conversation.conversations.length }), t("dashboard.conversationBody", { count: conversation.memories.length })],
      [t("dashboard.governanceEyebrow"), t("dashboard.governanceTitle", { count: admin.summary?.cards.pending_approvals ?? admin.approvals.filter((item) => item.status === "pending").length }), t("dashboard.governanceBody", { count: admin.auditLogs.length })],
      [t("dashboard.queueEyebrow"), t("dashboard.queueTitle", { count: queue.dashboard?.cards.queue_depth ?? 0 }), t("dashboard.queueBody", { count: queue.dashboard?.cards.processed_per_minute ?? 0 })],
    ],
    [admin.approvals, admin.auditLogs.length, admin.summary, assistants.catalog.length, assistants.instances.length, auth.context, auth.demo, conversation.conversations.length, conversation.memories.length, queue.dashboard, t],
  );
  const queueMetrics = admin.summary?.queue_metrics ?? queue.dashboard?.metrics ?? [];
  const walkthroughSteps = copy.steps;

  return (
    <div className="app-shell">
      <header className="hero">
        <div>
          <p className="eyebrow">{t("hero.eyebrow")}</p>
          <h1>{t("hero.title")}</h1>
          <p>{t("hero.lede")}</p>
        </div>
        <div className="stack">
          <label className="locale-switcher">
            <span>{t("app.localeLabel")}</span>
            <select value={locale} onChange={(event) => setLocale(event.target.value as typeof locale)}>
              <option value="en">{t("app.localeOptions.en")}</option>
              <option value="zh-TW">{t("app.localeOptions.zh-TW")}</option>
              <option value="zh-CN">{t("app.localeOptions.zh-CN")}</option>
            </select>
          </label>
          <div className="panel subtle">
            <strong>{auth.loading ? t("auth.loading") : auth.context ? t("auth.signedInAs", { name: auth.context.user.name }) : t("auth.notSignedIn")}</strong>
            <p>{auth.demo ? t("auth.demoMode") : t("dashboard.authLive")}</p>
            <div className="row">
              <button onClick={() => void auth.loginWithGoogle()}>{t("auth.loginWithGoogle")}</button>
              <button onClick={() => void auth.logout()}>{t("auth.logout")}</button>
            </div>
          </div>
        </div>
      </header>

      <nav className="nav-grid">
        <Link to="/">{t("nav.dashboard")}</Link>
        <Link to="/assistants">{t("nav.assistants")}</Link>
        <Link to="/my-assistants">{t("nav.myAssistants")}</Link>
        <Link to="/conversation">{t("nav.conversation")}</Link>
        <Link to="/connectors">{t("nav.connectors")}</Link>
        <Link to="/tasks">{t("nav.tasks")}</Link>
        <Link to="/briefing">{t("nav.briefing")}</Link>
        <Link to="/notifications">{t("nav.notifications")}</Link>
        <Link to="/admin">{t("nav.admin")}</Link>
      </nav>

      <Routes>
        <Route path="/" element={<div className="stack"><section className="panel"><p className="eyebrow">{copy.demoStory}</p><h2>{copy.dashboardLead}</h2><p>{copy.dashboardBody}</p><div className="hero-kpis"><div className="kpi-card"><span>{t("nav.assistants")}</span><strong>{assistants.catalog.length}</strong></div><div className="kpi-card"><span>{t("nav.conversation")}</span><strong>{conversation.conversations.length}</strong></div><div className="kpi-card"><span>{copy.queueHealth}</span><strong>{queue.dashboard?.cards.failed_jobs ?? 0} failed</strong></div><div className="kpi-card"><span>{t("nav.notifications")}</span><strong>{connectors.notifications.length}</strong></div></div></section><div className="grid">{dashboardCards.map(([eyebrow, title, body]) => <article key={title} className="panel"><p className="eyebrow">{eyebrow}</p><h3>{title}</h3><p>{body}</p></article>)}<article className="panel"><p className="eyebrow">{copy.walkthrough}</p><h3>{t("dashboard.auditTitle")}</h3><ol className="walkthrough-list">{walkthroughSteps.map((step) => <li key={step}>{step}</li>)}</ol></article></div></div>} />
        <Route path="/assistants" element={<PageShell title={t("nav.assistants")} actions={<button onClick={() => void assistants.refresh()}>{copy.refresh}</button>}><div className="stack">{assistants.catalog.map((item) => <article key={item.id} className="panel subtle"><h3>{item.name}</h3><p>{item.summary}</p><p>{getAssistantWorkTypeLabel(item.work_type)} | {getAssistantCapabilityLabel(item.capability_level)}</p><button onClick={() => void assistants.create({ assistantDefinitionId: item.id, assistantVersionId: assistants.details[item.id]?.default_version?.id ?? "", displayName: `${item.name} Demo` })} disabled={!assistants.details[item.id]?.default_version}>{copy.create}</button></article>)}</div></PageShell>} />
        <Route path="/my-assistants" element={<PageShell title={copy.assistantInstances}><div className="stack">{assistants.instances.map((item) => <article key={item.id} className="panel subtle"><h3>{item.displayName}</h3><p>{item.status}</p><button onClick={() => void assistants.suspend(item.id)}>{copy.revoke}</button></article>)}</div></PageShell>} />
        <Route path="/conversation" element={<PageShell title={t("nav.conversation")} actions={<><button onClick={() => void conversation.create(draftTitle, assistants.instances[0]?.id ?? null)}>{copy.create}</button><button onClick={() => void conversation.refresh()}>{copy.refresh}</button></>}><div className="grid"><article className="panel subtle"><h3>{copy.timeline}</h3><input value={draftTitle} onChange={(event) => setDraftTitle(event.target.value)} /><div className="stack">{conversation.conversations.map((item) => <button key={item.id} onClick={() => void conversation.selectConversation(item.id)}>{item.title} | {formatDateTime(item.updated_at)}</button>)}</div></article><article className="panel subtle"><h3>{copy.conversationSummary}</h3><p>{conversation.detail?.summary?.summary ?? "-"}</p><textarea value={draftMessage} onChange={(event) => setDraftMessage(event.target.value)} rows={4} /><button onClick={() => void conversation.sendMessage(draftMessage)} disabled={!conversation.selectedConversationId}>{copy.send}</button><div className="stack">{conversation.detail?.events.map((event) => <div key={event.id}><strong>{event.actor_type}</strong><p>{event.content.text ?? "-"}</p><small>{formatDateTime(event.created_at)}</small></div>)}</div></article><article className="panel subtle"><h3>{copy.memories}</h3><div className="stack">{conversation.memories.map((memory) => <div key={memory.id}><strong>{memory.memory_key}</strong><p>{memory.memory_text}</p></div>)}</div></article></div></PageShell>} />
        <Route path="/connectors" element={<PageShell title={t("nav.connectors")} actions={<button onClick={() => void connectors.refresh()}>{copy.refresh}</button>}><div className="grid"><article className="panel subtle"><h3>{t("nav.connectors")}</h3><div className="stack">{connectors.providers.map((provider) => <button key={provider.provider} onClick={() => void connectors.authorize(provider.provider)}>{provider.display_name}</button>)}</div></article><article className="panel subtle"><h3>{copy.demoStory}</h3><div className="stack">{connectors.accounts.map((account) => <div key={account.id}><strong>{account.label}</strong><p>{account.status} | {account.sync_state?.last_sync_status ?? "idle"}</p><div className="row"><button onClick={() => void connectors.sync(account.id)}>{copy.sync}</button><button onClick={() => void connectors.revoke(account.id)}>{copy.revoke}</button></div></div>)}</div></article></div></PageShell>} />
        <Route path="/tasks" element={<PageShell title={copy.latestTasks}><p>{connectors.taskSnapshot?.snapshot_date ? formatDate(connectors.taskSnapshot.snapshot_date) : "-"}</p><pre>{JSON.stringify(connectors.taskSnapshot?.payload ?? {}, null, 2)}</pre></PageShell>} />
        <Route path="/briefing" element={<PageShell title={copy.latestBriefing}><p>{connectors.briefingSnapshot?.snapshot_date ? formatDate(connectors.briefingSnapshot.snapshot_date) : "-"}</p><pre>{JSON.stringify(connectors.briefingSnapshot?.payload ?? {}, null, 2)}</pre></PageShell>} />
        <Route path="/notifications" element={<PageShell title={copy.latestNotifications}><div className="stack">{connectors.notifications.map((item) => <article key={item.id} className="panel subtle"><h3>{item.title}</h3><p>{item.body}</p><small>{formatDateTime(item.created_at)}</small></article>)}</div></PageShell>} />
        <Route path="/admin" element={<PageShell title={t("nav.admin")} actions={<><button onClick={() => void admin.refresh()}>{copy.refresh}</button><button onClick={() => void queue.updateSettings({ isPaused: !(queue.dashboard?.settings.is_paused ?? false), concurrency: queue.dashboard?.settings.concurrency ?? 2, rateLimitPerMinute: queue.dashboard?.settings.rate_limit_per_minute ?? 30 })}>{queue.dashboard?.settings.is_paused ? "Resume" : "Pause"}</button></>}><div className="grid"><article className="panel subtle"><h3>{copy.approvals}</h3><div className="stack">{admin.approvals.map((item) => <div key={item.id}><strong>{item.subject_type}</strong><p>{item.reason ?? "-"}</p><small>{formatDateTime(item.created_at)}</small>{item.status === "pending" ? <div className="row"><button onClick={() => void admin.decide(item.id, "approved")}>{copy.approve}</button><button onClick={() => void admin.decide(item.id, "rejected")}>{copy.reject}</button></div> : <p>{item.status}</p>}</div>)}</div></article><article className="panel subtle"><h3>{copy.auditLogs}</h3><div className="stack">{admin.auditLogs.map((item) => <div key={item.id}><strong>{item.action}</strong><p>{item.subject_type}</p><small>{formatDateTime(item.created_at)}</small></div>)}</div></article><article className="panel subtle"><h3>{copy.queueMetrics}</h3><MetricBars metrics={queueMetrics} formatDateTime={formatDateTime} /></article><article className="panel subtle"><h3>{copy.selectedJob}</h3><div className="stack">{(queue.dashboard?.recent_jobs ?? []).map((job) => <button key={job.id} onClick={() => void queue.selectJob(job.id)}>{job.job_type} | {job.status} | {formatDateTime(job.queued_at)}</button>)}<div className="relation-grid"><div><span>{copy.relationConnector}</span><strong>{queue.selectedJob?.connector_label ?? "-"}</strong></div><div><span>{copy.relationTask}</span><strong>{queue.selectedJob?.task_snapshot_date ? formatDate(queue.selectedJob.task_snapshot_date) : "-"}</strong></div><div><span>{copy.relationBriefing}</span><strong>{queue.selectedJob?.briefing_snapshot_date ? formatDate(queue.selectedJob.briefing_snapshot_date) : "-"}</strong></div><div><span>{copy.relationNotification}</span><strong>{queue.selectedJob?.notification_title ?? "-"}</strong></div></div><div className="stack subtle"><p>{copy.queueSettings}</p><div className="row spread"><span>Paused</span><strong>{String(queue.dashboard?.settings.is_paused ?? false)}</strong></div><div className="row spread"><span>Concurrency</span><strong>{queue.dashboard?.settings.concurrency ?? "-"}</strong></div><div className="row spread"><span>Rate limit</span><strong>{queue.dashboard?.settings.rate_limit_per_minute ?? "-"}</strong></div></div></div></article></div></PageShell>} />
      </Routes>
    </div>
  );
}
