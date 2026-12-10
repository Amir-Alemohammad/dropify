import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { useLibraryStore } from "./state/useLibraryStore";
import { usePlayerStore } from "./state/usePlayerStore";
import { usePlaylistStore } from "./state/usePlaylistStore";
import { useUiStore } from "./state/useUiStore";
import { BrowserTimer } from "./services/BrowserTimer";
import { TauriUiPrefsStorage } from "./services/TauriUiPrefsStorage";
import { NoticeController } from "./services/NoticeController";
import { UiPrefsService } from "./services/UiPrefsService";
import { TauriThemeSource } from "./services/TauriThemeSource";
import { ThemeController } from "./services/ThemeController";
import "./styles/fonts.css";
import "./styles/tokens.css";
import "./styles/base.css";
import "./styles/typography.css";
import "./styles/bidi-text.css";
import "./styles/icon-button.css";
import "./styles/icon.css";
import "./styles/cover.css";
import "./styles/layout.css";
import "./styles/sidebar.css";
import "./styles/track-list.css";
import "./styles/artists.css";
import "./styles/player-bar.css";
import "./styles/queue-drawer.css";
import "./styles/seek-bar.css";
import "./styles/folder-box.css";
import "./styles/settings.css";
import "./styles/dialog.css";
import "./styles/context-menu.css";

void new ThemeController(document.documentElement, new TauriThemeSource()).start();

useLibraryStore
  .getState()
  .start()
  .then((stop) => window.addEventListener("pagehide", stop))
  .catch((failure) => console.error("Library could not be loaded.", failure));

new UiPrefsService(new TauriUiPrefsStorage(), new BrowserTimer(), window)
  .start()
  .catch((failure) => console.error("View settings could not be restored.", failure));

usePlayerStore
  .getState()
  .start()
  .then((stop) => window.addEventListener("pagehide", stop))
  .catch((failure) => console.error("Player could not be loaded.", failure));

new NoticeController((text) => useUiStore.getState().showToast(text))
  .start()
  .then((stop) => window.addEventListener("pagehide", stop))
  .catch((failure) => console.error("Notices could not be loaded.", failure));

usePlaylistStore
  .getState()
  .start()
  .then((stop) => window.addEventListener("pagehide", stop))
  .catch((failure) => console.error("Playlists could not be loaded.", failure));

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
