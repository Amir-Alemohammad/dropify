import type { SettingsSectionProps } from "../types/settings";

/** A headed group on the settings screen. */
export function SettingsSection({ id, heading, children }: SettingsSectionProps) {
  const headingId = `settings-${id}`;
  return (
    <section className="settings-section" aria-labelledby={headingId}>
      <h2 id={headingId} className="t-label">
        {heading}
      </h2>
      {children}
    </section>
  );
}
