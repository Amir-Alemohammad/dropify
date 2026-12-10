/** Event names emitted by the core; keep in sync with `src-tauri/src/constants/events.rs`. */
export const SETTINGS_CHANGED = "settings:changed";
export const LIBRARY_CHANGED = "library:changed";
export const LIBRARY_SCAN_PROGRESS = "library:scan-progress";
export const LIBRARY_SCAN_FINISHED = "library:scan-finished";
export const LIBRARY_NEW_TRACKS = "library:new-tracks";
export const FOLDER_STATUS = "folder:status";
export const PLAYER_STATE = "player:state";
export const PLAYER_POSITION = "player:position";
export const PLAYER_QUEUE = "player:queue";
export const PLAYER_ERROR = "player:error";
export const PLAYLISTS_CHANGED = "playlists:changed";
/** A notice waits in the core; take it with `take_pending_notice`. */
export const NOTICE_PENDING = "app:notice-pending";
