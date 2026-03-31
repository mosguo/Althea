import { getStoredSessionToken } from "./auth";
import { getDemoConnectorStrings } from "./demo-content";

const API_BASE = import.meta.env.VITE_API_BASE_URL ?? "http://127.0.0.1:3000/api";
const DEMO_MODE = (import.meta.env.VITE_DEMO_AUTH ?? "true").toLowerCase() === "true";

export type ConnectorProvider = {
  provider: string;
  display_name: string;
  enabled: boolean;
};

export type ConnectorAccount = {
  id: string;
  provider: string;
  label: string;
  status: string;
  provider_account_id: string | null;
  last_authorized_at: string | null;
  revoked_at: string | null;
  sync_state: {
    last_sync_status: string;
    last_sync_started_at: string | null;
    last_sync_finished_at: string | null;
    last_error: string | null;
  } | null;
};

export type Snapshot = {
  id: string;
  snapshot_date: string;
  payload: Record<string, unknown>;
  generated_at: string;
};

export type NotificationMessage = {
  id: string;
  title: string;
  body: string;
  category: string;
  status: string;
  created_at: string;
};

export type SyncResult = {
  account: ConnectorAccount;
  task_snapshot: Snapshot;
  briefing_snapshot: Snapshot;
  notification: NotificationMessage;
  job: {
    id: string;
    job_type: string;
    status: string;
    queue_name: string;
    queued_at: string;
    finished_at: string | null;
  };
  audit_log: {
    id: string;
    action: string;
    subject_type: string;
    created_at: string;
    metadata: Record<string, unknown>;
  };
};

function authHeaders() {
  const token = getStoredSessionToken();
  return token ? { "x-session-token": token } : undefined;
}

let demoAccounts: ConnectorAccount[] = [
  {
    id: "connector-demo-gmail",
    provider: "gmail",
    label: getDemoConnectorStrings("gmail").label,
    status: "active",
    provider_account_id: "demo-gmail-account",
    last_authorized_at: "2026-03-31T08:00:00.000Z",
    revoked_at: null,
    sync_state: {
      last_sync_status: "success",
      last_sync_started_at: "2026-03-31T08:20:00.000Z",
      last_sync_finished_at: "2026-03-31T08:21:00.000Z",
      last_error: null,
    },
  },
  {
    id: "connector-demo-outlook",
    provider: "outlook",
    label: getDemoConnectorStrings("outlook").label,
    status: "active",
    provider_account_id: "demo-outlook-account",
    last_authorized_at: "2026-03-31T07:30:00.000Z",
    revoked_at: null,
    sync_state: {
      last_sync_status: "idle",
      last_sync_started_at: null,
      last_sync_finished_at: null,
      last_error: null,
    },
  },
];

let demoTaskSnapshot: Snapshot | null = {
  id: "task-snapshot-demo-1",
  snapshot_date: "2026-03-31",
  generated_at: "2026-03-31T08:21:00.000Z",
  payload: {
    provider: "gmail",
    label: getDemoConnectorStrings("gmail").label,
    source: "demo_generated",
    unread_count: 3,
    tasks: [
      { title: getDemoConnectorStrings("gmail").tasks[0], priority: "high", source_message_id: "demo-msg-1" },
      { title: getDemoConnectorStrings("gmail").tasks[1], priority: "medium", source_message_id: "demo-msg-2" },
      { title: getDemoConnectorStrings("gmail").tasks[2], priority: "low", source_message_id: "demo-msg-3" },
    ],
    messages: [
      {
        id: "demo-msg-1",
        thread_id: "demo-thread-1",
        subject: "Board pack approval needed today",
        from: "CEO Office <ceo@example.com>",
        snippet: "Please confirm the board pack edits before noon.",
        received_at: "2026-03-31T07:40:00.000Z",
        unread: true,
      },
      {
        id: "demo-msg-2",
        thread_id: "demo-thread-2",
        subject: "Finance follow-up on Q2 numbers",
        from: "Finance Team <finance@example.com>",
        snippet: "Need your review on the updated assumptions.",
        received_at: "2026-03-31T06:20:00.000Z",
        unread: true,
      },
      {
        id: "demo-msg-3",
        thread_id: "demo-thread-3",
        subject: "Newsletter digest",
        from: "Product News <news@example.com>",
        snippet: "Latest updates from your subscribed tools.",
        received_at: "2026-03-31T05:50:00.000Z",
        unread: true,
      },
    ],
  },
};

let demoBriefingSnapshot: Snapshot | null = {
  id: "briefing-snapshot-demo-1",
  snapshot_date: "2026-03-31",
  generated_at: "2026-03-31T08:21:00.000Z",
  payload: {
    provider: "gmail",
    label: getDemoConnectorStrings("gmail").label,
    source: "demo_generated",
    briefing: getDemoConnectorStrings("gmail").briefing,
    unread_count: 3,
    today_todos: [
      { title: getDemoConnectorStrings("gmail").tasks[0], priority: "high", source_message_id: "demo-msg-1" },
      { title: getDemoConnectorStrings("gmail").tasks[1], priority: "medium", source_message_id: "demo-msg-2" },
      { title: getDemoConnectorStrings("gmail").tasks[2], priority: "low", source_message_id: "demo-msg-3" },
    ],
    messages: demoTaskSnapshot?.payload.messages,
  },
};

let demoNotifications: NotificationMessage[] = [
  {
    id: "notification-demo-1",
    title: getDemoConnectorStrings("gmail").notificationTitle,
    body: getDemoConnectorStrings("gmail").notificationBody,
    category: "briefing",
    status: "unread",
    created_at: "2026-03-31T08:21:00.000Z",
  },
];

export async function fetchConnectorProviders(): Promise<ConnectorProvider[]> {
  try {
    const response = await fetch(`${API_BASE}/connectors/providers`, {
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`connector providers failed: ${response.status}`);
    }
    return (await response.json()) as ConnectorProvider[];
  } catch {
    return [
      { provider: "gmail", display_name: "Gmail", enabled: false },
      { provider: "outlook", display_name: "Outlook", enabled: false },
    ];
  }
}

export async function fetchConnectorAccounts(): Promise<ConnectorAccount[]> {
  if (!getStoredSessionToken() && DEMO_MODE) {
    return demoAccounts;
  }

  try {
    const response = await fetch(`${API_BASE}/connectors`, {
      headers: authHeaders(),
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`connector accounts failed: ${response.status}`);
    }
    return (await response.json()) as ConnectorAccount[];
  } catch {
    return DEMO_MODE ? demoAccounts : [];
  }
}

export async function fetchLatestTaskSnapshot(): Promise<Snapshot | null> {
  if (!getStoredSessionToken() && DEMO_MODE) {
    return demoTaskSnapshot;
  }

  try {
    const response = await fetch(`${API_BASE}/connectors/tasks/latest`, {
      headers: authHeaders(),
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`task snapshot failed: ${response.status}`);
    }
    return (await response.json()) as Snapshot | null;
  } catch {
    return DEMO_MODE ? demoTaskSnapshot : null;
  }
}

export async function fetchLatestBriefingSnapshot(): Promise<Snapshot | null> {
  if (!getStoredSessionToken() && DEMO_MODE) {
    return demoBriefingSnapshot;
  }

  try {
    const response = await fetch(`${API_BASE}/connectors/briefing/latest`, {
      headers: authHeaders(),
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`briefing snapshot failed: ${response.status}`);
    }
    return (await response.json()) as Snapshot | null;
  } catch {
    return DEMO_MODE ? demoBriefingSnapshot : null;
  }
}

export async function fetchNotifications(): Promise<NotificationMessage[]> {
  if (!getStoredSessionToken() && DEMO_MODE) {
    return demoNotifications;
  }

  try {
    const response = await fetch(`${API_BASE}/connectors/notifications`, {
      headers: authHeaders(),
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`notifications failed: ${response.status}`);
    }
    return (await response.json()) as NotificationMessage[];
  } catch {
    return DEMO_MODE ? demoNotifications : [];
  }
}

export async function beginConnectorAuthorization(provider: string): Promise<string | null> {
  try {
    const response = await fetch(`${API_BASE}/connectors/authorize`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        ...(authHeaders() ?? {}),
      },
      body: JSON.stringify({
        provider,
        redirect_uri: window.location.origin,
      }),
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`authorize connector failed: ${response.status}`);
    }
    const payload = (await response.json()) as { authorization_url: string };
    return payload.authorization_url;
  } catch {
    return null;
  }
}

export async function syncConnectorAccount(connectorAccountId: string): Promise<SyncResult> {
  try {
    const response = await fetch(`${API_BASE}/connectors/${connectorAccountId}/sync`, {
      method: "POST",
      headers: authHeaders(),
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`sync connector failed: ${response.status}`);
    }
    return (await response.json()) as SyncResult;
  } catch {
    if (!DEMO_MODE) {
      throw new Error("sync connector failed");
    }
    const account = demoAccounts.find((item) => item.id === connectorAccountId);
    if (!account) {
      throw new Error("connector account not found");
    }
    const now = new Date().toISOString();
    const demoStrings = getDemoConnectorStrings(account.provider as "gmail" | "outlook");
    const syncResult: SyncResult = {
      account: {
        ...account,
        sync_state: {
          last_sync_status: "success",
          last_sync_started_at: now,
          last_sync_finished_at: now,
          last_error: null,
        },
      },
      task_snapshot: {
        id: `task-snapshot-${connectorAccountId}`,
        snapshot_date: now.slice(0, 10),
        generated_at: now,
        payload: {
          provider: account.provider,
          label: account.label,
          source: "demo_generated",
          unread_count: 3,
          tasks: [
            { title: demoStrings.tasks[0], priority: "high", source_message_id: "demo-msg-1" },
            { title: demoStrings.tasks[1], priority: "medium", source_message_id: "demo-msg-2" },
            { title: demoStrings.tasks[2], priority: "low", source_message_id: "demo-msg-3" },
          ],
          messages: [
            {
              id: "demo-msg-1",
              thread_id: "demo-thread-1",
              subject: demoStrings.tasks[0],
              from: `${account.label}`,
              snippet: "Actionable unread email extracted during demo sync.",
              received_at: now,
              unread: true,
            },
            {
              id: "demo-msg-2",
              thread_id: "demo-thread-2",
              subject: demoStrings.tasks[1],
              from: `${account.label}`,
              snippet: "Follow-up item inferred from unread mail.",
              received_at: now,
              unread: true,
            },
          ],
        },
      },
      briefing_snapshot: {
        id: `briefing-snapshot-${connectorAccountId}`,
        snapshot_date: now.slice(0, 10),
        generated_at: now,
        payload: {
          provider: account.provider,
          label: account.label,
          source: "demo_generated",
          briefing: demoStrings.briefing,
          unread_count: 3,
          today_todos: [
            { title: demoStrings.tasks[0], priority: "high", source_message_id: "demo-msg-1" },
            { title: demoStrings.tasks[1], priority: "medium", source_message_id: "demo-msg-2" },
            { title: demoStrings.tasks[2], priority: "low", source_message_id: "demo-msg-3" },
          ],
        },
      },
      notification: {
        id: `notification-${connectorAccountId}`,
        title: demoStrings.notificationTitle,
        body: demoStrings.notificationBody,
        category: "briefing",
        status: "unread",
        created_at: now,
      },
      job: {
        id: `job-${connectorAccountId}`,
        job_type: "connector_sync",
        status: "completed",
        queue_name: "default",
        queued_at: now,
        finished_at: now,
      },
      audit_log: {
        id: `audit-${connectorAccountId}`,
        action: "connector.sync.completed",
        subject_type: "connector_account",
        created_at: now,
        metadata: {
          provider: account.provider,
          label: account.label,
          source: "demo-fallback",
        },
      },
    };

    demoAccounts = demoAccounts.map((item) =>
      item.id === connectorAccountId ? syncResult.account : item,
    );
    demoTaskSnapshot = syncResult.task_snapshot;
    demoBriefingSnapshot = syncResult.briefing_snapshot;
    demoNotifications = [syncResult.notification, ...demoNotifications];
    return syncResult;
  }
}

export async function revokeConnectorAccount(connectorAccountId: string): Promise<ConnectorAccount> {
  try {
    const response = await fetch(`${API_BASE}/connectors/${connectorAccountId}/revoke`, {
      method: "PATCH",
      headers: authHeaders(),
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`revoke connector failed: ${response.status}`);
    }
    return (await response.json()) as ConnectorAccount;
  } catch {
    if (!DEMO_MODE) {
      throw new Error("revoke connector failed");
    }
    const account = demoAccounts.find((item) => item.id === connectorAccountId);
    if (!account) {
      throw new Error("connector account not found");
    }
    const revoked = {
      ...account,
      status: "revoked",
      revoked_at: new Date().toISOString(),
      sync_state: {
        last_sync_status: "revoked",
        last_sync_started_at: account.sync_state?.last_sync_started_at ?? null,
        last_sync_finished_at: account.sync_state?.last_sync_finished_at ?? null,
        last_error: "connector revoked by user",
      },
    };
    demoAccounts = demoAccounts.map((item) =>
      item.id === connectorAccountId ? revoked : item,
    );
    return revoked;
  }
}
