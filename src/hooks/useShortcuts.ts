import { useEffect } from "react";

import { AppService } from "../services/AppService";
import { RowShortcuts } from "../services/library/RowShortcuts";
import { PlayToggler } from "../services/PlayToggler";
import { ShortcutController } from "../services/ShortcutController";
import { usePlayerStore } from "../state/usePlayerStore";
import { useUiStore } from "../state/useUiStore";
import { FocusTarget } from "../utils/FocusTarget";
import { errorMessage } from "../utils/errorMessage";

/** One window keydown listener that feeds the player shortcuts (FR-008-4). */
export function useShortcuts(): void {
  useEffect(() => {
    const player = () => usePlayerStore.getState();
    const controller = new ShortcutController(
      {
        togglePlay: () => PlayToggler.toggle(),
        next: () => void player().next(),
        previous: () => void player().previous(),
        volume: () => player().requestedVolume(),
        setVolume: (volume) => void player().setVolume(volume),
      },
      new RowShortcuts(),
      { openSettings: () => useUiStore.getState().showView("settings") },
      {
        quit: () =>
          void AppService.quit().catch((failure: unknown) =>
            useUiStore.getState().showToast(errorMessage(failure)),
          ),
      },
    );
    const onKeyDown = (event: KeyboardEvent) => {
      if (
        controller.handle(event, FocusTarget.isTextField(event.target) || FocusTarget.modalIsOpen())
      ) {
        event.preventDefault();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);
}
