import { useUiStore } from "../../state/useUiStore";
import { errorMessage } from "../../utils/errorMessage";

/** Runs a menu action; a failure becomes a toast instead of an unhandled rejection. */
export class MenuActionRunner {
  static async run(action: () => Promise<unknown>): Promise<void> {
    try {
      await action();
    } catch (failure) {
      useUiStore.getState().showToast(errorMessage(failure));
    }
  }
}
