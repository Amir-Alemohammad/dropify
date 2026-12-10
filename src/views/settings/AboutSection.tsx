import { SettingsSection } from "../../components/SettingsSection";
import { SETTINGS_LABELS as LABELS } from "../../constants/labels";
import { THIRD_PARTY_LIBRARY_COUNT } from "../../constants/thirdParty";
import { useAppInfo } from "../../hooks/useAppInfo";

/** App name and version, where its files live, and the licenses note. */
export function AboutSection() {
  const { version, locations } = useAppInfo();

  return (
    <SettingsSection id="about" heading={LABELS.sections.about}>
      {version && <p className="t-body num">{LABELS.appName(version)}</p>}
      {locations && (
        <dl className="settings-locations">
          <dt>{LABELS.locations.config}</dt>
          <dd className="num">{locations.config}</dd>
          <dt>{LABELS.locations.data}</dt>
          <dd className="num">{locations.data}</dd>
          <dt>{LABELS.locations.cache}</dt>
          <dd className="num">{locations.cache}</dd>
        </dl>
      )}
      <div className="t-secondary">
        <p>
          <strong>{LABELS.licensesHeading}.</strong> {LABELS.licenseSummary}
        </p>
        <p>{LABELS.fontsLicense}</p>
        <p>{LABELS.librariesNote(THIRD_PARTY_LIBRARY_COUNT)}</p>
        <p className="num">{LABELS.licensesFolder}</p>
      </div>
    </SettingsSection>
  );
}
