import { getStoredSessionToken } from "./auth";
import { getStoredLocale } from "./i18n";
import type { QueueDashboard } from "./queue";

const API_BASE = import.meta.env.VITE_API_BASE_URL ?? "http://127.0.0.1:3000/api";
const DEMO_MODE = (import.meta.env.VITE_DEMO_AUTH ?? "true").toLowerCase() === "true";

export type ApprovalRecord = {
  id: string;
  organization_id: string;
  user_id: string | null;
  requested_by_user_id: string | null;
  subject_type: string;
  subject_id: string | null;
  status: string;
  reason: string | null;
  decided_at: string | null;
  created_at: string;
  updated_at: string;
};

export type AuditLog = {
  id: string;
  action: string;
  subject_type: string;
  subject_id: string | null;
  created_at: string;
  metadata: Record<string, unknown>;
};

export type SchedulerStatus = {
  queue_name: string;
  worker_poll_interval_ms: number;
  default_worker_concurrency: number;
  configured_concurrency: number;
  configured_rate_limit_per_minute: number;
  is_paused: boolean;
  due_schedule_count: number;
  next_schedule_at: string | null;
  queue_depth: number;
  running_jobs: number;
  failed_jobs: number;
  demo_mode: boolean;
  checked_at: string;
};

export type AdminSummary = {
  cards: {
    pending_approvals: number;
    approved_approvals: number;
    unread_notifications: number;
    active_connectors: number;
    queue_depth: number;
    failed_jobs: number;
  };
  scheduler: SchedulerStatus;
  queue_cards: QueueDashboard["cards"];
  queue_metrics: QueueDashboard["metrics"];
  recent_jobs: QueueDashboard["recent_jobs"];
  recent_audit_logs: AuditLog[];
};

function authHeaders() {
  const token = getStoredSessionToken();
  return token ? { "x-session-token": token } : undefined;
}

function demoStrings() {
  const locale = getStoredLocale() ?? "en";
  if (locale === "zh-TW") {
    return {
      pendingReason: "等待核准信箱同步升級作業。",
      approvedReason: "已於 demo 啟動流程核准。",
      rejectedReason: "因主管審閱時段重疊而暫緩刷新作業。",
    };
  }
  if (locale === "zh-CN") {
    return {
      pendingReason: "等待批准邮箱同步升级作业。",
      approvedReason: "已在 demo 启动流程中批准。",
      rejectedReason: "因领导审阅时段重叠而暂缓刷新作业。",
    };
  }
  return {
    pendingReason: "Awaiting approval for a mailbox sync escalation.",
    approvedReason: "Approved during demo bootstrap.",
    rejectedReason: "Rejected because the refresh window overlapped with leadership review time.",
  };
}

function buildDemoSummary(): AdminSummary {
  return {
    cards: {
      pending_approvals: 1,
      approved_approvals: 1,
      unread_notifications: 2,
      active_connectors: 2,
      queue_depth: 1,
      failed_jobs: 1,
    },
    scheduler: {
      queue_name: "default",
      worker_poll_interval_ms: 5000,
      default_worker_concurrency: 2,
      configured_concurrency: 2,
      configured_rate_limit_per_minute: 30,
      is_paused: false,
      due_schedule_count: 1,
      next_schedule_at: "2026-03-31T09:30:00.000Z",
      queue_depth: 1,
      running_jobs: 0,
      failed_jobs: 1,
      demo_mode: true,
      checked_at: "2026-03-31T09:00:00.000Z",
    },
    queue_cards: {
      queue_depth: 1,
      running_jobs: 0,
      failed_jobs: 1,
      processed_per_minute: 4,
    },
    queue_metrics: [
      { metric_name: "processed_per_minute", metric_value: 4, recorded_at: "2026-03-31T09:00:00.000Z" },
      { metric_name: "queue_depth", metric_value: 1, recorded_at: "2026-03-31T09:01:00.000Z" },
      { metric_name: "failed_jobs", metric_value: 1, recorded_at: "2026-03-31T08:59:00.000Z" },
      { metric_name: "running_jobs", metric_value: 0, recorded_at: "2026-03-31T09:02:00.000Z" },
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
    ],
    recent_audit_logs: [
      {
        id: "audit-demo-1",
        action: "connector.sync.completed",
        subject_type: "connector_account",
        subject_id: "connector-demo-gmail",
        created_at: "2026-03-31T08:21:00.000Z",
        metadata: { provider: "gmail", label: "Executive Gmail" },
      },
      {
        id: "audit-demo-2",
        action: "approval.requested",
        subject_type: "approval_record",
        subject_id: "approval-demo-1",
        created_at: "2026-03-31T08:00:00.000Z",
        metadata: { status: "pending", subject_type: "connector_sync" },
      },
      {
        id: "audit-demo-3",
        action: "approval.rejected",
        subject_type: "approval_record",
        subject_id: "approval-demo-3",
        created_at: "2026-03-31T07:30:00.000Z",
        metadata: { status: "rejected", subject_type: "snapshot_refresh" },
      },
      {
        id: "audit-demo-4",
        action: "scheduler.tick",
        subject_type: "schedule",
        subject_id: null,
        created_at: "2026-03-31T09:00:00.000Z",
        metadata: { queue_name: "default", status: "healthy" },
      },
    ],
  };
}

function buildDemoApprovals(): ApprovalRecord[] {
  const copy = demoStrings();
  return [
    {
      id: "approval-demo-1",
      organization_id: "org-demo",
      user_id: "user-demo",
      requested_by_user_id: "user-demo",
      subject_type: "connector_sync",
      subject_id: "connector-demo-gmail",
      status: "pending",
      reason: copy.pendingReason,
      decided_at: null,
      created_at: "2026-03-31T08:00:00.000Z",
      updated_at: "2026-03-31T08:00:00.000Z",
    },
    {
      id: "approval-demo-2",
      organization_id: "org-demo",
      user_id: "user-demo",
      requested_by_user_id: "user-demo",
      subject_type: "snapshot_refresh",
      subject_id: null,
      status: "approved",
      reason: copy.approvedReason,
      decided_at: "2026-03-31T07:45:00.000Z",
      created_at: "2026-03-31T07:40:00.000Z",
      updated_at: "2026-03-31T07:45:00.000Z",
    },
    {
      id: "approval-demo-3",
      organization_id: "org-demo",
      user_id: "user-demo",
      requested_by_user_id: "user-demo",
      subject_type: "snapshot_refresh",
      subject_id: null,
      status: "rejected",
      reason: copy.rejectedReason,
      decided_at: "2026-03-31T07:30:00.000Z",
      created_at: "2026-03-31T07:20:00.000Z",
      updated_at: "2026-03-31T07:30:00.000Z",
    },
  ];
}

export async function fetchAdminSummary(): Promise<AdminSummary> {
  if (!getStoredSessionToken() && DEMO_MODE) {
    return buildDemoSummary();
  }

  try {
    const response = await fetch(`${API_BASE}/governance/admin-summary`, {
      headers: authHeaders(),
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`admin summary failed: ${response.status}`);
    }
    return (await response.json()) as AdminSummary;
  } catch {
    return buildDemoSummary();
  }
}

export async function fetchAuditLogs(): Promise<AuditLog[]> {
  if (!getStoredSessionToken() && DEMO_MODE) {
    return buildDemoSummary().recent_audit_logs;
  }

  try {
    const response = await fetch(`${API_BASE}/governance/audit-logs`, {
      headers: authHeaders(),
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`audit logs failed: ${response.status}`);
    }
    return (await response.json()) as AuditLog[];
  } catch {
    return DEMO_MODE ? buildDemoSummary().recent_audit_logs : [];
  }
}

export async function fetchApprovals(): Promise<ApprovalRecord[]> {
  if (!getStoredSessionToken() && DEMO_MODE) {
    return buildDemoApprovals();
  }

  try {
    const response = await fetch(`${API_BASE}/governance/approvals`, {
      headers: authHeaders(),
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`approvals failed: ${response.status}`);
    }
    return (await response.json()) as ApprovalRecord[];
  } catch {
    return DEMO_MODE ? buildDemoApprovals() : [];
  }
}

export async function decideApproval(
  approvalId: string,
  status: "approved" | "rejected",
): Promise<ApprovalRecord> {
  try {
    const response = await fetch(`${API_BASE}/governance/approvals/${approvalId}`, {
      method: "PATCH",
      headers: {
        "Content-Type": "application/json",
        ...(authHeaders() ?? {}),
      },
      credentials: "include",
      body: JSON.stringify({ status }),
    });
    if (!response.ok) {
      throw new Error(`decide approval failed: ${response.status}`);
    }
    return (await response.json()) as ApprovalRecord;
  } catch {
    if (!DEMO_MODE) {
      throw new Error("decide approval failed");
    }
    const approval = buildDemoApprovals().find((item) => item.id === approvalId);
    if (!approval) {
      throw new Error("approval not found");
    }
    const now = new Date().toISOString();
    return {
      ...approval,
      status,
      decided_at: now,
      updated_at: now,
    };
  }
}
