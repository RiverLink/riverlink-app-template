import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { useUpdater } from "@/hooks/useUpdater";
import "./UpdateNotification.css";

export function UpdateNotification() {
  const { t } = useTranslation("common");
  const { status, newVersion, progress, error, checkForUpdate, installUpdate } =
    useUpdater();

  // アプリ起動後に自動で更新チェック（30秒後）
  useEffect(() => {
    const timer = setTimeout(() => {
      checkForUpdate();
    }, 30_000);
    return () => clearTimeout(timer);
  }, [checkForUpdate]);

  // idle / checking / up-to-date の場合は何も表示しない
  if (status === "idle" || status === "checking" || status === "up-to-date") {
    return null;
  }

  if (status === "error") {
    // エラーは5秒後に自動非表示にしてもよいが、ここでは表示のみ
    return (
      <div className="update-notification update-notification--error">
        <span className="update-notification__icon">⚠️</span>
        <span className="update-notification__text">
          {t("updater.error")}: {error}
        </span>
      </div>
    );
  }

  if (status === "available") {
    return (
      <div className="update-notification update-notification--available">
        <span className="update-notification__icon">🔄</span>
        <span className="update-notification__text">
          {t("updater.available", { version: newVersion })}
        </span>
        <button
          className="update-notification__button"
          onClick={installUpdate}
        >
          {t("updater.installButton")}
        </button>
        <button
          className="update-notification__button update-notification__button--secondary"
          onClick={checkForUpdate}
        >
          {t("updater.later")}
        </button>
      </div>
    );
  }

  if (status === "downloading") {
    return (
      <div className="update-notification update-notification--downloading">
        <span className="update-notification__icon">⏬</span>
        <span className="update-notification__text">
          {t("updater.downloading", { progress: progress ?? 0 })}
        </span>
        <div className="update-notification__progress-bar">
          <div
            className="update-notification__progress-fill"
            style={{ width: `${progress ?? 0}%` }}
          />
        </div>
      </div>
    );
  }

  if (status === "installing") {
    return (
      <div className="update-notification update-notification--installing">
        <span className="update-notification__icon">🔧</span>
        <span className="update-notification__text">
          {t("updater.installing")}
        </span>
      </div>
    );
  }

  return null;
}
