import type { IconName } from "./ui";

export interface UiState {
  queueOpen: boolean;
  /** Message of the visible toast, or null. */
  toast: string | null;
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
