import { createContext, useContext, useEffect, useMemo, useState, type ReactNode } from 'react';
import { createApi, SignedOut, type Api } from './api';
import { tokenStore } from './tokens';

const baseUrl = process.env.EXPO_PUBLIC_API_URL ?? 'http://localhost:3001/api/v1';
export const api: Api = createApi({ baseUrl, tokens: tokenStore });

type AuthState = {
  /** null while the app checks whether this phone is already signed in. */
  signedIn: boolean | null;
  signIn: (email: string, password: string) => Promise<void>;
  createAccount: (name: string, email: string, password: string) => Promise<void>;
  signOut: () => Promise<void>;
  /** Signs out because the sign-in ran out, and leaves a note for the sign-in screen. */
  signInAgain: () => Promise<void>;
  /** A note for the sign-in screen, such as "Please sign in again." Shown once. */
  notice: string | null;
  clearNotice: () => void;
};

const AuthContext = createContext<AuthState | null>(null);

export function AuthProvider({ children }: { children: ReactNode }) {
  const [signedIn, setSignedIn] = useState<boolean | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  useEffect(() => {
    api.hasSignIn().then(setSignedIn, () => setSignedIn(false));
  }, []);

  const value = useMemo<AuthState>(
    () => ({
      signedIn,
      async signIn(email, password) {
        await api.signIn(email, password);
        setSignedIn(true);
      },
      async createAccount(name, email, password) {
        await api.createAccount(name, email, password);
        setSignedIn(true);
      },
      async signOut() {
        await api.signOut();
        setSignedIn(false);
      },
      async signInAgain() {
        await api.signOut();
        setNotice(new SignedOut().message);
        setSignedIn(false);
      },
      notice,
      clearNotice: () => setNotice(null),
    }),
    [signedIn, notice]
  );

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
}

export function useAuth(): AuthState {
  const ctx = useContext(AuthContext);
  if (!ctx) throw new Error('useAuth must be used inside AuthProvider');
  return ctx;
}
