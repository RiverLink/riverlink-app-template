import { invoke } from "@tauri-apps/api/core";

interface TelemetrySendResult {
  success: boolean;
  features_sent: number;
  solvers_sent: number;
}

/**
 * ログイン成功後にテレメトリを送信
 * - ダミーデータを挿入（Phase 0 テスト用）
 * - 未送信のテレメトリデータを Supabase に送信
 * - 失敗してもアプリ起動をブロックしない
 */
export async function sendTelemetryOnLogin(
  userId: string,
  accessToken: string,
): Promise<void> {
  try {
    const supabaseUrl = import.meta.env.VITE_SUPABASE_URL ?? "";
    const supabaseAnonKey = import.meta.env.VITE_SUPABASE_ANON_KEY ?? "";

    if (!supabaseUrl || !supabaseAnonKey) {
      console.warn("Supabase URL or Anon Key not set. Skipping telemetry.");
      return;
    }

    // Phase 0: ダミーデータを挿入（テスト用）
    try {
      await invoke("cmd_insert_dummy_telemetry");
      console.log("[Telemetry] Dummy data inserted for testing");
    } catch (e) {
      console.warn("[Telemetry] Failed to insert dummy data:", e);
    }

    // テレメトリ送信
    const result = await invoke<TelemetrySendResult>("cmd_send_telemetry", {
      userId,
      accessToken,
      supabaseUrl,
      supabaseAnonKey,
    });

    if (result.success) {
      console.log(
        `[Telemetry] Sent: ${result.features_sent} features, ${result.solvers_sent} solvers`,
      );
    } else {
      console.warn("[Telemetry] Send failed, will retry on next login");
    }
  } catch (error) {
    // テレメトリ失敗はアプリ起動をブロックしない（設計書仕様）
    console.error("[Telemetry] Error:", error);
  }
}

/**
 * 機能利用イベントを記録
 */
export async function recordFeatureEvent(
  featureId: string,
  durationS: number,
): Promise<void> {
  try {
    await invoke("cmd_record_feature_event", { featureId, durationS });
  } catch (error) {
    console.error("[Telemetry] Failed to record feature event:", error);
  }
}

/**
 * ソルバー実行イベントを記録
 */
export async function recordSolverEvent(
  solverName: string,
  solverVersion: string,
  durationS: number,
  meshCells: number,
  status: string,
): Promise<void> {
  try {
    await invoke("cmd_record_solver_event", {
      solverName,
      solverVersion,
      durationS,
      meshCells,
      status,
    });
  } catch (error) {
    console.error("[Telemetry] Failed to record solver event:", error);
  }
}

/**
 * テレメトリのオプトアウト状態を取得
 */
export async function getTelemetryOptOut(): Promise<boolean> {
  try {
    return await invoke<boolean>("cmd_get_telemetry_opt_out");
  } catch {
    return false;
  }
}

/**
 * テレメトリのオプトアウト設定を変更
 */
export async function setTelemetryOptOut(optedOut: boolean): Promise<void> {
  await invoke("cmd_set_telemetry_opt_out", { optedOut });
}
