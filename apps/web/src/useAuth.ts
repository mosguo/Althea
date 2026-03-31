import { useEffect, useState } from "react";
import {
  beginGoogleLogin,
  fetchAuthContext,
  fetchProviders,
  getStoredSessionToken,
  logoutRequest,
  storeSessionToken,
  type AuthContext,
  type ProviderDescriptor,
} from "./auth";

type AuthState = {
  context: AuthContext | null;
  loading: boolean;
  demo: boolean;
  providers: ProviderDescriptor[];
};

export function useAuth() {
  const [state, setState] = useState<AuthState>({
    context: null,
    loading: true,
    demo: false,
    providers: [],
  });

  useEffect(() => {
    const params = new URLSearchParams(window.location.search);
    const sessionToken = params.get("session_token");
    if (sessionToken) {
      storeSessionToken(sessionToken);
      params.delete("session_token");
      const nextUrl = `${window.location.pathname}${params.toString() ? `?${params}` : ""}`;
      window.history.replaceState({}, "", nextUrl);
    }

    void (async () => {
      const [authResult, providers] = await Promise.all([
        fetchAuthContext(),
        fetchProviders(),
      ]);
      setState({
        context: authResult.context,
        loading: false,
        demo: authResult.demo,
        providers,
      });
    })();
  }, []);

  return {
    ...state,
    sessionToken: getStoredSessionToken(),
    async loginWithGoogle() {
      const authorizationUrl = await beginGoogleLogin();
      if (authorizationUrl) {
        window.location.href = authorizationUrl;
      }
    },
    async logout() {
      await logoutRequest();
      setState((current) => ({
        ...current,
        context: null,
      }));
    },
  };
}
