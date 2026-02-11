"use client";

import { useTranslation } from "react-i18next";
import { LanguageSwitcher } from "./LanguageSwitcher";

/**
 * River のロゴ SVG（ブランドパネル・モバイル共通）
 */
function RiverLogo({ size = 40, color = "#fff" }: { size?: number; color?: string }) {
  return (
    <svg width={size} height={size} viewBox="0 0 48 48" fill="none" aria-hidden="true">
      <rect width="48" height="48" rx="12" fill={color === "#fff" ? "#2563eb" : color} />
      <path
        d="M14 34c2-4 4-8 8-10s6 2 8-2 4-8 6-8"
        stroke="#fff"
        strokeWidth="2.5"
        strokeLinecap="round"
        fill="none"
      />
      <path
        d="M12 28c3-3 5-7 9-8s5 3 8 0 5-7 7-7"
        stroke="#93c5fd"
        strokeWidth="2"
        strokeLinecap="round"
        fill="none"
      />
    </svg>
  );
}

interface AuthLayoutProps {
  children: React.ReactNode;
}

export function AuthLayout({ children }: AuthLayoutProps) {
  const { t } = useTranslation("common");

  return (
    <div className="auth-layout">
      {/* 左パネル: ブランディング（デスクトップのみ） */}
      <aside className="auth-layout__brand">
        <div className="auth-layout__brand-logo">
          <RiverLogo size={40} />
          <span className="auth-layout__brand-title">{t("app.name")}</span>
        </div>
        <p className="auth-layout__brand-desc">
          {t("web.brand.description")}
        </p>
        <ul className="auth-layout__brand-features">
          <li>{t("web.brand.feature1")}</li>
          <li>{t("web.brand.feature2")}</li>
          <li>{t("web.brand.feature3")}</li>
          <li>{t("web.brand.feature4")}</li>
        </ul>
      </aside>

      {/* 右パネル: フォーム */}
      <main className="auth-layout__content">
        <div className="auth-layout__lang">
          <LanguageSwitcher />
        </div>

        <div className="auth-card">
          {/* モバイル時のロゴ */}
          <div className="auth-card__mobile-logo">
            <RiverLogo size={36} />
            <span className="auth-card__mobile-logo-text">{t("app.name")}</span>
          </div>

          {children}
        </div>
      </main>
    </div>
  );
}
