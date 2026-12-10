import { VOLUME_STEP } from "../constants/player";
import { SHORTCUT_BINDINGS } from "../constants/shortcuts";
import type {
  LibraryShortcuts,
  ShortcutActionName,
  ShortcutApp,
  ShortcutBinding,
  ShortcutNavigation,
  ShortcutPlayer,
} from "../types/shortcuts";
import { FocusTarget } from "../utils/FocusTarget";
import { clampVolume } from "../utils/clampVolume";

/** Turns key presses into player and library-list actions. */
export class ShortcutController {
  constructor(
    private readonly player: ShortcutPlayer,
    private readonly library: LibraryShortcuts,
    private readonly navigation: ShortcutNavigation,
    private readonly app: ShortcutApp,
    private readonly bindings: readonly ShortcutBinding[] = SHORTCUT_BINDINGS,
  ) {}

  /** Returns true when the key was a shortcut and was acted on. */
  handle(event: KeyboardEvent, focusInTextField: boolean): boolean {
    const binding = this.bindings.find((candidate) => this.matches(candidate, event));
    if (!binding || this.ignores(binding, event, focusInTextField)) {
      return false;
    }
    return this.perform(binding.action);
  }

  private matches(binding: ShortcutBinding, event: KeyboardEvent): boolean {
    return (
      this.keyMatches(binding, event) &&
      binding.ctrl === event.ctrlKey &&
      !event.altKey &&
      !event.metaKey &&
      (binding.shift ?? false) === event.shiftKey
    );
  }

  /** A binding with a `code` matches the physical key; otherwise the typed character. */
  private keyMatches(binding: ShortcutBinding, event: KeyboardEvent): boolean {
    return binding.code === undefined ? binding.key === event.key : binding.code === event.code;
  }

  private ignores(
    binding: ShortcutBinding,
    event: KeyboardEvent,
    focusInTextField: boolean,
  ): boolean {
    const keptByTextField = focusInTextField && binding.anywhere !== true;
    const repeatedHold = event.repeat && binding.repeatable !== true;
    const keptByControl =
      binding.yieldsToInteractive === true && FocusTarget.keepsSpace(event.target);
    return keptByTextField || repeatedHold || keptByControl;
  }

  /** Returns true when the action did something. */
  private perform(action: ShortcutActionName): boolean {
    switch (action) {
      case "next":
        return this.done(() => this.player.next());
      case "previous":
        return this.done(() => this.player.previous());
      case "togglePlay":
        return this.done(() => this.player.togglePlay());
      case "volumeUp":
        return this.done(() => this.changeVolume(VOLUME_STEP));
      case "volumeDown":
        return this.done(() => this.changeVolume(-VOLUME_STEP));
      case "focusSearch":
        return this.library.focusSearch();
      case "playFocusedRow":
        return this.library.playFocusedRow();
      case "openRowMenu":
        return this.library.openRowMenu();
      case "dismiss":
        return this.library.dismiss();
      case "openSettings":
        return this.done(() => this.navigation.openSettings());
      case "quit":
        return this.done(() => this.app.quit());
    }
  }

  private done(action: () => void): true {
    action();
    return true;
  }

  private changeVolume(delta: number): void {
    this.player.setVolume(clampVolume(this.player.volume() + delta));
  }
}
