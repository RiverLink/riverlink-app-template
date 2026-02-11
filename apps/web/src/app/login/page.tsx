"use client";

import { useState, type FormEvent } from "react";
import { useTranslation } from "react-i18next";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { AuthLayout } from "@/components/AuthLayout";
import { useAuth } from "@/hooks/useAuth";

export default function LoginPage() {
  const { t } = useTranslation("auth");
  const { t: tc } = useTranslation("common");
  const router = useRouter();
  const { signIn } = useAuth();

  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [isLoading, setIsLoading] = useState(false);

  const validate = (): string | null => {
    if (!email.trim()) return t("error.emailRequired");
    if (!password) return t("error.passwordRequired");
    if (password.length < 8) return t("error.passwordTooShort");
    return null;
  };

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    setError(null);

    const validationError = validate();
    if (validationError) {
      setError(validationError);
      return;
    }

    setIsLoading(true);

    try {
      const { error: authError } = await signIn(email, password);
      if (authError) {
        if (authError.message.includes("Invalid login credentials")) {
          setError(t("error.invalidCredentials"));
        } else if (authError.message.includes("Email not confirmed")) {
          setError(t("error.emailNotConfirmed"));
        } else {
          setError(t("error.networkError"));
        }
      } else {
        router.push("/");
      }
    } catch {
      setError(t("error.networkError"));
    } finally {
      setIsLoading(false);
    }
  };

  return (
    <AuthLayout>
      {/* ヘッダー */}
      <div className="auth-card__header">
        <h1 className="auth-card__title">{t("login.title")}</h1>
        <p className="auth-card__subtitle">
          {tc("web.home.description")}
        </p>
      </div>

      {/* エラー */}
      {error && (
        <div className="alert alert--error" role="alert">
          <svg className="alert__icon" width="16" height="16" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
            <path d="M8 1a7 7 0 100 14A7 7 0 008 1zm-.75 4a.75.75 0 011.5 0v3a.75.75 0 01-1.5 0V5zm.75 6.5a.75.75 0 100-1.5.75.75 0 000 1.5z" />
          </svg>
          <span>{error}</span>
        </div>
      )}

      {/* フォーム */}
      <form className="auth-form" onSubmit={handleSubmit} noValidate>
        <div className="form-field">
          <label className="form-field__label" htmlFor="email">
            {t("login.email")}
          </label>
          <input
            id="email"
            className="form-field__input"
            type="email"
            autoComplete="email"
            placeholder="user@example.com"
            value={email}
            onChange={(e) => setEmail(e.target.value)}
            disabled={isLoading}
          />
        </div>

        <div className="form-field">
          <label className="form-field__label" htmlFor="password">
            {t("login.password")}
          </label>
          <input
            id="password"
            className="form-field__input"
            type="password"
            autoComplete="current-password"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            disabled={isLoading}
          />
        </div>

        <button
          type="submit"
          className="btn btn--primary btn--full"
          disabled={isLoading}
        >
          {isLoading ? tc("status.loading") : t("login.submit")}
        </button>
      </form>

      {/* フッター */}
      <div className="auth-footer">
        <p className="auth-footer__text">
          {t("login.noAccount")}{" "}
          <Link href="/register" className="auth-footer__link">
            {t("login.signUp")}
          </Link>
        </p>
      </div>
    </AuthLayout>
  );
}
