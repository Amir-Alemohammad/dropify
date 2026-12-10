import { SETTINGS_LABELS as LABELS, VIEW_LABELS } from "../constants/labels";
import { SETTINGS_SWITCH_GROUPS } from "../constants/settings";
import { useSettings } from "../hooks/useSettings";
import type { SettingsViewProps } from "../types/settings";
import { AboutSection } from "./settings/AboutSection";
import { MusicFolderSection } from "./settings/MusicFolderSection";
import { SwitchGroup } from "./settings/SwitchGroup";
import { ThemeSection } from "./settings/ThemeSection";

/** The settings screen (FR-009-10): a view of its own, not a dialog. */
export function SettingsView({ picker }: SettingsViewProps) {
  const { settings, change } = useSettings();
  const heading = VIEW_LABELS.settings;

  return (
    <div className="settings">
      <header className="head">
        <div className="head-title">
          <span className="t-label">{heading.eyebrow}</span>
          <h1 className="t-view-title">{LABELS.heading}</h1>
        </div>
      </header>
      <MusicFolderSection picker={picker} />
      {settings && (
        <>
          <ThemeSection settings={settings} onChange={change} />
          {SETTINGS_SWITCH_GROUPS.map((group) => (
            <SwitchGroup key={group.id} group={group} settings={settings} onChange={change} />
          ))}
        </>
      )}
      <AboutSection />
    </div>
  );
}
