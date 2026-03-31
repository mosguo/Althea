import { useEffect, useState } from "react";
import {
  createAssistantInstance,
  fetchAssistantCatalog,
  fetchAssistantDefinitionDetail,
  fetchAssistantInstances,
  suspendAssistantInstance,
  type AssistantDefinition,
  type AssistantDefinitionDetail,
  type AssistantInstance,
} from "./assistants";

type AssistantState = {
  catalog: AssistantDefinition[];
  details: Record<string, AssistantDefinitionDetail | null>;
  instances: AssistantInstance[];
  loading: boolean;
  error: string | null;
};

export function useAssistants() {
  const [state, setState] = useState<AssistantState>({
    catalog: [],
    details: {},
    instances: [],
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
      const [catalog, instances] = await Promise.all([
        fetchAssistantCatalog(),
        fetchAssistantInstances(),
      ]);

      const detailEntries = await Promise.all(
        catalog.map(async (definition) => [
          definition.id,
          await fetchAssistantDefinitionDetail(definition.id),
        ] as const),
      );

      setState({
        catalog,
        details: Object.fromEntries(detailEntries),
        instances,
        loading: false,
        error: null,
      });
    } catch (error) {
      setState((current) => ({
        ...current,
        loading: false,
        error: error instanceof Error ? error.message : "Unknown assistant error",
      }));
    }
  }

  return {
    ...state,
    async create(input: {
      assistantDefinitionId: string;
      assistantVersionId: string;
      displayName: string;
    }) {
      await createAssistantInstance(input);
      await refresh();
    },
    async suspend(assistantInstanceId: string) {
      await suspendAssistantInstance(assistantInstanceId);
      await refresh();
    },
    refresh,
  };
}
