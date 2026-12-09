use std::sync::Arc;

use super::{LikeRepository, PlaylistName, PlaylistRepository, PlaylistRow};
use crate::constants::events::{LIBRARY_CHANGED, PLAYLISTS_CHANGED};
use crate::db::Database;
use crate::errors::AppError;
use crate::events::EventEmitter;
use crate::library::{Clock, TrackCatalog};
use crate::types::{AddResult, LibraryChanged, Playlist, Track, TrackId};

/// Playlists and likes. The only place that emits `playlists:changed`. Indexes the UI sends
/// count present tracks only; the repository maps them inside its transaction, because rows
/// of missing tracks are kept so they return with the file (FR-007-8).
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
        let mut track = self.catalog.track(id)?;
        self.likes.toggle(id)?;
        track.liked_at = self.likes.liked_at(id)?;
        track.liked = track.liked_at.is_some();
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
        self.announce().map(drop)
    }

    pub fn add(
        &self,
        playlist_id: i64,
        ids: &[TrackId],
        allow_duplicates: bool,
    ) -> Result<AddResult, AppError> {
        let result = self.playlists.append(playlist_id, ids, allow_duplicates)?;
        self.announce()?;
        Ok(result)
    }

    /// Removes the `index`-th present track of the playlist.
    pub fn remove(&self, playlist_id: i64, index: u32) -> Result<Playlist, AppError> {
        self.playlists.remove_present_at(playlist_id, index)?;
        self.announce_playlist(playlist_id)
    }

    /// Moves the present track at index `from` so it ends up at index `to`.
    pub fn move_item(&self, playlist_id: i64, from: u32, to: u32) -> Result<Playlist, AppError> {
        self.playlists.move_present(playlist_id, from, to)?;
        self.announce_playlist(playlist_id)
    }

    /// Moves the playlist at sidebar position `from` so it ends up at `to`.
    pub fn move_playlist(&self, from: u32, to: u32) -> Result<Playlist, AppError> {
        self.playlists.move_playlist(from, to)?;
        let all = self.announce()?;
        all.into_iter()
            .nth(to as usize)
            .ok_or_else(|| AppError::InvalidInput(format!("position {to} is outside the list")))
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
        self.announce()?
            .into_iter()
            .find(|playlist| playlist.id == id)
            .ok_or_else(|| AppError::NotFound(format!("playlist {id}")))
    }

    /// Reads and sends every playlist. A read failing after the write committed is returned
    /// to the caller, so the UI refetches; this is the one policy for every mutation.
    fn announce(&self) -> Result<Vec<Playlist>, AppError> {
        let all = self.list()?;
        self.events.emit(PLAYLISTS_CHANGED, &all);
        Ok(all)
    }
}
