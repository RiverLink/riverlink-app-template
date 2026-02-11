"use client";

import { useTranslation } from "react-i18next";
import Link from "next/link";
import type { AppEnvironment } from "@my-app/shared-types";
import { LanguageSwitcher } from "@/components/LanguageSwitcher";

const appEnv = (process.env.NEXT_PUBLIC_APP_ENV ?? "staging") as AppEnvironment;

export default function Home() {
  const { t } = useTranslation("common");

  return (
    <div className="home-page">
      {/* ヘッダー */}
      <header className="home-header">
        <div className="home-header__left">
          <svg width="32" height="32" viewBox="0 0 48 48" fill="none" aria-hidden="true">
            <rect width="48" height="48" rx="12" fill="#2563eb" />
            <path d="M14 34c2-4 4-8 8-10s6 2 8-2 4-8 6-8" stroke="#fff" strokeWidth="2.5" strokeLinecap="round" fill="none" />
            <path d="M12 28c3-3 5-7 9-8s5 3 8 0 5-7 7-7" stroke="#93c5fd" strokeWidth="2" strokeLinecap="round" fill="none" />
          </svg>
          <span className="home-header__title">{t("app.name")}</span>
          {appEnv === "staging" && (
            <span className="staging-badge">{t("app.stagingBadge")}</span>
          )}
        </div>
        <LanguageSwitcher />
      </header>

      {/* メインコンテンツ */}
      <main className="home-main">
        <div className="home-hero">
          <h1 className="home-hero__title">{t("web.home.title")}</h1>
          <p className="home-hero__desc">{t("web.home.description")}</p>

          <div className="home-hero__actions">
            <Link href="/login" className="btn btn--primary">
              {t("web.home.login")}
            </Link>
            <Link href="/register" className="btn btn--outline">
              {t("web.home.register")}
            </Link>
          </div>
        </div>
      </main>
    </div>
  );
}
