"use client";

import { useEffect } from "react";
import "@/lib/i18n"; // i18n の初期化（副作用 import）

export function I18nProvider({ children }: { children: React.ReactNode }) {
  useEffect(() => {
    // ブラウザの言語設定に基づいて自動切替（将来拡張）
  }, []);

  return <>{children}</>;
}
