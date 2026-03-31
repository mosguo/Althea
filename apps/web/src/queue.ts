import { getStoredSessionToken } from "./auth";

const API_BASE = import.meta.env.VITE_API_BASE_URL ?? "http://127.0.0.1:3000/api";
const DEMO_MODE = (import.meta.env.VITE_DEMO_AUTH ?? "true").toLowerCase() === "true";

export type QueueDashboard = {
  settings: {
    queue_name: string;
    is_paused: boolean;
    concurrency: number;
    rate_limit_per_minute: number;
  };
  cards: {
    queue_depth: number;
    running_jobs: number;
    failed_jobs: number;
    processed_per_minute: number;
  };
  metrics: Array<{
    metric_name: string;
    metric_value: number;
    recorded_at: string;
  }>;
  recent_jobs: Array<{
    id: string;
    job_type: string;
    status: string;
    queue_name: string;
    attempts: number;
    priority: number;
    queued_at: string;
    finished_at: string | null;
  }>;
};

export type JobRelations = {
  job_id: string;
  job_type: string;
  status: string;
  queue_name: string;
  connector_account_id: string | null;
  connector_label: string | null;
  task_snapshot_id: string | null;
  task_snapshot_date: string | null;
  briefing_snapshot_id: string | null;
  briefing_snapshot_date: string | null;
  notification_message_id: string | null;
  notification_title: string | null;
};

export type EnqueueJobRequest = {
  organization_id?: string | null;
  user_id?: string | null;
  connector_account_id?: string | null;
  job_type: string;
  queue_name: string;
  payload: Record<string, unknown>;
  priority: number;
};

function authHeaders() {
  const token = getStoredSessionToken();
  return token ? { "x-session-token": token } : undefined;
}

const demoDashboard: QueueDashboard = {
  settings: {
    queue_name: "default",
    is_paused: false,
    concurrency: 2,
    rate_limit_per_minute: 30,
  },
  cards: {
    queue_depth: 1,
    running_jobs: 0,
    failed_jobs: 1,
    processed_per_minute: 4,
  },
  metrics: [
    {
      metric_name: "processed_per_minute",
      metric_value: 4,
      recorded_at: "2026-03-31T09:00:00.000Z",
    },
    {
      metric_name: "queue_depth",
      metric_value: 1,
      recorded_at: "2026-03-31T09:01:00.000Z",
    },
  ],
  recent_jobs: [
    {
      id: "job-demo-1",
      job_type: "connector_sync",
      status: "completed",
      queue_name: "default",
      attempts: 1,
      priority: 50,
      queued_at: "2026-03-31T08:55:00.000Z",
      finished_at: "2026-03-31T08:56:00.000Z",
    },
    {
      id: "job-demo-2",
      job_type: "notification_dispatch",
      status: "failed",
      queue_name: "default",
      attempts: 3,
      priority: 80,
      queued_at: "2026-03-31T08:40:00.000Z",
      finished_at: "2026-03-31T08:42:00.000Z",
    },
  ],
};

const demoRelations: Record<string, JobRelations> = {
  "job-demo-1": {
    job_id: "job-demo-1",
    job_type: "connector_sync",
    status: "completed",
    queue_name: "default",
    connector_account_id: "connector-demo-gmail",
    connector_label: "Executive Gmail",
    task_snapshot_id: "task-snapshot-demo-1",
    task_snapshot_date: "2026-03-31",
    briefing_snapshot_id: "briefing-snapshot-demo-1",
    briefing_snapshot_date: "2026-03-31",
    notification_message_id: "notification-demo-1",
    notification_title: "GMAIL sync complete",
  },
  "job-demo-2": {
    job_id: "job-demo-2",
    job_type: "notification_dispatch",
    status: "failed",
    queue_name: "default",
    connector_account_id: null,
    connector_label: null,
    task_snapshot_id: null,
    task_snapshot_date: null,
    briefing_snapshot_id: null,
    briefing_snapshot_date: null,
    notification_message_id: "notification-demo-1",
    notification_title: "GMAIL sync complete",
  },
};

export async function fetchQueueDashboard(queueName = "default"): Promise<QueueDashboard> {
  if (!getStoredSessionToken() && DEMO_MODE) {
    return demoDashboard;
  }

  try {
    const response = await fetch(`${API_BASE}/queue/dashboard/${queueName}`, {
      headers: authHeaders(),
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`queue dashboard failed: ${response.status}`);
    }
    return (await response.json()) as QueueDashboard;
  } catch {
    return demoDashboard;
  }
}

export async function fetchJobRelations(jobId: string): Promise<JobRelations | null> {
  if (!getStoredSessionToken() && DEMO_MODE) {
    return demoRelations[jobId] ?? null;
  }

  try {
    const response = await fetch(`${API_BASE}/queue/jobs/${jobId}`, {
      headers: authHeaders(),
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`job relations failed: ${response.status}`);
    }
    return (await response.json()) as JobRelations;
  } catch {
    return DEMO_MODE ? demoRelations[jobId] ?? null : null;
  }
}

export async function updateQueueSettings(input: {
  queueName?: string;
  isPaused: boolean;
  concurrency: number;
  rateLimitPerMinute: number;
}) {
  const response = await fetch(`${API_BASE}/queue/settings/${input.queueName ?? "default"}`, {
    method: "PATCH",
    headers: {
      "Content-Type": "application/json",
      ...(authHeaders() ?? {}),
    },
    credentials: "include",
    body: JSON.stringify({
      is_paused: input.isPaused,
      concurrency: input.concurrency,
      rate_limit_per_minute: input.rateLimitPerMinute,
    }),
  });

  if (!response.ok) {
    throw new Error(`update queue settings failed: ${response.status}`);
  }

  return response.json();
}

export async function enqueueJob(input: EnqueueJobRequest) {
  if (!getStoredSessionToken() && DEMO_MODE) {
    const now = new Date().toISOString();
    const jobId = `job-demo-${demoDashboard.recent_jobs.length + 1}`;
    const job = {
      id: jobId,
      job_type: input.job_type,
      status: "queued",
      queue_name: input.queue_name,
      attempts: 0,
      priority: input.priority,
      queued_at: now,
      finished_at: null,
    };

    demoDashboard.recent_jobs = [job, ...demoDashboard.recent_jobs].slice(0, 10);
    demoDashboard.cards.queue_depth += 1;
    demoRelations[jobId] = {
      job_id: jobId,
      job_type: input.job_type,
      status: "queued",
      queue_name: input.queue_name,
      connector_account_id: (input.connector_account_id as string | null | undefined) ?? null,
      connector_label: "Todo capture",
      task_snapshot_id: "task-snapshot-demo-1",
      task_snapshot_date: "2026-03-31",
      briefing_snapshot_id: "briefing-snapshot-demo-1",
      briefing_snapshot_date: "2026-03-31",
      notification_message_id: null,
      notification_title: typeof input.payload.title === "string" ? input.payload.title : "Todo queued",
    };

    return job;
  }

  const response = await fetch(`${API_BASE}/queue/jobs`, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      ...(authHeaders() ?? {}),
    },
    credentials: "include",
    body: JSON.stringify(input),
  });

  if (!response.ok) {
    throw new Error(`enqueue job failed: ${response.status}`);
  }

  return response.json();
}
