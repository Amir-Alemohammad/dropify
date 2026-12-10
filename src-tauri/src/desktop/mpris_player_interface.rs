use mpris_server::zbus::{self, fdo};
use mpris_server::{
    LoopStatus, Metadata, PlaybackRate, PlaybackStatus, PlayerInterface, Time,
    TrackId as MprisTrackId, Volume,
};

use super::{MprisError, MprisInterface, MprisMetadataMapper, MprisStateView};
use crate::constants::mpris::MPRIS_PLAYBACK_RATE;

/// `org.mpris.MediaPlayer2.Player`: calls go to the player through `MprisActions`.
impl PlayerInterface for MprisInterface {
    async fn next(&self) -> fdo::Result<()> {
        self.actions().next().map_err(MprisError::call)
    }

    async fn previous(&self) -> fdo::Result<()> {
        self.actions().previous().map_err(MprisError::call)
    }

    async fn pause(&self) -> fdo::Result<()> {
        self.actions().pause().map_err(MprisError::call)
    }

    async fn play_pause(&self) -> fdo::Result<()> {
        self.actions().play_pause().map_err(MprisError::call)
    }

    async fn stop(&self) -> fdo::Result<()> {
        self.actions().stop().map_err(MprisError::call)
    }

    async fn play(&self) -> fdo::Result<()> {
        self.actions().play().map_err(MprisError::call)
    }

    async fn seek(&self, offset: Time) -> fdo::Result<()> {
        self.actions().seek_by(offset).map_err(MprisError::call)
    }

    async fn set_position(&self, track_id: MprisTrackId, position: Time) -> fdo::Result<()> {
        self.actions()
            .set_position(&track_id, position)
            .map_err(MprisError::call)
    }

    async fn open_uri(&self, _uri: String) -> fdo::Result<()> {
        Err(fdo::Error::NotSupported(
            "Dropify plays its own library".to_owned(),
        ))
    }

    async fn playback_status(&self) -> fdo::Result<PlaybackStatus> {
        Ok(MprisStateView::playback_status(&self.state()?))
    }

    async fn loop_status(&self) -> fdo::Result<LoopStatus> {
        Ok(MprisMetadataMapper::loop_status(self.state()?.repeat))
    }

    async fn set_loop_status(&self, loop_status: LoopStatus) -> zbus::Result<()> {
        self.actions()
            .set_loop_status(loop_status)
            .map_err(MprisError::write)
    }

    async fn rate(&self) -> fdo::Result<PlaybackRate> {
        Ok(MPRIS_PLAYBACK_RATE)
    }

    async fn set_rate(&self, _rate: PlaybackRate) -> zbus::Result<()> {
        Ok(())
    }

    async fn shuffle(&self) -> fdo::Result<bool> {
        Ok(self.state()?.shuffle)
    }

    async fn set_shuffle(&self, shuffle: bool) -> zbus::Result<()> {
        self.actions()
            .set_shuffle(shuffle)
            .map_err(MprisError::write)
    }

    async fn metadata(&self) -> fdo::Result<Metadata> {
        let state = self.state()?;
        Ok(MprisStateView::metadata(
            &state,
            self.track(&state).as_ref(),
        ))
    }

    async fn volume(&self) -> fdo::Result<Volume> {
        Ok(MprisStateView::volume(&self.state()?))
    }

    async fn set_volume(&self, volume: Volume) -> zbus::Result<()> {
        self.actions().set_volume(volume).map_err(MprisError::write)
    }

    async fn position(&self) -> fdo::Result<Time> {
        Ok(MprisMetadataMapper::time(self.state()?.position_ms))
    }

    async fn minimum_rate(&self) -> fdo::Result<PlaybackRate> {
        Ok(MPRIS_PLAYBACK_RATE)
    }

    async fn maximum_rate(&self) -> fdo::Result<PlaybackRate> {
        Ok(MPRIS_PLAYBACK_RATE)
    }

    async fn can_go_next(&self) -> fdo::Result<bool> {
        self.loaded()
    }

    async fn can_go_previous(&self) -> fdo::Result<bool> {
        self.loaded()
    }

    async fn can_play(&self) -> fdo::Result<bool> {
        self.loaded()
    }

    async fn can_pause(&self) -> fdo::Result<bool> {
        self.loaded()
    }

    async fn can_seek(&self) -> fdo::Result<bool> {
        self.loaded()
    }

    /// Always true: the spec does not let it change, and media keys are ignored while false.
    async fn can_control(&self) -> fdo::Result<bool> {
        Ok(true)
    }
}
