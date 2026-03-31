import { getStoredSessionToken } from "./auth";

const API_BASE = import.meta.env.VITE_API_BASE_URL ?? "http://127.0.0.1:3000/api";
const DEMO_MODE = (import.meta.env.VITE_DEMO_AUTH ?? "true").toLowerCase() === "true";

export type AssistantDefinition = {
  id: string;
  code: string;
  name: string;
  summary: string;
  work_type: string;
  capability_level: string;
  is_active: boolean;
};

export type AssistantVersion = {
  id: string;
  assistant_definition_id: string;
  version_label: string;
  release_notes: string;
  is_default: boolean;
};

export type AssistantInstance = {
  id: string;
  user_id: string;
  organization_id: string | null;
  assistant_definition_id: string;
  assistant_version_id: string;
  display_name: string;
  status: string;
};

export type AssistantDefinitionDetail = {
  definition: AssistantDefinition;
  default_version: AssistantVersion | null;
};

export const workTypeLabels: Record<string, string> = {
  mail_triage: "Mail triage",
  daily_briefing: "Daily briefing",
  meeting_prep: "Meeting prep",
  meeting_notes: "Meeting notes",
  project_tracking: "Project tracking",
};

export const capabilityLevelLabels: Record<string, string> = {
  starter: "Starter",
  advanced: "Advanced",
  professional: "Professional",
};

const demoCatalog: AssistantDefinition[] = [
  {
    id: "assistant-mail-brief",
    code: "mail-brief",
    name: "Mail Brief",
    summary: "Summarizes inbox activity for knowledge workers.",
    work_type: "mail_triage",
    capability_level: "starter",
    is_active: true,
  },
  {
    id: "assistant-daily-briefing",
    code: "daily-briefing",
    name: "Daily Briefing",
    summary: "Prepares daily priorities and updates.",
    work_type: "daily_briefing",
    capability_level: "advanced",
    is_active: true,
  },
  {
    id: "assistant-project-tracker",
    code: "project-tracker",
    name: "Project Tracker",
    summary: "Tracks project risks, blockers, and follow-up actions.",
    work_type: "project_tracking",
    capability_level: "professional",
    is_active: true,
  },
];

const demoVersions: AssistantVersion[] = [
  {
    id: "version-mail-brief-v1",
    assistant_definition_id: "assistant-mail-brief",
    version_label: "v1",
    release_notes: "Initial mail triage assistant.",
    is_default: true,
  },
  {
    id: "version-daily-briefing-v1",
    assistant_definition_id: "assistant-daily-briefing",
    version_label: "v1",
    release_notes: "Initial daily briefing assistant.",
    is_default: true,
  },
  {
    id: "version-project-tracker-v1",
    assistant_definition_id: "assistant-project-tracker",
    version_label: "v1",
    release_notes: "Initial project tracking assistant.",
    is_default: true,
  },
];

const demoInstances: AssistantInstance[] = [
  {
    id: "instance-mail-brief",
    user_id: "demo-user",
    organization_id: "demo-org",
    assistant_definition_id: "assistant-mail-brief",
    assistant_version_id: "version-mail-brief-v1",
    display_name: "Executive Mail Brief",
    status: "active",
  },
  {
    id: "instance-daily-briefing",
    user_id: "demo-user",
    organization_id: "demo-org",
    assistant_definition_id: "assistant-daily-briefing",
    assistant_version_id: "version-daily-briefing-v1",
    display_name: "Morning Briefing Desk",
    status: "suspended",
  },
];

function authHeaders() {
  const token = getStoredSessionToken();
  return token ? { "x-session-token": token } : undefined;
}

export function getAssistantWorkTypeLabel(workType: string) {
  return workTypeLabels[workType] ?? workType;
}

export function getAssistantCapabilityLabel(level: string) {
  return capabilityLevelLabels[level] ?? level;
}

export async function fetchAssistantCatalog(): Promise<AssistantDefinition[]> {
  try {
    const response = await fetch(`${API_BASE}/assistants/catalog`, {
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`catalog failed: ${response.status}`);
    }
    return (await response.json()) as AssistantDefinition[];
  } catch {
    return DEMO_MODE ? demoCatalog : [];
  }
}

export async function fetchAssistantDefinitionDetail(
  assistantDefinitionId: string,
): Promise<AssistantDefinitionDetail | null> {
  try {
    const response = await fetch(`${API_BASE}/assistants/catalog/${assistantDefinitionId}`, {
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`detail failed: ${response.status}`);
    }
    return (await response.json()) as AssistantDefinitionDetail;
  } catch {
    const definition = demoCatalog.find((item) => item.id === assistantDefinitionId) ?? null;
    if (!definition) {
      return null;
    }
    return {
      definition,
      default_version:
        demoVersions.find((item) => item.assistant_definition_id === assistantDefinitionId) ?? null,
    };
  }
}

export async function fetchAssistantInstances(): Promise<AssistantInstance[]> {
  if (!getStoredSessionToken() && DEMO_MODE) {
    return demoInstances;
  }

  try {
    const response = await fetch(`${API_BASE}/assistant-instances`, {
      headers: authHeaders(),
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`instances failed: ${response.status}`);
    }
    return (await response.json()) as AssistantInstance[];
  } catch {
    return DEMO_MODE ? demoInstances : [];
  }
}

export async function createAssistantInstance(input: {
  assistantDefinitionId: string;
  assistantVersionId: string;
  displayName: string;
}) {
  if (!getStoredSessionToken() && DEMO_MODE) {
    throw new Error("assistant creation requires a live session");
  }

  const response = await fetch(`${API_BASE}/assistant-instances`, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      ...(authHeaders() ?? {}),
    },
    body: JSON.stringify({
      assistant_definition_id: input.assistantDefinitionId,
      assistant_version_id: input.assistantVersionId,
      display_name: input.displayName,
    }),
    credentials: "include",
  });

  if (!response.ok) {
    throw new Error(`create assistant failed: ${response.status}`);
  }

  return (await response.json()) as AssistantInstance;
}

export async function suspendAssistantInstance(assistantInstanceId: string) {
  if (!getStoredSessionToken() && DEMO_MODE) {
    const instance = demoInstances.find((item) => item.id === assistantInstanceId);
    if (!instance) {
      throw new Error("assistant instance not found");
    }
    return {
      ...instance,
      status: "suspended",
    } satisfies AssistantInstance;
  }

  const response = await fetch(
    `${API_BASE}/assistant-instances/${assistantInstanceId}/suspend`,
    {
      method: "PATCH",
      headers: authHeaders(),
      credentials: "include",
    },
  );

  if (!response.ok) {
    throw new Error(`suspend assistant failed: ${response.status}`);
  }

  return (await response.json()) as AssistantInstance;
}
