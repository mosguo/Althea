import { useMemo, useState, type ReactNode } from "react";
import { Link, Route, Routes, useNavigate } from "react-router-dom";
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

type TodoItem = {
  title: string;
  priority?: string;
  source_message_id?: string | null;
};

type MailItem = {
  id: string;
  thread_id?: string;
  subject: string;
  from: string;
  snippet?: string;
  received_at?: string | null;
  unread?: boolean;
};

type MailWorkbench = {
  id: string;
  subject: string;
  from: string;
  snippet?: string;
  received_at?: string | null;
};

type ReplyTone = "formal" | "warm" | "concise";

type AssistantTask = {
  id: string;
  title: string;
  assistant_display_name: string;
  source_message_id: string;
  priority: string;
  summary: string;
  created_at: string;
  status: "open" | "completed";
};

function asRecord(value: unknown): Record<string, unknown> {
  return value && typeof value === "object" ? (value as Record<string, unknown>) : {};
}

function asTodoItems(value: unknown): TodoItem[] {
  return Array.isArray(value) ? value.map((item) => asRecord(item) as unknown as TodoItem) : [];
}

function asMailItems(value: unknown): MailItem[] {
  return Array.isArray(value) ? value.map((item) => asRecord(item) as unknown as MailItem) : [];
}

function priorityLabel(priority?: string) {
  switch ((priority ?? "").toLowerCase()) {
    case "high":
      return "High";
    case "medium":
      return "Medium";
    case "low":
      return "Low";
    default:
      return priority ?? "-";
  }
}

export default function App() {
  const navigate = useNavigate();
  const { locale, setLocale, t, formatDate, formatDateTime } = useI18n();
  const copy = pageCopy[locale];
  const auth = useAuth();
  const assistants = useAssistants();
  const conversation = useConversation({
    userId: auth.context?.user_id ?? null,
    assistantInstances: assistants.instances,
  });
  const connectors = useConnectors();
  const queue = useQueue();
  const admin = useAdmin();
  const [draftTitle, setDraftTitle] = useState("Inbox follow-up");
  const [draftMessage, setDraftMessage] = useState("remember: prioritize executive inbox");
  const [mailSenderFilter, setMailSenderFilter] = useState("");
  const [mailSubjectFilter, setMailSubjectFilter] = useState("");
  const [mailDateFilter, setMailDateFilter] = useState("");
  const [selectedMailId, setSelectedMailId] = useState<string | null>(null);
  const [taskActionMessage, setTaskActionMessage] = useState<string | null>(null);
  const [mailWorkbench, setMailWorkbench] = useState<MailWorkbench | null>(null);
  const [replyTone, setReplyTone] = useState<ReplyTone>("formal");
  const [conversationActionMessage, setConversationActionMessage] = useState<string | null>(null);
  const [showOnlyHighPriorityUnread, setShowOnlyHighPriorityUnread] = useState(false);
  const [completedMailIds, setCompletedMailIds] = useState<string[]>([]);
  const [assistantTasks, setAssistantTasks] = useState<AssistantTask[]>([]);

  const dashboardCards = useMemo(
    () => [
      [t("dashboard.authEyebrow"), auth.demo ? t("dashboard.authDemoReady") : t("dashboard.authLive"), auth.context ? t("dashboard.authSignedIn", { name: auth.context.display_name }) : t("dashboard.authOffline")],
      [t("dashboard.assistantsEyebrow"), t("dashboard.assistantsTitle", { count: assistants.catalog.length }), t("dashboard.assistantsBody", { count: assistants.instances.length })],
      [t("dashboard.conversationEyebrow"), t("dashboard.conversationTitle", { count: conversation.conversations.length }), t("dashboard.conversationBody", { count: conversation.memories.length })],
      [t("dashboard.governanceEyebrow"), t("dashboard.governanceTitle", { count: admin.summary?.cards.pending_approvals ?? admin.approvals.filter((item) => item.status === "pending").length }), t("dashboard.governanceBody", { count: admin.auditLogs.length })],
      [t("dashboard.queueEyebrow"), t("dashboard.queueTitle", { count: queue.dashboard?.cards.queue_depth ?? 0 }), t("dashboard.queueBody", { count: queue.dashboard?.cards.processed_per_minute ?? 0 })],
    ],
    [admin.approvals, admin.auditLogs.length, admin.summary, assistants.catalog.length, assistants.instances.length, auth.context, auth.demo, conversation.conversations.length, conversation.memories.length, queue.dashboard, t],
  );
  const queueMetrics = admin.summary?.queue_metrics ?? queue.dashboard?.metrics ?? [];
  const walkthroughSteps = copy.steps;
  const mvpSummary =
    "Assistant、conversation、connector 與 queue 流程已可支援 MVP 展示。目前前端已涵蓋 auth fallback、assistant catalog、conversation threads、connector sync、task snapshots、briefing views、notifications，以及在後端服務不可用時仍可運作的 admin queue dashboard。";
  const taskPayload = asRecord(connectors.taskSnapshot?.payload);
  const briefingPayload = asRecord(connectors.briefingSnapshot?.payload);
  const taskItems = asTodoItems(taskPayload.tasks);
  const unreadMessages = asMailItems(taskPayload.messages);
  const briefingTodos = asTodoItems(briefingPayload.today_todos);
  const briefingMessages = asMailItems(briefingPayload.messages);
  const displayedMessages = unreadMessages.length > 0 ? unreadMessages : briefingMessages;
  const activeMessages = displayedMessages.filter((message) => !completedMailIds.includes(message.id));

  function priorityForMessage(messageId?: string | null) {
    const matchedTask =
      taskItems.find((task) => task.source_message_id === messageId) ??
      briefingTodos.find((task) => task.source_message_id === messageId);
    return matchedTask?.priority ?? "medium";
  }

  function isHighPriorityMessage(message: MailItem) {
    return priorityForMessage(message.id).toLowerCase() === "high";
  }

  const filteredMessages = useMemo(() => {
    return activeMessages.filter((message) => {
      const senderMatch =
        !mailSenderFilter ||
        message.from.toLowerCase().includes(mailSenderFilter.toLowerCase());
      const subjectMatch =
        !mailSubjectFilter ||
        message.subject.toLowerCase().includes(mailSubjectFilter.toLowerCase());
      const dateMatch =
        !mailDateFilter ||
        (message.received_at ? message.received_at.slice(0, 10) === mailDateFilter : false);
      return senderMatch && subjectMatch && dateMatch;
    });
  }, [activeMessages, mailDateFilter, mailSenderFilter, mailSubjectFilter]);
  const selectedMail =
    filteredMessages.find((message) => message.id === selectedMailId) ??
    filteredMessages[0] ??
    null;
  const connectorPreviewMessages = useMemo(
    () =>
      (showOnlyHighPriorityUnread
        ? activeMessages.filter((message) => isHighPriorityMessage(message))
        : activeMessages
      ).slice(0, 4),
    [activeMessages, showOnlyHighPriorityUnread],
  );

  function buildMailPrompt(message: MailItem) {
    return `Please help me process this unread email into today's action plan.\nFrom: ${message.from}\nSubject: ${message.subject}\nReceived: ${message.received_at ?? "-"}\nSnippet: ${message.snippet ?? "-"}`;
  }

  function buildReplyDraft(message: MailWorkbench, tone: ReplyTone) {
    const signoff = auth.context?.display_name ?? "Althea user";

    switch (tone) {
      case "warm":
        return `Subject: Re: ${message.subject}\n\nHi,\n\nThanks for sending this over. I have reviewed the note and will take care of the follow-up today.\n\nMy current plan is:\n- review the request in detail\n- respond on the key decisions first\n- confirm any blockers once I finish the pass\n\nIf there is anything especially urgent, feel free to flag it and I will prioritize it.\n\nBest,\n${signoff}`;
      case "concise":
        return `Subject: Re: ${message.subject}\n\nHi,\n\nReceived. I am reviewing this now and will follow up today.\n\nMain actions:\n- review the request\n- reply on decisions\n- confirm blockers if any\n\nBest,\n${signoff}`;
      default:
        return `Subject: Re: ${message.subject}\n\nHello,\n\nThank you for your message. I have reviewed the request and will proceed with the follow-up today.\n\nMy next steps are:\n1. review the request in detail\n2. respond on the required decisions or updates\n3. confirm any blockers or dependencies after review\n\nPlease let me know if this should be prioritized against other items.\n\nRegards,\n${signoff}`;
    }
  }

  function openMailInWorkbench(message: MailItem, titlePrefix = "Mail follow-up") {
    setSelectedMailId(message.id);
    setMailWorkbench({
      id: message.id,
      subject: message.subject,
      from: message.from,
      snippet: message.snippet,
      received_at: message.received_at ?? null,
    });
    setDraftTitle(`${titlePrefix}: ${message.subject}`);
    setDraftMessage(buildMailPrompt(message));
    setConversationActionMessage(null);
    navigate("/conversation");
  }

  async function copyReplyDraft() {
    if (!draftMessage.trim()) {
      setConversationActionMessage("No draft text available to copy.");
      return;
    }

    try {
      await navigator.clipboard.writeText(draftMessage);
      setConversationActionMessage("Reply draft copied to clipboard.");
    } catch {
      setConversationActionMessage("Copy failed. Please copy the draft manually.");
    }
  }

  function markMailCompleted() {
    if (!mailWorkbench) {
      return;
    }

    setCompletedMailIds((current) =>
      current.includes(mailWorkbench.id) ? current : [...current, mailWorkbench.id],
    );
    setAssistantTasks((current) =>
      current.map((task) =>
        task.source_message_id === mailWorkbench.id ? { ...task, status: "completed" } : task,
      ),
    );
    setConversationActionMessage(`Marked complete: ${mailWorkbench.subject}`);
    setTaskActionMessage(`Completed mail workflow: ${mailWorkbench.subject}`);
    setSelectedMailId(null);
    setMailWorkbench(null);
  }

  function convertMailToAssistantTask(message: MailItem) {
    const existingTask = assistantTasks.find((task) => task.source_message_id === message.id);
    if (existingTask) {
      setTaskActionMessage(`Already linked to assistant task: ${existingTask.title}`);
      navigate("/my-assistants");
      return;
    }

    const assistantDisplayName =
      assistants.instances[0]?.display_name ?? "Inbox triage assistant";
    const task: AssistantTask = {
      id: `assistant-task-${message.id}`,
      title: `Follow up: ${message.subject}`,
      assistant_display_name: assistantDisplayName,
      source_message_id: message.id,
      priority: priorityForMessage(message.id),
      summary: message.snippet ?? "Unread Gmail converted into assistant task.",
      created_at: new Date().toISOString(),
      status: "open",
    };

    setAssistantTasks((current) => [task, ...current]);
    setTaskActionMessage(`Converted to assistant task: ${task.title}`);
    navigate("/my-assistants");
  }

  function unreadCountForAccount(accountId: string, provider: string) {
    const lastSyncPayload = connectors.lastSyncResult?.account.id === accountId
      ? asRecord(connectors.lastSyncResult.task_snapshot.payload)
      : null;
    const payload = lastSyncPayload ?? taskPayload;
    if (provider !== "gmail") {
      return null;
    }
    const value = payload.unread_count;
    return typeof value === "number" ? value : 0;
  }

  function syncFreshness(lastSyncFinishedAt?: string | null) {
    if (!lastSyncFinishedAt) {
      return { label: "Not synced yet", tone: "status-stale" };
    }
    const diffMs = Date.now() - new Date(lastSyncFinishedAt).getTime();
    const diffMinutes = Math.max(0, Math.round(diffMs / 60000));
    if (diffMinutes <= 30) {
      return { label: `Fresh ${diffMinutes}m ago`, tone: "status-fresh" };
    }
    if (diffMinutes <= 180) {
      return { label: `Updated ${diffMinutes}m ago`, tone: "status-warm" };
    }
    return { label: `Stale ${Math.round(diffMinutes / 60)}h ago`, tone: "status-stale" };
  }

  return (
    <div className="app-shell">
      <div className="layout-shell">
        <aside className="sidebar-rail">
          <section className="hero sidebar-brand sidebar-unified">
            <div>
              <p className="eyebrow">Althea Web</p>
              <h1 className="sidebar-title">Althea</h1>
              <p className="sidebar-lede">MVP showcase</p>
            </div>

            <label className="locale-switcher">
              <span>{t("app.localeLabel")}</span>
              <select value={locale} onChange={(event) => setLocale(event.target.value as typeof locale)}>
                <option value="en">{t("app.localeOptions.en")}</option>
                <option value="zh-TW">{t("app.localeOptions.zh-TW")}</option>
                <option value="zh-CN">{t("app.localeOptions.zh-CN")}</option>
              </select>
            </label>

            <div className="sidebar-meta subtle">
              <strong>{auth.loading ? t("auth.loading") : auth.context ? t("auth.signedInAs", { name: auth.context.display_name }) : t("auth.notSignedIn")}</strong>
              <p>{auth.demo ? t("auth.demoMode") : t("dashboard.authLive")}</p>
            </div>
            <div className="stack sidebar-actions">
              {auth.context ? (
                <button onClick={() => void auth.logout()}>{t("auth.logout")}</button>
              ) : (
                <button onClick={() => void auth.loginWithGoogle()}>{t("auth.loginWithGoogle")}</button>
              )}
            </div>

            <div className="sidebar-summary">
              <p className="eyebrow">MVP</p>
              <p className="sidebar-summary-copy">{mvpSummary}</p>
            </div>
          </section>
        </aside>

        <main className="main-stage">
          <nav className="nav-grid stage-nav">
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
            <Route path="/" element={<div className="stack compact-home"><section className="panel dashboard-hero"><div><p className="eyebrow">{copy.demoStory}</p><h2>{copy.dashboardLead}</h2><p className="compact-copy">{copy.dashboardBody}</p></div><div className="hero-kpis compact-kpis"><div className="kpi-card"><span>{t("nav.assistants")}</span><strong>{assistants.catalog.length}</strong></div><div className="kpi-card"><span>{t("nav.conversation")}</span><strong>{conversation.conversations.length}</strong></div><div className="kpi-card"><span>{copy.queueHealth}</span><strong>{queue.dashboard?.cards.failed_jobs ?? 0} failed</strong></div><div className="kpi-card"><span>{t("nav.notifications")}</span><strong>{connectors.notifications.length}</strong></div></div></section><div className="grid compact-grid">{dashboardCards.map(([eyebrow, title, body]) => <article key={title} className="panel compact-panel"><p className="eyebrow">{eyebrow}</p><h3>{title}</h3><p className="compact-copy">{body}</p></article>)}<article className="panel compact-panel"><p className="eyebrow">{copy.walkthrough}</p><h3>{t("dashboard.auditTitle")}</h3><ol className="walkthrough-list compact-list">{walkthroughSteps.map((step) => <li key={step}>{step}</li>)}</ol></article></div></div>} />
            <Route path="/assistants" element={<PageShell title={t("nav.assistants")} actions={<button onClick={() => void assistants.refresh()}>{copy.refresh}</button>}><div className="stack">{assistants.catalog.map((item) => <article key={item.id} className="panel subtle"><h3>{item.name}</h3><p>{item.summary}</p><p>{getAssistantWorkTypeLabel(item.work_type)} | {getAssistantCapabilityLabel(item.capability_level)}</p><button onClick={() => void assistants.create({ assistantDefinitionId: item.id, assistantVersionId: assistants.details[item.id]?.default_version?.id ?? "", displayName: `${item.name} Demo` })} disabled={!assistants.details[item.id]?.default_version}>{copy.create}</button></article>)}</div></PageShell>} />
            <Route path="/my-assistants" element={<PageShell title={copy.assistantInstances}><div className="stack">{assistants.instances.map((item) => <article key={item.id} className="panel subtle"><h3>{item.display_name}</h3><p>{item.status}</p><button onClick={() => void assistants.suspend(item.id)}>{copy.revoke}</button></article>)}<article className="panel subtle"><div className="panel-header"><h3>Assistant tasks</h3><span className="status-chip">{assistantTasks.length} linked</span></div><div className="stack">{assistantTasks.length > 0 ? assistantTasks.map((task) => <div key={task.id} className="mail-card"><div className="row spread"><strong>{task.title}</strong><span className="status-chip">{task.status}</span></div><p>{task.assistant_display_name}</p><small>{`${priorityLabel(task.priority)} priority | ${formatDateTime(task.created_at)}`}</small><p>{task.summary}</p></div>) : <p>No mail has been converted into an assistant task yet.</p>}</div></article></div></PageShell>} />
            <Route path="/conversation" element={<PageShell title={t("nav.conversation")} actions={<><button onClick={() => void conversation.create(draftTitle, assistants.instances[0]?.id ?? null)}>{copy.create}</button><button onClick={() => void conversation.refresh()}>{copy.refresh}</button></>}><div className="grid"><article className="panel subtle"><h3>{copy.timeline}</h3><input value={draftTitle} onChange={(event) => setDraftTitle(event.target.value)} /><div className="stack">{conversation.conversations.map((item) => <button key={item.id} onClick={() => void conversation.selectConversation(item.id)}>{item.title} | {formatDateTime(item.updated_at)}</button>)}</div></article><article className="panel subtle"><h3>{copy.conversationSummary}</h3>{mailWorkbench ? <div className="briefing-card"><div className="row spread"><strong>{mailWorkbench.subject}</strong><span className="status-chip">Mail source</span></div><p>{mailWorkbench.from}</p><small>{mailWorkbench.received_at ? formatDateTime(mailWorkbench.received_at) : "-"}</small><p>{mailWorkbench.snippet ?? "-"}</p><div className="stack"><div className="row tone-row"><button className={replyTone === "formal" ? "primary-button" : ""} onClick={() => setReplyTone("formal")}>Formal</button><button className={replyTone === "warm" ? "primary-button" : ""} onClick={() => setReplyTone("warm")}>Warm</button><button className={replyTone === "concise" ? "primary-button" : ""} onClick={() => setReplyTone("concise")}>Concise</button></div><button onClick={() => setDraftMessage(buildReplyDraft(mailWorkbench, replyTone))}>{`Generate ${replyTone} reply draft`}</button><div className="row"><button onClick={() => void copyReplyDraft()}>Copy reply draft</button><button onClick={markMailCompleted}>Mark complete</button></div></div></div> : null}<p>{conversation.detail?.summary?.summary ?? "-"}</p><textarea value={draftMessage} onChange={(event) => setDraftMessage(event.target.value)} rows={4} /><div className="row"><button onClick={() => void conversation.sendMessage(draftMessage)} disabled={!conversation.selectedConversationId}>{copy.send}</button>{mailWorkbench ? <button onClick={() => setMailWorkbench(null)}>Clear mail context</button> : null}</div>{conversationActionMessage ? <p className="subtle">{conversationActionMessage}</p> : null}<div className="stack">{conversation.detail?.events.map((event) => <div key={event.id}><strong>{event.actor_type}</strong><p>{event.content.text ?? "-"}</p><small>{formatDateTime(event.created_at)}</small></div>)}</div></article><article className="panel subtle"><h3>{copy.memories}</h3><div className="stack">{conversation.memories.map((memory) => <div key={memory.id}><strong>{memory.memory_key}</strong><p>{memory.memory_text}</p></div>)}</div></article></div></PageShell>} />
            <Route path="/connectors" element={<PageShell title={t("nav.connectors")} actions={<button onClick={() => void connectors.refresh()}>{copy.refresh}</button>}><div className="grid connectors-grid"><article className="panel subtle"><h3>{t("nav.connectors")}</h3><div className="stack">{connectors.providers.map((provider) => <button key={provider.provider} onClick={() => void connectors.authorize(provider.provider)}>{provider.display_name}</button>)}</div></article><article className="panel subtle"><h3>Gmail capture</h3><div className="stack">{connectors.accounts.map((account) => { const freshness = syncFreshness(account.sync_state?.last_sync_finished_at); const unreadCount = unreadCountForAccount(account.id, account.provider); return <div key={account.id} className="mail-card"><div className="row spread"><strong>{account.label}</strong><div className="row">{typeof unreadCount === "number" ? <span className="status-chip unread-badge">{unreadCount} unread</span> : null}<span className={`status-chip ${freshness.tone}`}>{freshness.label}</span></div></div><p>{account.status} | {account.sync_state?.last_sync_status ?? "idle"}</p><small>{account.sync_state?.last_sync_finished_at ? `Last sync: ${formatDateTime(account.sync_state.last_sync_finished_at)}` : "No sync completed yet"}</small><div className="row"><button onClick={() => void connectors.sync(account.id)}>{account.provider === "gmail" ? "Fetch unread Gmail now" : copy.sync}</button><button onClick={() => void connectors.revoke(account.id)}>{copy.revoke}</button></div></div>; })}</div></article><article className="panel subtle"><div className="panel-header"><h3>Latest unread preview</h3><button className={showOnlyHighPriorityUnread ? "primary-button" : ""} onClick={() => setShowOnlyHighPriorityUnread((current) => !current)}>{showOnlyHighPriorityUnread ? "Showing high priority only" : "Only high-priority unread"}</button></div><div className="stack">{connectorPreviewMessages.length > 0 ? connectorPreviewMessages.map((message) => <div key={message.id} className="mail-card"><button className="mail-card-button" onClick={() => openMailInWorkbench(message)}><div className="row spread"><strong>{message.subject}</strong><span className="status-chip unread-badge">{priorityLabel(priorityForMessage(message.id))}</span></div><p>{message.from}</p><small>{message.received_at ? formatDateTime(message.received_at) : "-"}</small></button><div className="row"><button onClick={() => openMailInWorkbench(message)}>Open in conversation</button><button onClick={() => convertMailToAssistantTask(message)}>Convert to assistant task</button></div></div>) : <p>{showOnlyHighPriorityUnread ? "No high-priority unread Gmail available yet." : "No unread Gmail preview available yet."}</p>}</div>{connectors.lastSyncResult ? <div className="briefing-card"><strong>{connectors.lastSyncResult.account.label}</strong><p>{connectors.lastSyncResult.notification.body}</p><small>{`Queue job: ${connectors.lastSyncResult.job.status} / ${connectors.lastSyncResult.job.job_type}`}</small><small>{`Unread captured: ${String((connectors.lastSyncResult.task_snapshot.payload as Record<string, unknown>).unread_count ?? "-")}`}</small></div> : null}</article></div></PageShell>} />
            <Route path="/tasks" element={<PageShell title={copy.latestTasks}><div className="grid unread-workspace"><article className="panel subtle"><h3>Today&apos;s todo summary</h3><p>{connectors.taskSnapshot?.snapshot_date ? formatDate(connectors.taskSnapshot.snapshot_date) : "-"}</p><div className="stack">{taskItems.length > 0 ? taskItems.map((task, index) => <div key={`${task.source_message_id ?? "task"}-${index}`} className="mail-card"><div className="row spread"><strong>{task.title}</strong><span className="status-chip">{priorityLabel(task.priority)}</span></div><small>{task.source_message_id ? `Source: ${task.source_message_id}` : "Derived from synced unread mail"}</small><div className="row"><button onClick={() => { const sourceMail = activeMessages.find((message) => message.id === task.source_message_id) ?? selectedMail; if (sourceMail) { openMailInWorkbench(sourceMail, "Todo"); setTaskActionMessage(`Loaded into conversation workspace: ${sourceMail.subject}`); } else { void conversation.createFromTodo({ title: `Todo: ${task.title}`, content: `Please help me action this today: ${task.title}`, assistantInstanceId: assistants.instances[0]?.id ?? null }).then(() => setTaskActionMessage(`Added to conversation: ${task.title}`)).catch((error) => setTaskActionMessage(error instanceof Error ? error.message : "Failed to send todo to conversation")); } }}>Send to conversation</button><button onClick={() => void queue.enqueueTodo({ title: task.title, priority: task.priority ?? "medium", sourceMessageId: task.source_message_id ?? null, connectorAccountId: connectors.accounts[0]?.id ?? null }).then(() => setTaskActionMessage(`Queued todo: ${task.title}`)).catch((error) => setTaskActionMessage(error instanceof Error ? error.message : "Failed to queue todo"))}>Send to queue</button></div></div>) : <p>No task snapshot available yet.</p>}{taskActionMessage ? <p className="subtle">{taskActionMessage}</p> : null}</div></article><article className="panel subtle"><div className="panel-header"><h3>Unread Gmail</h3><span className="status-chip">{filteredMessages.length} items</span></div><div className="mail-filters"><input placeholder="Filter by sender" value={mailSenderFilter} onChange={(event) => setMailSenderFilter(event.target.value)} /><input placeholder="Filter by subject" value={mailSubjectFilter} onChange={(event) => setMailSubjectFilter(event.target.value)} /><input type="date" value={mailDateFilter} onChange={(event) => setMailDateFilter(event.target.value)} /></div><div className="stack">{filteredMessages.length > 0 ? filteredMessages.map((message) => <button key={message.id} className={`mail-card mail-card-button${selectedMail?.id === message.id ? " thread-card-active" : ""}`} onClick={() => { setSelectedMailId(message.id); setMailWorkbench({ id: message.id, subject: message.subject, from: message.from, snippet: message.snippet, received_at: message.received_at ?? null }); setDraftTitle(`Mail follow-up: ${message.subject}`); setDraftMessage(buildMailPrompt(message)); }}><div className="row spread"><strong>{message.subject}</strong><span className="status-chip">{message.unread ? "Unread" : "Read"}</span></div><p>{message.from}</p><small>{message.received_at ? formatDateTime(message.received_at) : "-"}</small></button>) : <p>No unread messages match the current filters.</p>}</div></article><article className="panel subtle"><h3>Message detail</h3>{selectedMail ? <div className="stack"><div className="briefing-card"><div className="row spread"><strong>{selectedMail.subject}</strong><span className="status-chip">{priorityLabel(priorityForMessage(selectedMail.id))}</span></div><p>{selectedMail.from}</p><small>{selectedMail.received_at ? formatDateTime(selectedMail.received_at) : "-"}</small><p>{selectedMail.snippet ?? "-"}</p><div className="row"><button onClick={() => { openMailInWorkbench(selectedMail); setTaskActionMessage(`Loaded into conversation workspace: ${selectedMail.subject}`); }}>Open in conversation workspace</button><button onClick={() => convertMailToAssistantTask(selectedMail)}>Convert to assistant task</button></div></div><div className="stack">{taskItems.filter((task) => !task.source_message_id || task.source_message_id === selectedMail.id).map((task, index) => <div key={`${selectedMail.id}-task-${index}`} className="mail-card"><div className="row spread"><strong>{task.title}</strong><span className="status-chip">{priorityLabel(task.priority)}</span></div><div className="row"><button onClick={() => { openMailInWorkbench(selectedMail); setTaskActionMessage(`Loaded into conversation workspace: ${selectedMail.subject}`); }}>Open in conversation</button><button onClick={() => void queue.enqueueTodo({ title: task.title, priority: task.priority ?? "medium", sourceMessageId: selectedMail.id, connectorAccountId: connectors.accounts[0]?.id ?? null }).then(() => setTaskActionMessage(`Queued follow-up for ${selectedMail.subject}`)).catch((error) => setTaskActionMessage(error instanceof Error ? error.message : "Failed to queue follow-up"))}>Queue follow-up</button></div></div>)}{assistantTasks.filter((task) => task.source_message_id === selectedMail.id).map((task) => <div key={task.id} className="mail-card"><div className="row spread"><strong>{task.title}</strong><span className="status-chip">{task.status}</span></div><p>{task.assistant_display_name}</p><small>{formatDateTime(task.created_at)}</small></div>)}</div></div> : <p>Select an unread Gmail message to inspect its summary.</p>}</article></div></PageShell>} />
            <Route path="/briefing" element={<PageShell title={copy.latestBriefing}><div className="grid task-briefing-grid"><article className="panel subtle"><h3>Today&apos;s briefing</h3><p>{connectors.briefingSnapshot?.snapshot_date ? formatDate(connectors.briefingSnapshot.snapshot_date) : "-"}</p><div className="briefing-card"><strong>{String(briefingPayload.label ?? "-")}</strong><p>{String(briefingPayload.briefing ?? "No briefing available yet.")}</p><small>{`Unread messages: ${String(briefingPayload.unread_count ?? displayedMessages.length)}`}</small></div></article><article className="panel subtle"><h3>Action checklist</h3><div className="stack">{briefingTodos.length > 0 ? briefingTodos.map((task, index) => <div key={`${task.source_message_id ?? "briefing-task"}-${index}`} className="mail-card"><div className="row spread"><strong>{task.title}</strong><span className="status-chip">{priorityLabel(task.priority)}</span></div><small>{task.source_message_id ? `Source: ${task.source_message_id}` : "Generated summary task"}</small></div>) : <p>No summarized actions available yet.</p>}</div></article></div></PageShell>} />
            <Route path="/notifications" element={<PageShell title={copy.latestNotifications}><div className="stack">{connectors.notifications.map((item) => <article key={item.id} className="panel subtle"><h3>{item.title}</h3><p>{item.body}</p><small>{formatDateTime(item.created_at)}</small></article>)}</div></PageShell>} />
            <Route path="/admin" element={<PageShell title={t("nav.admin")} actions={<><button onClick={() => void admin.refresh()}>{copy.refresh}</button><button onClick={() => void queue.updateSettings({ isPaused: !(queue.dashboard?.settings.is_paused ?? false), concurrency: queue.dashboard?.settings.concurrency ?? 2, rateLimitPerMinute: queue.dashboard?.settings.rate_limit_per_minute ?? 30 })}>{queue.dashboard?.settings.is_paused ? "Resume" : "Pause"}</button></>}><div className="grid"><article className="panel subtle"><h3>{copy.approvals}</h3><div className="stack">{admin.approvals.map((item) => <div key={item.id}><strong>{item.subject_type}</strong><p>{item.reason ?? "-"}</p><small>{formatDateTime(item.created_at)}</small>{item.status === "pending" ? <div className="row"><button onClick={() => void admin.decide(item.id, "approved")}>{copy.approve}</button><button onClick={() => void admin.decide(item.id, "rejected")}>{copy.reject}</button></div> : <p>{item.status}</p>}</div>)}</div></article><article className="panel subtle"><h3>{copy.auditLogs}</h3><div className="stack">{admin.auditLogs.map((item) => <div key={item.id}><strong>{item.action}</strong><p>{item.subject_type}</p><small>{formatDateTime(item.created_at)}</small></div>)}</div></article><article className="panel subtle"><h3>{copy.queueMetrics}</h3><MetricBars metrics={queueMetrics} formatDateTime={formatDateTime} /></article><article className="panel subtle"><h3>{copy.selectedJob}</h3><div className="stack">{(queue.dashboard?.recent_jobs ?? []).map((job) => <button key={job.id} onClick={() => void queue.selectJob(job.id)}>{job.job_type} | {job.status} | {formatDateTime(job.queued_at)}</button>)}<div className="relation-grid"><div><span>{copy.relationConnector}</span><strong>{queue.selectedJob?.connector_label ?? "-"}</strong></div><div><span>{copy.relationTask}</span><strong>{queue.selectedJob?.task_snapshot_date ? formatDate(queue.selectedJob.task_snapshot_date) : "-"}</strong></div><div><span>{copy.relationBriefing}</span><strong>{queue.selectedJob?.briefing_snapshot_date ? formatDate(queue.selectedJob.briefing_snapshot_date) : "-"}</strong></div><div><span>{copy.relationNotification}</span><strong>{queue.selectedJob?.notification_title ?? "-"}</strong></div></div><div className="stack subtle"><p>{copy.queueSettings}</p><div className="row spread"><span>Paused</span><strong>{String(queue.dashboard?.settings.is_paused ?? false)}</strong></div><div className="row spread"><span>Concurrency</span><strong>{queue.dashboard?.settings.concurrency ?? "-"}</strong></div><div className="row spread"><span>Rate limit</span><strong>{queue.dashboard?.settings.rate_limit_per_minute ?? "-"}</strong></div></div></div></article></div></PageShell>} />
          </Routes>
        </main>
      </div>
    </div>
  );
}
