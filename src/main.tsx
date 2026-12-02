import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { TauriThemeSource } from "./services/TauriThemeSource";
import { ThemeController } from "./services/ThemeController";
import "./styles/fonts.css";
import "./styles/tokens.css";
import "./styles/base.css";
import "./styles/typography.css";
import "./styles/bidi-text.css";

void new ThemeController(document.documentElement, new TauriThemeSource()).start();

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
