use std::sync::Arc;

use super::{LikeRepository, PlaylistName, PlaylistRepository, PlaylistRow};
use crate::constants::events::{LIBRARY_CHANGED, PLAYLISTS_CHANGED};
use crate::db::Database;
use crate::errors::AppError;
use crate::events::EventEmitter;
use crate::library::{Clock, TrackCatalog};
use crate::types::{AddResult, LibraryChanged, Playlist, Track, TrackId};

/// Playlists and likes. The only place that emits `playlists:changed`. Indexes the UI sends
/// count present tracks only; this maps them onto stored positions, which also count the
/// rows of missing tracks (kept so they return with the file, FR-007-8).
pub struct PlaylistService {
    playlists: PlaylistRepository,
    likes: LikeRepository,
    clock: Arc<dyn Clock>,
    catalog: Arc<TrackCatalog>,
    events: EventEmitter,
}

impl PlaylistService {
    pub fn new(
        db: Arc<Database>,
        clock: Arc<dyn Clock>,
        catalog: Arc<TrackCatalog>,
        events: EventEmitter,
    ) -> Self {
        Self {
            playlists: PlaylistRepository::new(db.clone()),
            likes: LikeRepository::new(db, clock.clone()),
            clock,
            catalog,
            events,
        }
    }

    /// Flips the like of a present track and announces the updated track.
    pub fn toggle_like(&self, id: TrackId) -> Result<Track, AppError> {
        self.catalog.ensure_present(id)?;
        self.likes.toggle(id)?;
        let track = self.catalog.track(id)?;
        self.events
            .emit(LIBRARY_CHANGED, &LibraryChanged::all(vec![track.clone()]));
        Ok(track)
    }

    /// Every playlist in sidebar order, with its present tracks only.
    pub fn list(&self) -> Result<Vec<Playlist>, AppError> {
        self.playlists
            .list()?
            .into_iter()
            .map(|row| self.view(row))
            .collect()
    }

    pub fn create(&self, name: &str) -> Result<Playlist, AppError> {
        let name = PlaylistName::validate(name)?;
        let id = self.playlists.create(&name, self.clock.now())?;
        self.announce_playlist(id)
    }

    pub fn rename(&self, id: i64, name: &str) -> Result<Playlist, AppError> {
        let name = PlaylistName::validate(name)?;
        self.playlists.rename(id, &name)?;
        self.announce_playlist(id)
    }

    /// Removes the playlist only; tracks and files stay (P2).
    pub fn delete(&self, id: i64) -> Result<(), AppError> {
        self.playlists.delete(id)?;
        self.announce();
        Ok(())
    }

    pub fn add(
        &self,
        playlist_id: i64,
        ids: &[TrackId],
        allow_duplicates: bool,
    ) -> Result<AddResult, AppError> {
        let result = self.playlists.append(playlist_id, ids, allow_duplicates)?;
        self.announce();
        Ok(result)
    }

    /// Removes the `index`-th present track of the playlist.
    pub fn remove(&self, playlist_id: i64, index: u32) -> Result<Playlist, AppError> {
        let position = self.stored_position(playlist_id, index)?;
        self.playlists.remove_at(playlist_id, position)?;
        self.announce_playlist(playlist_id)
    }

    /// Moves the present track at index `from` so it ends up at index `to`.
    pub fn move_item(&self, playlist_id: i64, from: u32, to: u32) -> Result<Playlist, AppError> {
        let from = self.stored_position(playlist_id, from)?;
        let to = self.stored_position(playlist_id, to)?;
        self.playlists.move_item(playlist_id, from, to)?;
        self.announce_playlist(playlist_id)
    }

    /// Moves the playlist at sidebar position `from` so it ends up at `to`.
    pub fn move_playlist(&self, from: u32, to: u32) -> Result<Playlist, AppError> {
        self.playlists.move_playlist(from, to)?;
        let moved = self.playlists.list()?.into_iter().nth(to as usize);
        let moved = moved.ok_or_else(|| AppError::NotFound(format!("playlist {to}")))?;
        self.announce_playlist(moved.id)
    }

    /// The stored position of the `index`-th present entry.
    fn stored_position(&self, playlist_id: i64, index: u32) -> Result<u32, AppError> {
        self.playlists
            .items(playlist_id)?
            .into_iter()
            .filter(|entry| entry.present)
            .nth(index as usize)
            .map(|entry| entry.position)
            .ok_or_else(|| AppError::InvalidInput(format!("index {index} is outside the list")))
    }

    fn view(&self, row: PlaylistRow) -> Result<Playlist, AppError> {
        let track_ids = self
            .playlists
            .items(row.id)?
            .into_iter()
            .filter(|entry| entry.present)
            .map(|entry| entry.track_id)
            .collect();
        Ok(Playlist {
            id: row.id,
            name: row.name,
            track_ids,
            position: row.position,
        })
    }

    /// Sends the new playlists and returns the one that changed.
    fn announce_playlist(&self, id: i64) -> Result<Playlist, AppError> {
        let all = self.list()?;
        self.events.emit(PLAYLISTS_CHANGED, &all);
        all.into_iter()
            .find(|playlist| playlist.id == id)
            .ok_or_else(|| AppError::NotFound(format!("playlist {id}")))
    }

    fn announce(&self) {
        match self.list() {
            Ok(all) => self.events.emit(PLAYLISTS_CHANGED, &all),
            Err(error) => tracing::warn!(%error, "cannot read playlists to announce them"),
        }
    }
}
