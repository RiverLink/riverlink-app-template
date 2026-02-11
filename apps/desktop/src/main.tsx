import React from "react";
import ReactDOM from "react-dom/client";
import "./lib/i18n"; // i18n 初期化（副作用 import）
import "./styles.css"; // グローバルスタイル
import App from "./App";

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
