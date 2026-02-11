"use client";

import { useTranslation } from "react-i18next";
import { supportedLanguages, type SupportedLanguage } from "@my-app/i18n";

const languageLabels: Record<SupportedLanguage, string> = {
  ja: "日本語",
  en: "English",
};

export function LanguageSwitcher() {
  const { i18n } = useTranslation();
  const currentLang = i18n.language as SupportedLanguage;

  const handleChange = (lang: SupportedLanguage) => {
    i18n.changeLanguage(lang);
  };

  return (
    <div className="language-switcher">
      {supportedLanguages.map((lang) => (
        <button
          key={lang}
          type="button"
          className={`language-switcher__btn${lang === currentLang ? " language-switcher__btn--active" : ""}`}
          onClick={() => handleChange(lang)}
          aria-label={languageLabels[lang]}
        >
          {languageLabels[lang]}
        </button>
      ))}
    </div>
  );
}
