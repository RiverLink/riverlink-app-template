"use client";

import i18n from "i18next";
import { initReactI18next } from "react-i18next";
import { resources, defaultLanguage } from "@my-app/i18n";

i18n.use(initReactI18next).init({
  resources,
  lng: defaultLanguage,
  fallbackLng: "en",
  defaultNS: "common",
  interpolation: {
    escapeValue: false, // React が XSS 対策済み
  },
});

export default i18n;
