import { useState, type FormEvent } from "react";
import { useTranslation } from "react-i18next";
import { LanguageSwitcher } from "@/components/LanguageSwitcher";
import { useAuth } from "@/hooks/useAuth";
import "./LoginPage.css";

export function LoginPage() {
  const { t } = useTranslation("auth");
  const { t: tc } = useTranslation("common");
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
        // Supabase のエラーを i18n キーにマッピング
        if (authError.message.includes("Invalid login credentials")) {
          setError(t("error.invalidCredentials"));
        } else if (authError.message.includes("Email not confirmed")) {
          setError(t("error.emailNotConfirmed"));
        } else {
          setError(t("error.networkError"));
        }
      }
      // 成功時は useAuth の onAuthStateChange が App を更新する
    } catch {
      setError(t("error.networkError"));
    } finally {
      setIsLoading(false);
    }
  };

  return (
    <div className="login-page">
      {/* 言語切替 */}
      <div className="login-page__lang">
        <LanguageSwitcher />
      </div>

      {/* ログインカード */}
      <div className="login-card">
        {/* ロゴ・タイトル */}
        <div className="login-card__header">
          <div className="login-card__logo">
            <svg
              width="48"
              height="48"
              viewBox="0 0 48 48"
              fill="none"
              aria-hidden="true"
            >
              <rect width="48" height="48" rx="12" fill="#2563eb" />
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
          </div>
          <h1 className="login-card__title">{tc("app.name")}</h1>
          <p className="login-card__subtitle">{t("login.title")}</p>
        </div>

        {/* エラーメッセージ */}
        {error && (
          <div className="login-card__error" role="alert">
            <svg
              width="16"
              height="16"
              viewBox="0 0 16 16"
              fill="currentColor"
              aria-hidden="true"
            >
              <path d="M8 1a7 7 0 100 14A7 7 0 008 1zm-.75 4a.75.75 0 011.5 0v3a.75.75 0 01-1.5 0V5zm.75 6.5a.75.75 0 100-1.5.75.75 0 000 1.5z" />
            </svg>
            <span>{error}</span>
          </div>
        )}

        {/* フォーム */}
        <form className="login-card__form" onSubmit={handleSubmit} noValidate>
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
            className="login-card__submit"
            disabled={isLoading}
          >
            {isLoading ? tc("status.loading") : t("login.submit")}
          </button>
        </form>

        {/* フッターリンク */}
        <div className="login-card__footer">
          <a href="#forgot" className="login-card__link">
            {t("login.forgotPassword")}
          </a>
          <span className="login-card__footer-divider" />
          <p className="login-card__footer-text">
            {t("login.noAccount")}{" "}
            <a href="#signup" className="login-card__link">
              {t("login.signUp")}
            </a>
          </p>
        </div>
      </div>

      {/* バージョン */}
      <p className="login-page__version">v0.1.0</p>
    </div>
  );
}
