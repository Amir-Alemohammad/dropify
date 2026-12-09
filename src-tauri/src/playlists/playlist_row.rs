/// One `playlists` row. Internal: the UI gets a `Playlist`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaylistRow {
    pub id: i64,
    pub name: String,
    pub position: u32,
}
