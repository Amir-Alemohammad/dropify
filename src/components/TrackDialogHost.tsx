import { useTrackDialogStore } from "../state/useTrackDialogStore";
import { TagEditorDialog } from "./TagEditorDialog";
import { TrackPropertiesDialog } from "./TrackPropertiesDialog";

/** Shows the open track dialog, if any. Render it outside any list that an edit can empty. */
export function TrackDialogHost() {
  const dialog = useTrackDialogStore((state) => state.dialog);
  const close = useTrackDialogStore((state) => state.close);

  if (dialog?.kind === "edit") {
    return <TagEditorDialog trackId={dialog.id} onClose={close} />;
  }
  if (dialog?.kind === "properties") {
    return <TrackPropertiesDialog trackId={dialog.id} onClose={close} />;
  }
  return null;
}
