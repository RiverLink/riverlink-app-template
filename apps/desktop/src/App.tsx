import { useTranslation } from "react-i18next";
import type { AppEnvironment } from "@my-app/shared-types";
import { useAuth } from "@/hooks/useAuth";
import { useLicense } from "@/hooks/useLicense";
import { LoginPage } from "@/pages/LoginPage";
import { LicenseStatusBadge } from "@/components/LicenseStatusBadge";
import { LanguageSwitcher } from "@/components/LanguageSwitcher";
import { UpdateNotification } from "@/components/UpdateNotification";

const appEnv = (import.meta.env.VITE_APP_ENV ?? "staging") as AppEnvironment;

function App() {
  const { t } = useTranslation("common");
  const { user, isLoading, signOut } = useAuth();
  const { licenseInfo } = useLicense();

  // 認証状態読み込み中
  if (isLoading) {
    return (
      <div style={{ display: "flex", alignItems: "center", justifyContent: "center", height: "100vh" }}>
        <p style={{ color: "#64748b" }}>{t("status.loading")}</p>
      </div>
    );
  }

  // 未ログイン → ログイン画面
  if (!user) {
    return <LoginPage />;
  }

  // ログイン後のメイン画面（Phase 0 では仮実装）
  return (
    <main style={{ padding: "2rem", fontFamily: "sans-serif" }}>
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
        <h1>
          {t("app.name")}
          {appEnv === "staging" && (
            <span
              style={{
                background: "#f59e0b",
                color: "#fff",
                padding: "2px 8px",
                borderRadius: "4px",
                fontSize: "12px",
                fontWeight: "bold",
                marginLeft: "8px",
                verticalAlign: "middle",
              }}
            >
              {t("app.stagingBadge")}
            </span>
          )}
        </h1>
        <div style={{ display: "flex", alignItems: "center", gap: "12px" }}>
          <LanguageSwitcher />
          <button
            onClick={signOut}
            style={{
              padding: "6px 16px",
              borderRadius: "6px",
              border: "1px solid #e2e8f0",
              background: "#fff",
              cursor: "pointer",
              fontSize: "14px",
            }}
          >
            {t("auth:logout.button", { defaultValue: "ログアウト" })}
          </button>
        </div>
      </div>

      {/* ユーザー情報 + ライセンスステータス */}
      <div style={{ marginTop: "1rem", display: "flex", alignItems: "center", gap: "16px" }}>
        <p style={{ color: "#64748b", margin: 0 }}>
          {user.email}
        </p>
        {licenseInfo && (
          <LicenseStatusBadge
            status={licenseInfo.status}
            daysRemaining={licenseInfo.days_remaining}
          />
        )}
      </div>

      {/* ライセンス詳細情報（Phase 0 デバッグ用） */}
      {licenseInfo && licenseInfo.plan && (
        <div
          style={{
            marginTop: "1.5rem",
            padding: "1rem",
            background: "#f8fafc",
            borderRadius: "8px",
            border: "1px solid #e2e8f0",
            fontSize: "14px",
          }}
        >
          <h3 style={{ margin: "0 0 8px 0", fontSize: "14px", color: "#334155" }}>
            {t("auth:license.details", { defaultValue: "ライセンス情報" })}
          </h3>
          <div style={{ display: "grid", gridTemplateColumns: "120px 1fr", gap: "4px 12px", color: "#64748b" }}>
            <span>{t("auth:license.planLabel", { defaultValue: "プラン" })}:</span>
            <span style={{ color: "#1e293b" }}>{licenseInfo.plan}</span>
            <span>{t("auth:license.expiresAtLabel", { defaultValue: "有効期限" })}:</span>
            <span style={{ color: "#1e293b" }}>
              {licenseInfo.expires_at
                ? new Date(licenseInfo.expires_at).toLocaleDateString()
                : "-"}
            </span>
            <span>{t("auth:license.featuresLabel", { defaultValue: "機能" })}:</span>
            <span style={{ color: "#1e293b" }}>
              {licenseInfo.features?.join(", ") ?? "-"}
            </span>
          </div>
        </div>
      )}

      {/* 自動更新通知（右下に表示） */}
      <UpdateNotification />
    </main>
  );
}

export default App;
