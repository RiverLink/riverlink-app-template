import ja_common from "./ja/common.json";
import ja_auth from "./ja/auth.json";
import en_common from "./en/common.json";
import en_auth from "./en/auth.json";

export const resources = {
  ja: {
    common: ja_common,
    auth: ja_auth,
  },
  en: {
    common: en_common,
    auth: en_auth,
  },
} as const;

export type SupportedLanguage = keyof typeof resources;
export const defaultLanguage: SupportedLanguage = "ja";
export const supportedLanguages: SupportedLanguage[] = ["ja", "en"];
