import { useEffect, useState } from "react";
import {
  beginConnectorAuthorization,
  fetchConnectorAccounts,
  fetchConnectorProviders,
  fetchLatestBriefingSnapshot,
  fetchLatestTaskSnapshot,
  fetchNotifications,
  revokeConnectorAccount,
  syncConnectorAccount,
  type ConnectorAccount,
  type ConnectorProvider,
  type NotificationMessage,
  type Snapshot,
  type SyncResult,
} from "./connectors";

type ConnectorState = {
  providers: ConnectorProvider[];
  accounts: ConnectorAccount[];
  taskSnapshot: Snapshot | null;
  briefingSnapshot: Snapshot | null;
  notifications: NotificationMessage[];
  lastSyncResult: SyncResult | null;
  loading: boolean;
  error: string | null;
};

export function useConnectors() {
  const [state, setState] = useState<ConnectorState>({
    providers: [],
    accounts: [],
    taskSnapshot: null,
    briefingSnapshot: null,
    notifications: [],
    lastSyncResult: null,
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
      const [providers, accounts, taskSnapshot, briefingSnapshot, notifications] =
        await Promise.all([
          fetchConnectorProviders(),
          fetchConnectorAccounts(),
          fetchLatestTaskSnapshot(),
          fetchLatestBriefingSnapshot(),
          fetchNotifications(),
        ]);

      setState((current) => ({
        ...current,
        providers,
        accounts,
        taskSnapshot,
        briefingSnapshot,
        notifications,
        loading: false,
        error: null,
      }));
    } catch (error) {
      setState((current) => ({
        ...current,
        loading: false,
        error: error instanceof Error ? error.message : "Unknown connector error",
      }));
    }
  }

  return {
    ...state,
    async authorize(provider: string) {
      const authorizationUrl = await beginConnectorAuthorization(provider);
      if (authorizationUrl) {
        window.location.href = authorizationUrl;
      }
    },
    async sync(connectorAccountId: string) {
      const result = await syncConnectorAccount(connectorAccountId);
      await refresh();
      setState((current) => ({
        ...current,
        lastSyncResult: result,
      }));
    },
    async revoke(connectorAccountId: string) {
      await revokeConnectorAccount(connectorAccountId);
      await refresh();
    },
    refresh,
  };
}
