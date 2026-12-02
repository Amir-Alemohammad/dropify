import { useEffect, useState } from "react";

import { AppService } from "../services/AppService";

export function Sidebar() {
  const [version, setVersion] = useState<string | null>(null);

  useEffect(() => {
    AppService.version()
      .then(setVersion)
      .catch(() => setVersion(null));
  }, []);

  return (
    <nav aria-label="Sidebar">
      <h1>Dropify</h1>
      <p>Library navigation</p>
      {version && <p className="about">Dropify {version}</p>}
    </nav>
  );
}
