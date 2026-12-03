import type { IconName } from "./ui";

/** `id` changes on every show, so repeating a message restarts its timer. */
export interface ToastMessage {
  id: number;
  text: string;
}

export interface UiState {
  queueOpen: boolean;
  /** The visible toast, or null. */
  toast: ToastMessage | null;
  toggleQueue: () => void;
  closeQueue: () => void;
  showToast: (message: string) => void;
  clearToast: () => void;
}

export interface NavItem {
  id: string;
  label: string;
  icon: IconName;
}
