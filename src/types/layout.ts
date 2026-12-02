import type { IconName } from "./ui";

export interface UiState {
  queueOpen: boolean;
  toggleQueue: () => void;
  closeQueue: () => void;
}

export interface NavItem {
  id: string;
  label: string;
  icon: IconName;
}
