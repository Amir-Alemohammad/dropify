import { useEffect, useState } from "react";

import { AppService } from "../services/AppService";

export function AboutLine() {
  const [version, setVersion] = useState<string | null>(null);

  useEffect(() => {
    AppService.version()
      .then(setVersion)
      .catch((error: unknown) => {
        console.error("Could not read the app version", error);
        setVersion(null);
      });
  }, []);

  if (!version) return null;
  return <p className="about t-secondary num">Dropify {version}</p>;
}
