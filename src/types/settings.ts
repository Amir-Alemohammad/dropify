import type { ReactNode } from "react";

import type { Settings } from "./generated/Settings";
import type { SettingsPatch } from "./generated/SettingsPatch";
import type { ChooseFolderPhase, FolderPicker } from "./library";

/** The settings that are a plain on/off switch. */
export type SettingsSwitchKey =
  | "keep_playing_when_closed"
  | "inhibit_suspend"
  | "notify_new_downloads"
  | "notify_now_playing"
  | "show_tray_icon";

export interface SettingsSwitchSpec {
  key: SettingsSwitchKey;
  label: string;
}

/** One headed group of switches on the settings screen. */
export interface SettingsSwitchGroup {
  id: string;
  heading: string;
  switches: readonly SettingsSwitchSpec[];
}

export type SettingsChange = (patch: SettingsPatch) => void;

export interface SettingsViewProps {
  /** Opens the native folder dialog; a test passes its own. */
  picker?: FolderPicker;
}

export interface MusicFolderSectionProps {
  picker?: FolderPicker;
}

export interface SettingsSectionProps {
  id: string;
  heading: string;
  children: ReactNode;
}

export interface SettingsSwitchProps {
  label: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
}

export interface SettingsSwitchGroupProps {
  group: SettingsSwitchGroup;
  settings: Settings;
  onChange: SettingsChange;
}

export interface ThemeSectionProps {
  settings: Settings;
  onChange: SettingsChange;
}

export interface FolderChoice {
  phase: ChooseFolderPhase;
  failure: string | null;
  choose: () => Promise<void>;
}
