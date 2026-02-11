import { useState, useEffect, useCallback } from "react";
import type { User, Session, AuthError } from "@supabase/supabase-js";
import { invoke } from "@tauri-apps/api/core";
import { supabase } from "@/lib/supabase";
import { sendTelemetryOnLogin } from "@/lib/telemetry";

interface AuthState {
  user: User | null;
  session: Session | null;
  isLoading: boolean;
}

interface UseAuthReturn extends AuthState {
  signIn: (email: string, password: string) => Promise<{ error: AuthError | null }>;
  signOut: () => Promise<void>;
}

/**
 * ログイン成功後にライセンスチケットを発行・保存
 * Tauri IPC 経由で Rust 側に委譲
 */
async function issueLicenseAfterLogin(user: User): Promise<void> {
  try {
    await invoke("cmd_issue_license_ticket", {
      userId: user.id,
      email: user.email ?? "",
      plan: null,
      features: null,
      maxMeshSize: null,
    });
    console.log("[License] Ticket issued successfully");
  } catch (err) {
    // ライセンス発行失敗はログインのブロッキングエラーにしない
    console.warn("[License] Failed to issue ticket:", err);
  }
}

/**
 * ログアウト時にライセンスチケットを削除
 */
async function clearLicenseOnSignOut(): Promise<void> {
  try {
    await invoke("cmd_clear_license");
    console.log("[License] Ticket cleared");
  } catch (err) {
    console.warn("[License] Failed to clear ticket:", err);
  }
}

export function useAuth(): UseAuthReturn {
  const [state, setState] = useState<AuthState>({
    user: null,
    session: null,
    isLoading: true,
  });

  useEffect(() => {
    // 現在のセッションを取得
    supabase.auth.getSession().then(({ data: { session } }) => {
      setState({
        user: session?.user ?? null,
        session,
        isLoading: false,
      });
    });

    // 認証状態の変化を監視
    const {
      data: { subscription },
    } = supabase.auth.onAuthStateChange(async (event, session) => {
      setState({
        user: session?.user ?? null,
        session,
        isLoading: false,
      });

      // ログイン成功時にライセンスチケットを発行 + テレメトリ送信
      if (event === "SIGNED_IN" && session?.user) {
        await issueLicenseAfterLogin(session.user);
        // テレメトリ送信（非同期、失敗してもブロックしない）
        sendTelemetryOnLogin(
          session.user.id,
          session.access_token,
        );
      }
    });

    return () => {
      subscription.unsubscribe();
    };
  }, []);

  const signIn = useCallback(async (email: string, password: string) => {
    const { error } = await supabase.auth.signInWithPassword({
      email,
      password,
    });
    return { error };
  }, []);

  const signOut = useCallback(async () => {
    await clearLicenseOnSignOut();
    await supabase.auth.signOut();
  }, []);

  return {
    ...state,
    signIn,
    signOut,
  };
}
