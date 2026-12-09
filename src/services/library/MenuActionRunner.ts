import { useUiStore } from "../../state/useUiStore";
import { errorMessage } from "../../utils/errorMessage";

/** Runs a menu action; a failure becomes a toast instead of an unhandled rejection. Resolves to whether it succeeded. */
export class MenuActionRunner {
  static async run(action: () => Promise<unknown>): Promise<boolean> {
    try {
      await action();
      return true;
    } catch (failure) {
      useUiStore.getState().showToast(errorMessage(failure));
      return false;
    }
  }
}
