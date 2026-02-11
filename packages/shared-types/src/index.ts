// ============================================
// @my-app/shared-types
// Shared type definitions for auth, license, telemetry
// ============================================

// --- 認証 ---

export interface AuthUser {
  id: string;
  email: string;
  created_at: string;
  last_sign_in_at: string | null;
}

// --- ライセンスチケット ---

export interface LicenseTicket {
  version: string;
  user_id: string;
  machine_fingerprint: string;
  issued_at: string;
  expires_at: string;
}

export type LicenseStatus =
  | { type: "valid" }
  | { type: "valid_with_warning"; days_remaining: number }
  | { type: "grace_period"; days_remaining: number }
  | { type: "expired" }
  | { type: "invalid" };

// --- テレメトリ ---

export interface TelemetryPayload {
  version: string;
  user_id: string;
  app_version: string;
  os: string;
  os_version: string;
  login_at: string;
  feature_summary: FeatureSummary[];
  solver_summary: SolverSummary[];
}

export interface FeatureSummary {
  feature_id: string;
  count: number;
  total_duration_s: number;
}

export interface SolverSummary {
  solver_name: string;
  solver_version: string;
  run_count: number;
  total_duration_s: number;
  avg_mesh_cells: number;
}

// --- API レスポンス ---

export interface ApiResponse<T> {
  success: boolean;
  data?: T;
  error?: {
    code: string;
    message_key: string; // i18n翻訳キー（UIはこれを翻訳して表示）
  };
}

// --- 環境 ---

export type AppEnvironment = "staging" | "production";
