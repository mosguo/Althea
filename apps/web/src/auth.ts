export type AuthContext = {
  user_id: string;
  organization_id: string | null;
  display_name: string;
  email: string;
  locale: string;
};

export type ProviderDescriptor = {
  provider: string;
  display_name: string;
  enabled: boolean;
};

const SESSION_KEY = "althea.session_token";
const API_BASE = import.meta.env.VITE_API_BASE_URL ?? "http://127.0.0.1:3000/api";
const DEMO_MODE = (import.meta.env.VITE_DEMO_AUTH ?? "true").toLowerCase() === "true";

const demoContext: AuthContext = {
  user_id: "demo-user",
  organization_id: "demo-org",
  display_name: "Althea Demo User",
  email: "demo@althea.local",
  locale: "zh-TW",
};

export function getStoredSessionToken(): string | null {
  return window.localStorage.getItem(SESSION_KEY);
}

export function storeSessionToken(token: string | null) {
  if (token) {
    window.localStorage.setItem(SESSION_KEY, token);
    return;
  }
  window.localStorage.removeItem(SESSION_KEY);
}

export async function fetchAuthContext(): Promise<{ context: AuthContext | null; demo: boolean }> {
  const token = getStoredSessionToken();
  if (!token) {
    return { context: DEMO_MODE ? demoContext : null, demo: DEMO_MODE };
  }

  try {
    const response = await fetch(`${API_BASE}/auth/context`, {
      headers: {
        "x-session-token": token,
      },
      credentials: "include",
    });

    if (!response.ok) {
      throw new Error(`auth context failed: ${response.status}`);
    }

    return {
      context: (await response.json()) as AuthContext,
      demo: false,
    };
  } catch {
    return { context: DEMO_MODE ? demoContext : null, demo: DEMO_MODE };
  }
}

export async function fetchProviders(): Promise<ProviderDescriptor[]> {
  try {
    const response = await fetch(`${API_BASE}/auth/providers`, {
      credentials: "include",
    });
    if (!response.ok) {
      throw new Error(`providers failed: ${response.status}`);
    }
    return (await response.json()) as ProviderDescriptor[];
  } catch {
    return [
      { provider: "google", display_name: "Google", enabled: false },
      { provider: "microsoft", display_name: "Microsoft", enabled: false },
    ];
  }
}

export async function beginGoogleLogin(): Promise<string | null> {
  try {
    const response = await fetch(`${API_BASE}/auth/oauth/begin`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
      },
      body: JSON.stringify({
        provider: "google",
        redirect_uri: window.location.origin,
      }),
      credentials: "include",
    });

    if (!response.ok) {
      throw new Error(`oauth begin failed: ${response.status}`);
    }

    const payload = (await response.json()) as { authorization_url: string };
    return payload.authorization_url;
  } catch {
    return null;
  }
}

export async function logoutRequest() {
  const token = getStoredSessionToken();
  if (!token) {
    storeSessionToken(null);
    return;
  }

  try {
    await fetch(`${API_BASE}/auth/logout`, {
      method: "POST",
      headers: {
        "x-session-token": token,
      },
      credentials: "include",
    });
  } finally {
    storeSessionToken(null);
  }
}
