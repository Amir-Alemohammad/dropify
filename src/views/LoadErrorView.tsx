import { Icon } from "../components/Icon";
import { LOAD_ERROR_LABELS as LABELS } from "../constants/labels";
import type { AppErrorPayload } from "../types/generated/AppErrorPayload";

/** Shown instead of the library when it could not be loaded at start, such as a database that did not open (FR-002-12). */
export function LoadErrorView({ error }: { error: AppErrorPayload }) {
  return (
    <section className="choose-folder" role="alert" aria-labelledby="load-error-title">
      <Icon name="folder" size={32} />
      <h2 id="load-error-title" className="t-view-title">
        {LABELS.heading}
      </h2>
      <p className="folder-error">{error.message}</p>
      <p className="t-secondary">{LABELS.hint}</p>
    </section>
  );
}
