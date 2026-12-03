import { open } from "@tauri-apps/plugin-dialog";

import { PICKER_TITLE } from "../constants/library";
import type { FolderPicker } from "../types/library";

/** Native folder picker from tauri-plugin-dialog. */
export class TauriFolderPicker implements FolderPicker {
  async pick(): Promise<string | null> {
    return open({ directory: true, multiple: false, title: PICKER_TITLE });
  }
}
