import type { SettingsSwitchProps } from "../types/settings";

/** An on/off setting: a real checkbox with the switch role, so the keyboard and screen readers work. */
export function SettingsSwitch({ label, checked, onChange }: SettingsSwitchProps) {
  return (
    <label className="settings-switch">
      <input
        type="checkbox"
        role="switch"
        checked={checked}
        onChange={(event) => onChange(event.target.checked)}
      />
      <span>{label}</span>
    </label>
  );
}
