import { useEffect, useState } from "react";

import { AppService } from "./services/AppService";

export default function App() {
  const [version, setVersion] = useState<string | null>(null);

  useEffect(() => {
    AppService.version()
      .then(setVersion)
      .catch(() => setVersion(null));
  }, []);

  return (
    <main>
      <h1>Dropify</h1>
      {version && <p className="about">Dropify {version}</p>}
    </main>
  );
}
