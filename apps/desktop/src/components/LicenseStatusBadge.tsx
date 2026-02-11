import { useTranslation } from "react-i18next";
import type { LicenseStatusType } from "@/hooks/useLicense";
import "./LicenseStatusBadge.css";

interface LicenseStatusBadgeProps {
  status: LicenseStatusType;
  daysRemaining?: number | null;
}

/**
 * ライセンスステータスバッジ
 * ライセンスの状態に応じた色とメッセージを表示
 */
export function LicenseStatusBadge({ status, daysRemaining }: LicenseStatusBadgeProps) {
  const { t } = useTranslation("auth");

  const getStatusClass = (): string => {
    switch (status.type) {
      case "Valid":
        return "license-badge--valid";
      case "ValidWithWarning":
        return "license-badge--warning";
      case "GracePeriod":
        return "license-badge--grace";
      case "Expired":
        return "license-badge--expired";
      case "Invalid":
        return "license-badge--invalid";
      case "NotFound":
        return "license-badge--not-found";
      default:
        return "";
    }
  };

  const getStatusMessage = (): string => {
    switch (status.type) {
      case "Valid":
        return t("license.valid");
      case "ValidWithWarning":
        return t("license.warning", { days: status.days_remaining });
      case "GracePeriod":
        return t("license.gracePeriod", { days: status.days_remaining });
      case "Expired":
        return t("license.expired");
      case "Invalid":
        return t("license.invalid");
      case "NotFound":
        return t("license.notFound", { defaultValue: "ライセンス未取得" });
      default:
        return "";
    }
  };

  const getStatusIcon = (): string => {
    switch (status.type) {
      case "Valid":
        return "✓";
      case "ValidWithWarning":
        return "⚠";
      case "GracePeriod":
        return "⏳";
      case "Expired":
        return "✗";
      case "Invalid":
        return "⛔";
      case "NotFound":
        return "○";
      default:
        return "";
    }
  };

  return (
    <div className={`license-badge ${getStatusClass()}`}>
      <span className="license-badge__icon">{getStatusIcon()}</span>
      <span className="license-badge__text">{getStatusMessage()}</span>
      {daysRemaining != null && daysRemaining >= 0 && status.type === "Valid" && (
        <span className="license-badge__days">
          ({t("license.daysRemaining", { days: daysRemaining, defaultValue: `残り${daysRemaining}日` })})
        </span>
      )}
    </div>
  );
}
