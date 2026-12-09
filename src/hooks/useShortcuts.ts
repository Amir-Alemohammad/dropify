import { useEffect } from "react";

import { ShortcutController } from "../services/ShortcutController";
import { usePlayerStore } from "../state/usePlayerStore";
import { FocusTarget } from "../utils/FocusTarget";
import { usePlayToggle } from "./usePlayToggle";

/** One window keydown listener that feeds the player shortcuts (FR-008-4). */
export function useShortcuts(): void {
  const togglePlay = usePlayToggle();

  useEffect(() => {
    const controller = new ShortcutController({
      togglePlay,
      next: () => void usePlayerStore.getState().next(),
      previous: () => void usePlayerStore.getState().previous(),
      volume: () => usePlayerStore.getState().player.volume,
      setVolume: (volume) => void usePlayerStore.getState().setVolume(volume),
    });
    const onKeyDown = (event: KeyboardEvent) => {
      if (controller.handle(event, FocusTarget.isTextField(event.target))) {
        event.preventDefault();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [togglePlay]);
}
