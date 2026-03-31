import { useEffect, useState } from "react";
import type { AssistantInstance } from "./assistants";
import {
  createConversation,
  fetchConversationDetail,
  fetchConversations,
  fetchMemories,
  sendConversationMessage,
  type Conversation,
  type ConversationDetail,
  type Memory,
} from "./conversation";

type ConversationState = {
  conversations: Conversation[];
  selectedConversationId: string | null;
  detail: ConversationDetail | null;
  memories: Memory[];
  loading: boolean;
  error: string | null;
};

export function useConversation(input: {
  userId: string | null;
  assistantInstances: AssistantInstance[];
}) {
  const [state, setState] = useState<ConversationState>({
    conversations: [],
    selectedConversationId: null,
    detail: null,
    memories: [],
    loading: true,
    error: null,
  });

  useEffect(() => {
    void refresh();
  }, [input.userId]);

  async function refresh(nextSelectedConversationId?: string | null) {
    setState((current) => ({
      ...current,
      loading: true,
      error: null,
    }));

    try {
      const [conversations, memories] = await Promise.all([
        fetchConversations(),
        fetchMemories(),
      ]);
      const selectedConversationId =
        nextSelectedConversationId ??
        state.selectedConversationId ??
        conversations[0]?.id ??
        null;
      const detail = selectedConversationId
        ? await fetchConversationDetail(selectedConversationId)
        : null;

      setState({
        conversations,
        selectedConversationId,
        detail,
        memories,
        loading: false,
        error: null,
      });
    } catch (error) {
      setState((current) => ({
        ...current,
        loading: false,
        error: error instanceof Error ? error.message : "Unknown conversation error",
      }));
    }
  }

  return {
    ...state,
    assistantInstances: input.assistantInstances,
    async selectConversation(conversationId: string) {
      await refresh(conversationId);
    },
    async create(title: string, assistantInstanceId?: string | null) {
      const detail = await createConversation({
        title,
        assistantInstanceId,
      });
      await refresh(detail.conversation.id);
    },
    async sendMessage(content: string) {
      if (!state.selectedConversationId) {
        throw new Error("No conversation selected");
      }

      await sendConversationMessage({
        conversationId: state.selectedConversationId,
        content,
      });
      await refresh(state.selectedConversationId);
    },
    async createFromTodo(input: {
      title: string;
      content: string;
      assistantInstanceId?: string | null;
    }) {
      const detail = await createConversation({
        title: input.title,
        assistantInstanceId: input.assistantInstanceId,
      });
      await sendConversationMessage({
        conversationId: detail.conversation.id,
        content: input.content,
      });
      await refresh(detail.conversation.id);
    },
    refresh,
  };
}
