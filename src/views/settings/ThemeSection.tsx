import { SettingsSection } from "../../components/SettingsSection";
import { SETTINGS_LABELS as LABELS } from "../../constants/labels";
import { THEME_CHOICES } from "../../constants/settings";
import type { ThemeSectionProps } from "../../types/settings";

/** System / Light / Dark. The saved choice reaches the page through ThemeController. */
export function ThemeSection({ settings, onChange }: ThemeSectionProps) {
  return (
    <SettingsSection id="appearance" heading={LABELS.sections.appearance}>
      <div role="radiogroup" aria-label={LABELS.theme} className="settings-choices">
        {THEME_CHOICES.map((choice) => (
          <label key={choice} className="settings-choice">
            <input
              type="radio"
              name="theme"
              checked={settings.theme === choice}
              onChange={() => onChange({ theme: choice })}
            />
            <span>{LABELS.themes[choice]}</span>
          </label>
        ))}
      </div>
    </SettingsSection>
  );
}
