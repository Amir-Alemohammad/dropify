import { SettingsSection } from "../../components/SettingsSection";
import { SettingsSwitch } from "../../components/SettingsSwitch";
import type { SettingsSwitchGroupProps } from "../../types/settings";

/** One section of on/off settings. */
export function SwitchGroup({ group, settings, onChange }: SettingsSwitchGroupProps) {
  return (
    <SettingsSection id={group.id} heading={group.heading}>
      {group.switches.map(({ key, label }) => (
        <SettingsSwitch
          key={key}
          label={label}
          checked={settings[key]}
          onChange={(checked) => onChange({ [key]: checked })}
        />
      ))}
    </SettingsSection>
  );
}
