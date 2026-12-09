import { VOLUME_STEP } from "../constants/player";
import { SHORTCUT_BINDINGS } from "../constants/shortcuts";
import type { ShortcutActionName, ShortcutBinding, ShortcutPlayer } from "../types/shortcuts";
import { FocusTarget } from "../utils/FocusTarget";
import { clampVolume } from "../utils/clampVolume";

/** Turns key presses into player actions. Shared with spec 006: extend the key map and `perform`. */
export class ShortcutController {
  constructor(
    private readonly player: ShortcutPlayer,
    private readonly bindings: readonly ShortcutBinding[] = SHORTCUT_BINDINGS,
  ) {}

  /** Returns true when the key was a shortcut and was acted on. */
  handle(event: KeyboardEvent, focusInTextField: boolean): boolean {
    if (focusInTextField) {
      return false;
    }
    const binding = this.bindings.find((candidate) => this.matches(candidate, event));
    if (!binding || this.ignores(binding, event)) {
      return false;
    }
    this.perform(binding.action);
    return true;
  }

  private matches(binding: ShortcutBinding, event: KeyboardEvent): boolean {
    return (
      binding.key === event.key &&
      binding.ctrl === event.ctrlKey &&
      !event.altKey &&
      !event.metaKey &&
      !event.shiftKey
    );
  }

  private ignores(binding: ShortcutBinding, event: KeyboardEvent): boolean {
    const repeatedHold = event.repeat && binding.repeatable !== true;
    const keptByControl =
      binding.yieldsToInteractive === true && FocusTarget.keepsSpace(event.target);
    return repeatedHold || keptByControl;
  }

  private perform(action: ShortcutActionName): void {
    switch (action) {
      case "next":
        return this.player.next();
      case "previous":
        return this.player.previous();
      case "togglePlay":
        return this.player.togglePlay();
      case "volumeUp":
        return this.changeVolume(VOLUME_STEP);
      case "volumeDown":
        return this.changeVolume(-VOLUME_STEP);
    }
  }

  private changeVolume(delta: number): void {
    this.player.setVolume(clampVolume(this.player.volume() + delta));
  }
}
