import type { ThemeChoice } from "../types/generated/ThemeChoice";
import type { SettingsSwitchGroup } from "../types/settings";
import { SETTINGS_LABELS as LABELS } from "./labels";

export const THEME_CHOICES: readonly ThemeChoice[] = ["System", "Light", "Dark"];

/** The switch groups, in screen order (the folder, theme and About sections are separate). */
export const SETTINGS_SWITCH_GROUPS: readonly SettingsSwitchGroup[] = [
  {
    id: "playback",
    heading: LABELS.sections.playback,
    switches: [
      { key: "keep_playing_when_closed", label: LABELS.keepPlaying },
      { key: "inhibit_suspend", label: LABELS.inhibitSuspend },
    ],
  },
  {
    id: "notifications",
    heading: LABELS.sections.notifications,
    switches: [
      { key: "notify_new_downloads", label: LABELS.notifyNewDownloads },
      { key: "notify_now_playing", label: LABELS.notifyNowPlaying },
    ],
  },
  {
    id: "top-bar",
    heading: LABELS.sections.topBar,
    switches: [{ key: "show_tray_icon", label: LABELS.showTray }],
  },
];
