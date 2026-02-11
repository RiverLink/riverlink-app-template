"use client";

import { useState, type FormEvent } from "react";
import { useTranslation } from "react-i18next";
import Link from "next/link";
import { AuthLayout } from "@/components/AuthLayout";
import { useAuth } from "@/hooks/useAuth";

export default function RegisterPage() {
  const { t } = useTranslation("auth");
  const { t: tc } = useTranslation("common");
  const { signUp } = useAuth();

  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [passwordConfirm, setPasswordConfirm] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState(false);
  const [isLoading, setIsLoading] = useState(false);

  const validate = (): string | null => {
    if (!email.trim()) return t("error.emailRequired");
    if (!password) return t("error.passwordRequired");
    if (password.length < 8) return t("error.passwordTooShort");
    if (password !== passwordConfirm) return t("error.passwordMismatch");
    return null;
  };

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    setError(null);
    setSuccess(false);

    const validationError = validate();
    if (validationError) {
      setError(validationError);
      return;
    }

    setIsLoading(true);

    try {
      const { error: authError } = await signUp(email, password);
      if (authError) {
        if (authError.message.includes("already registered")) {
          setError(t("error.emailAlreadyRegistered"));
        } else {
          setError(t("error.serverError"));
        }
      } else {
        setSuccess(true);
      }
    } catch {
      setError(t("error.serverError"));
    } finally {
      setIsLoading(false);
    }
  };

  return (
    <AuthLayout>
      {/* ヘッダー */}
      <div className="auth-card__header">
        <h1 className="auth-card__title">{t("register.title")}</h1>
        <p className="auth-card__subtitle">
          {tc("web.home.description")}
        </p>
      </div>

      {/* 登録成功メッセージ */}
      {success && (
        <div className="alert alert--success" role="status">
          <svg className="alert__icon" width="16" height="16" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
            <path d="M8 1a7 7 0 100 14A7 7 0 008 1zm3.22 5.97l-3.5 3.5a.75.75 0 01-1.06 0l-1.5-1.5a.75.75 0 111.06-1.06l.97.97 2.97-2.97a.75.75 0 111.06 1.06z" />
          </svg>
          <span>{t("register.successMessage")}</span>
        </div>
      )}

      {/* エラー */}
      {error && (
        <div className="alert alert--error" role="alert">
          <svg className="alert__icon" width="16" height="16" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
            <path d="M8 1a7 7 0 100 14A7 7 0 008 1zm-.75 4a.75.75 0 011.5 0v3a.75.75 0 01-1.5 0V5zm.75 6.5a.75.75 0 100-1.5.75.75 0 000 1.5z" />
          </svg>
          <span>{error}</span>
        </div>
      )}

      {/* フォーム（成功時は非表示） */}
      {!success && (
        <form className="auth-form" onSubmit={handleSubmit} noValidate>
          <div className="form-field">
            <label className="form-field__label" htmlFor="email">
              {t("register.email")}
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
              {t("register.password")}
            </label>
            <input
              id="password"
              className="form-field__input"
              type="password"
              autoComplete="new-password"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              disabled={isLoading}
            />
            <span className="form-field__hint">
              {t("register.passwordHint")}
            </span>
          </div>

          <div className="form-field">
            <label className="form-field__label" htmlFor="password-confirm">
              {t("register.passwordConfirm")}
            </label>
            <input
              id="password-confirm"
              className="form-field__input"
              type="password"
              autoComplete="new-password"
              value={passwordConfirm}
              onChange={(e) => setPasswordConfirm(e.target.value)}
              disabled={isLoading}
            />
          </div>

          <button
            type="submit"
            className="btn btn--primary btn--full"
            disabled={isLoading}
          >
            {isLoading ? tc("status.loading") : t("register.submit")}
          </button>
        </form>
      )}

      {/* フッター */}
      <div className="auth-footer">
        <p className="auth-footer__text">
          {t("register.hasAccount")}{" "}
          <Link href="/login" className="auth-footer__link">
            {t("register.signIn")}
          </Link>
        </p>
      </div>
    </AuthLayout>
  );
}
