import { useEffect, useState } from "react";

import { AppService } from "../services/AppService";
import type { AppLocations } from "../types/generated/AppLocations";

/** The app version and data folders; each stays null if the core cannot tell. */
export function useAppInfo(): { version: string | null; locations: AppLocations | null } {
  const [version, setVersion] = useState<string | null>(null);
  const [locations, setLocations] = useState<AppLocations | null>(null);

  useEffect(() => {
    AppService.version()
      .then(setVersion)
      .catch((error: unknown) => console.error("Could not read the app version", error));
    AppService.paths()
      .then(setLocations)
      .catch((error: unknown) => console.error("Could not read the data folders", error));
  }, []);

  return { version, locations };
}
