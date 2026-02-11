import type { Metadata } from "next";
import { I18nProvider } from "./i18n-provider";
import "./globals.css";

export const metadata: Metadata = {
  title: "My App",
  description: "数値解析プラットフォーム",
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="ja">
      <body>
        <I18nProvider>{children}</I18nProvider>
      </body>
    </html>
  );
}
