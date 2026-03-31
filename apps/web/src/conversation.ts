import { getStoredSessionToken } from "./auth";
import { getDemoConversationContent } from "./demo-content";

const API_BASE = import.meta.env.VITE_API_BASE_URL ?? "http://127.0.0.1:3000/api";
const DEMO_MODE = (import.meta.env.VITE_DEMO_AUTH ?? "true").toLowerCase() === "true";

export type Conversation = {
  id: string;
  user_id: string;
  organization_id: string | null;
  assistant_instance_id: string | null;
  title: string;
  status: string;
  created_at: string;
  updated_at: string;
};

export type ConversationEvent = {
  id: string;
  conversation_id: string;
  actor_type: string;
  actor_id: string | null;
  event_type: string;
  sequence_no: number;
  content: {
    text?: string;
    format?: string;
  };
  created_at: string;
};

export type ConversationSummary = {
  id: string;
  conversation_id: string;
  summary: string;
  summary_version: number;
  generated_at: string;
  updated_at: string;
};

export type Memory = {
  id: string;
  user_id: string;
  organization_id: string | null;
  conversation_id: string | null;
  memory_key: string;
  memory_text: string;
  source: string;
  importance: number;
  status: string;
  created_at: string;
  updated_at: string;
};

export type ConversationDetail = {
  conversation: Conversation;
  events: ConversationEvent[];
  summary: ConversationSummary | null;
};

function demoSeed() {
  const content = getDemoConversationContent();
  const conversations: Conversation[] = [
    {
      id: "conversation-demo-1",
      user_id: "demo-user",
      organization_id: "demo-org",
      assistant_instance_id: "instance-mail-brief",
      title: content.title,
      status: "active",
      created_at: "2026-03-31T08:30:00.000Z",
      updated_at: "2026-03-31T08:34:00.000Z",
    },
  ];

  const details: Record<string, ConversationDetail> = {
    "conversation-demo-1": {
      conversation: conversations[0],
      events: [
        {
          id: "event-demo-1",
          conversation_id: "conversation-demo-1",
          actor_type: "user",
          actor_id: "demo-user",
          event_type: "user_message",
          sequence_no: 1,
          content: {
            text: content.userPrompt,
            format: "plain_text",
          },
          created_at: "2026-03-31T08:31:00.000Z",
        },
        {
          id: "event-demo-2",
          conversation_id: "conversation-demo-1",
          actor_type: "assistant",
          actor_id: "instance-mail-brief",
          event_type: "assistant_message",
          sequence_no: 2,
          content: {
            text: content.assistantReply,
            format: "plain_text",
          },
          created_at: "2026-03-31T08:32:00.000Z",
        },
      ],
      summary: {
        id: "summary-demo-1",
        conversation_id: "conversation-demo-1",
        summary: content.summary,
        summary_version: 1,
        generated_at: "2026-03-31T08:33:00.000Z",
        updated_at: "2026-03-31T08:33:00.000Z",
      },
    },
  };

  const memories: Memory[] = [
    {
      id: "memory-demo-1",
      user_id: "demo-user",
      organization_id: "demo-org",
      conversation_id: "conversation-demo-1",
      memory_key: "daily-priority-style",
      memory_text: content.memory,
      source: "conversation",
      importance: 3,
      status: "active",
      created_at: "2026-03-31T08:34:00.000Z",
      updated_at: "2026-03-31T08:34:00.000Z",
    },
  ];

  return { conversations, details, memories };
}

let { conversations: demoConversations, details: demoDetails, memories: demoMemories } =
  demoSeed();

function authHeaders() {
  const token = getStoredSessionToken();
  return token ? { "x-session-token": token } : undefined;
}

function nowIso() {
  return new Date().toISOString();
}

function buildDemoAssistantReply(message: string) {
  return getDemoConversationContent().reply(message);
}

function refreshDemoConversation(conversationId: string, detail: ConversationDetail) {
  demoDetails[conversationId] = detail;
  demoConversations = demoConversations.map((conversation) =>
    conversation.id === conversationId ? detail.conversation : conversation,
  );
}

export async function fetchConversations(): Promise<Conversation[]> {
  if (!getStoredSessionToken() && DEMO_MODE) {
    demoConversations = demoSeed().conversations;
    return demoConversations;
  }

  try {
    const response = await fetch(`${API_BASE}/conversations`, {
      headers: authHeaders(),
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`conversations failed: ${response.status}`);
    }
    return (await response.json()) as Conversation[];
  } catch {
    if (!DEMO_MODE) {
      return [];
    }
    demoConversations = demoSeed().conversations;
    return demoConversations;
  }
}

export async function fetchConversationDetail(
  conversationId: string,
): Promise<ConversationDetail | null> {
  if (!getStoredSessionToken() && DEMO_MODE) {
    demoDetails = demoSeed().details;
    return demoDetails[conversationId] ?? null;
  }

  try {
    const response = await fetch(`${API_BASE}/conversations/${conversationId}`, {
      headers: authHeaders(),
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`conversation detail failed: ${response.status}`);
    }
    return (await response.json()) as ConversationDetail;
  } catch {
    demoDetails = demoSeed().details;
    return demoDetails[conversationId] ?? null;
  }
}

export async function createConversation(input: {
  title: string;
  assistantInstanceId?: string | null;
}): Promise<ConversationDetail> {
  if (!getStoredSessionToken() && DEMO_MODE) {
    const createdAt = nowIso();
    const conversation: Conversation = {
      id: `conversation-demo-${demoConversations.length + 1}`,
      user_id: "demo-user",
      organization_id: "demo-org",
      assistant_instance_id: input.assistantInstanceId ?? null,
      title: input.title,
      status: "active",
      created_at: createdAt,
      updated_at: createdAt,
    };
    const detail: ConversationDetail = {
      conversation,
      events: [],
      summary: null,
    };
    demoConversations = [conversation, ...demoConversations];
    demoDetails[conversation.id] = detail;
    return detail;
  }

  try {
    const response = await fetch(`${API_BASE}/conversations`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        ...(authHeaders() ?? {}),
      },
      body: JSON.stringify({
        title: input.title,
        assistant_instance_id: input.assistantInstanceId ?? null,
      }),
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`create conversation failed: ${response.status}`);
    }
    return (await response.json()) as ConversationDetail;
  } catch {
    if (!DEMO_MODE) {
      throw new Error("create conversation failed");
    }

    const createdAt = nowIso();
    const conversation: Conversation = {
      id: `conversation-demo-${demoConversations.length + 1}`,
      user_id: "demo-user",
      organization_id: "demo-org",
      assistant_instance_id: input.assistantInstanceId ?? null,
      title: input.title,
      status: "active",
      created_at: createdAt,
      updated_at: createdAt,
    };
    const detail: ConversationDetail = {
      conversation,
      events: [],
      summary: null,
    };
    demoConversations = [conversation, ...demoConversations];
    demoDetails[conversation.id] = detail;
    return detail;
  }
}

export async function sendConversationMessage(input: {
  conversationId: string;
  content: string;
}): Promise<ConversationDetail> {
  if (!getStoredSessionToken() && DEMO_MODE) {
    const detail = demoDetails[input.conversationId];
    if (!detail) {
      throw new Error("conversation not found");
    }

    const userMessage = input.content.trim();
    const nextSequence = detail.events.length + 1;
    const timestamp = nowIso();
    const userEvent: ConversationEvent = {
      id: `event-demo-${input.conversationId}-${nextSequence}`,
      conversation_id: input.conversationId,
      actor_type: "user",
      actor_id: "demo-user",
      event_type: "user_message",
      sequence_no: nextSequence,
      content: { text: userMessage, format: "plain_text" },
      created_at: timestamp,
    };
    const assistantEvent: ConversationEvent = {
      id: `event-demo-${input.conversationId}-${nextSequence + 1}`,
      conversation_id: input.conversationId,
      actor_type: "assistant",
      actor_id: detail.conversation.assistant_instance_id,
      event_type: "assistant_message",
      sequence_no: nextSequence + 1,
      content: { text: buildDemoAssistantReply(userMessage), format: "plain_text" },
      created_at: timestamp,
    };
    const content = getDemoConversationContent();
    const summary: ConversationSummary = {
      id: detail.summary?.id ?? `summary-demo-${input.conversationId}`,
      conversation_id: input.conversationId,
      summary: content.summaryAfter(detail.conversation.title, detail.events.length + 2, userMessage),
      summary_version: (detail.summary?.summary_version ?? 0) + 1,
      generated_at: timestamp,
      updated_at: timestamp,
    };

    const updatedDetail: ConversationDetail = {
      conversation: { ...detail.conversation, updated_at: timestamp },
      events: [...detail.events, userEvent, assistantEvent],
      summary,
    };
    refreshDemoConversation(input.conversationId, updatedDetail);
    return updatedDetail;
  }

  try {
    const response = await fetch(`${API_BASE}/conversations/${input.conversationId}/messages`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        ...(authHeaders() ?? {}),
      },
      body: JSON.stringify({
        content: input.content,
      }),
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`send message failed: ${response.status}`);
    }
    return (await response.json()) as ConversationDetail;
  } catch {
    if (!DEMO_MODE) {
      throw new Error("send message failed");
    }

    const detail = demoDetails[input.conversationId];
    if (!detail) {
      throw new Error("conversation not found");
    }

    const userMessage = input.content.trim();
    const nextSequence = detail.events.length + 1;
    const timestamp = nowIso();
    const userEvent: ConversationEvent = {
      id: `event-demo-${input.conversationId}-${nextSequence}`,
      conversation_id: input.conversationId,
      actor_type: "user",
      actor_id: "demo-user",
      event_type: "user_message",
      sequence_no: nextSequence,
      content: {
        text: userMessage,
        format: "plain_text",
      },
      created_at: timestamp,
    };
    const assistantEvent: ConversationEvent = {
      id: `event-demo-${input.conversationId}-${nextSequence + 1}`,
      conversation_id: input.conversationId,
      actor_type: "assistant",
      actor_id: detail.conversation.assistant_instance_id,
      event_type: "assistant_message",
      sequence_no: nextSequence + 1,
      content: {
        text: buildDemoAssistantReply(userMessage),
        format: "plain_text",
      },
      created_at: timestamp,
    };
    const content = getDemoConversationContent();
    const summary: ConversationSummary = {
      id: detail.summary?.id ?? `summary-demo-${input.conversationId}`,
      conversation_id: input.conversationId,
      summary: content.summaryAfter(
        detail.conversation.title,
        detail.events.length + 2,
        userMessage,
      ),
      summary_version: (detail.summary?.summary_version ?? 0) + 1,
      generated_at: timestamp,
      updated_at: timestamp,
    };

    const updatedDetail: ConversationDetail = {
      conversation: {
        ...detail.conversation,
        updated_at: timestamp,
      },
      events: [...detail.events, userEvent, assistantEvent],
      summary,
    };
    refreshDemoConversation(input.conversationId, updatedDetail);

    if (userMessage.toLowerCase().includes("remember:")) {
      const memoryText = userMessage.slice(userMessage.toLowerCase().indexOf("remember:") + 9).trim();
      if (memoryText) {
        demoMemories = [
          {
            id: `memory-demo-${demoMemories.length + 1}`,
            user_id: "demo-user",
            organization_id: "demo-org",
            conversation_id: input.conversationId,
            memory_key: "user-explicit-memory",
            memory_text: memoryText,
            source: "conversation",
            importance: 3,
            status: "active",
            created_at: timestamp,
            updated_at: timestamp,
          },
          ...demoMemories.filter((memory) => memory.memory_key !== "user-explicit-memory"),
        ];
      }
    }

    return updatedDetail;
  }
}

export async function fetchMemories(): Promise<Memory[]> {
  if (!getStoredSessionToken() && DEMO_MODE) {
    demoMemories = demoSeed().memories;
    return demoMemories;
  }

  try {
    const response = await fetch(`${API_BASE}/memories`, {
      headers: authHeaders(),
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`memories failed: ${response.status}`);
    }
    return (await response.json()) as Memory[];
  } catch {
    if (!DEMO_MODE) {
      return [];
    }
    demoMemories = demoSeed().memories;
    return demoMemories;
  }
}
