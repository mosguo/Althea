import { useEffect, useState } from "react";
import {
  fetchJobRelations,
  fetchQueueDashboard,
  updateQueueSettings,
  type JobRelations,
  type QueueDashboard,
} from "./queue";

type QueueState = {
  dashboard: QueueDashboard | null;
  selectedJob: JobRelations | null;
  loading: boolean;
  error: string | null;
};

export function useQueue() {
  const [state, setState] = useState<QueueState>({
    dashboard: null,
    selectedJob: null,
    loading: true,
    error: null,
  });

  useEffect(() => {
    void refresh();
  }, []);

  async function refresh(selectedJobId?: string | null) {
    setState((current) => ({
      ...current,
      loading: true,
      error: null,
    }));

    try {
      const dashboard = await fetchQueueDashboard();
      const jobId = selectedJobId ?? state.selectedJob?.job_id ?? dashboard.recent_jobs[0]?.id ?? null;
      const selectedJob = jobId ? await fetchJobRelations(jobId) : null;

      setState({
        dashboard,
        selectedJob,
        loading: false,
        error: null,
      });
    } catch (error) {
      setState((current) => ({
        ...current,
        loading: false,
        error: error instanceof Error ? error.message : "Unknown queue error",
      }));
    }
  }

  return {
    ...state,
    async selectJob(jobId: string) {
      await refresh(jobId);
    },
    async updateSettings(input: {
      isPaused: boolean;
      concurrency: number;
      rateLimitPerMinute: number;
    }) {
      await updateQueueSettings(input);
      await refresh();
    },
    refresh,
  };
}
