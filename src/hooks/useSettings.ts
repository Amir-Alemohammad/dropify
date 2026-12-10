import { useEffect, useState } from "react";

import { SETTINGS_LABELS } from "../constants/labels";
import { SETTINGS_CHANGED } from "../constants/events";
import { SettingsService } from "../services/SettingsService";
import { TauriBridge } from "../services/TauriBridge";
import { useUiStore } from "../state/useUiStore";
import type { Settings } from "../types/generated/Settings";
import type { SettingsChange } from "../types/settings";
import { errorMessage } from "../utils/errorMessage";

/** The saved settings (null until loaded), kept current by `settings:changed`, and a way to change them. */
export function useSettings(): { settings: Settings | null; change: SettingsChange } {
  const [settings, setSettings] = useState<Settings | null>(null);
  const showToast = useUiStore((state) => state.showToast);

  useEffect(() => {
    let active = true;
    let unlisten = () => {};
    const report = (failure: unknown) =>
      showToast(SETTINGS_LABELS.saveFailed(errorMessage(failure)));
    TauriBridge.listen<Settings>(SETTINGS_CHANGED, (changed) => active && setSettings(changed))
      .then((stop) => (active ? (unlisten = stop) : stop()))
      .catch(report);
    SettingsService.get()
      .then((loaded) => active && setSettings((current) => current ?? loaded))
      .catch(report);
    return () => {
      active = false;
      unlisten();
    };
  }, [showToast]);

  const change: SettingsChange = (patch) => {
    SettingsService.update(patch).catch((failure: unknown) =>
      showToast(SETTINGS_LABELS.saveFailed(errorMessage(failure))),
    );
  };

  return { settings, change };
}
