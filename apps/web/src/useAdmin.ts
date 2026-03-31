import { useEffect, useState } from "react";
import {
  decideApproval,
  fetchAdminSummary,
  fetchApprovals,
  fetchAuditLogs,
  type AdminSummary,
  type ApprovalRecord,
  type AuditLog,
} from "./admin";

type AdminState = {
  summary: AdminSummary | null;
  approvals: ApprovalRecord[];
  auditLogs: AuditLog[];
  loading: boolean;
  error: string | null;
};

export function useAdmin() {
  const [state, setState] = useState<AdminState>({
    summary: null,
    approvals: [],
    auditLogs: [],
    loading: true,
    error: null,
  });

  useEffect(() => {
    void refresh();
  }, []);

  async function refresh() {
    setState((current) => ({
      ...current,
      loading: true,
      error: null,
    }));

    try {
      const [summary, approvals, auditLogs] = await Promise.all([
        fetchAdminSummary(),
        fetchApprovals(),
        fetchAuditLogs(),
      ]);

      setState({
        summary,
        approvals,
        auditLogs,
        loading: false,
        error: null,
      });
    } catch (error) {
      setState((current) => ({
        ...current,
        loading: false,
        error: error instanceof Error ? error.message : "Unknown admin error",
      }));
    }
  }

  return {
    ...state,
    async decide(approvalId: string, status: "approved" | "rejected") {
      await decideApproval(approvalId, status);
      await refresh();
    },
    refresh,
  };
}
