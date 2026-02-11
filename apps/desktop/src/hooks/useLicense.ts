import { useState, useEffect, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";

/**
 * ライセンスステータスの型定義
 * Rust 側の LicenseStatus enum と対応
 */
export type LicenseStatusType =
  | { type: "Valid" }
  | { type: "ValidWithWarning"; days_remaining: number }
  | { type: "GracePeriod"; days_remaining: number }
  | { type: "Expired" }
  | { type: "Invalid" }
  | { type: "NotFound" };

/**
 * ライセンス情報の型定義
 * Rust 側の LicenseInfo struct と対応
 */
export interface LicenseInfo {
  status: LicenseStatusType;
  plan: string | null;
  features: string[] | null;
  max_mesh_size: number | null;
  email: string | null;
  expires_at: string | null;
  days_remaining: number | null;
}

/**
 * AppError の型定義
 * Rust 側の AppError struct と対応
 */
interface AppError {
  code: string;
  params?: Record<string, unknown>;
}

interface UseLicenseReturn {
  /** ライセンス情報 */
  licenseInfo: LicenseInfo | null;
  /** 読み込み中かどうか */
  isLoading: boolean;
  /** エラーメッセージ（翻訳キー） */
  error: string | null;
  /** ライセンスを検証（手動リフレッシュ用） */
  verifyLicense: () => Promise<void>;
  /** ライセンスチケットを発行・保存（ログイン成功後に呼ぶ） */
  issueLicense: (userId: string, email: string) => Promise<void>;
  /** ライセンスを削除（ログアウト時に呼ぶ） */
  clearLicense: () => Promise<void>;
}

/**
 * ライセンス管理用カスタムフック
 * Tauri IPC を通じて Rust 側のライセンスロジックと連携
 */
export function useLicense(): UseLicenseReturn {
  const [licenseInfo, setLicenseInfo] = useState<LicenseInfo | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const verifyLicense = useCallback(async () => {
    setIsLoading(true);
    setError(null);
    try {
      const info = await invoke<LicenseInfo>("cmd_verify_license");
      setLicenseInfo(info);
    } catch (err) {
      const appError = err as AppError;
      setError(appError?.code ?? "license.unknown");
      setLicenseInfo(null);
    } finally {
      setIsLoading(false);
    }
  }, []);

  const issueLicense = useCallback(async (userId: string, email: string) => {
    setIsLoading(true);
    setError(null);
    try {
      const info = await invoke<LicenseInfo>("cmd_issue_license_ticket", {
        userId,
        email,
        plan: null,
        features: null,
        maxMeshSize: null,
      });
      setLicenseInfo(info);
    } catch (err) {
      const appError = err as AppError;
      setError(appError?.code ?? "license.issueFailed");
    } finally {
      setIsLoading(false);
    }
  }, []);

  const clearLicense = useCallback(async () => {
    setIsLoading(true);
    setError(null);
    try {
      await invoke("cmd_clear_license");
      setLicenseInfo(null);
    } catch (err) {
      const appError = err as AppError;
      setError(appError?.code ?? "license.clearFailed");
    } finally {
      setIsLoading(false);
    }
  }, []);

  // 初回マウント時にライセンスを検証
  useEffect(() => {
    verifyLicense();
  }, [verifyLicense]);

  return {
    licenseInfo,
    isLoading,
    error,
    verifyLicense,
    issueLicense,
    clearLicense,
  };
}
