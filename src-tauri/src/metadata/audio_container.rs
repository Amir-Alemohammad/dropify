use std::path::Path;

use symphonia::core::codecs::audio::well_known::CODEC_ID_MP3;
use symphonia::core::codecs::audio::{AudioCodecParameters, AudioDecoder, AudioDecoderOptions};
use symphonia::core::codecs::CodecParameters;
use symphonia::core::errors::Result as SymphoniaResult;
use symphonia::core::formats::{FormatReader, TrackType};
use symphonia::core::packet::Packet;
use symphonia::core::units::TimeBase;

use super::container_opener::ContainerOpener;
use super::DurationProbe;
use crate::errors::AppError;

/// An opened file narrowed to its default audio track: the setup that first-packet checks and
/// playback share. Reads from the file on demand.
pub(crate) struct AudioContainer {
    pub(crate) format: Box<dyn FormatReader>,
    pub(crate) track_id: u32,
    pub(crate) params: AudioCodecParameters,
    pub(crate) time_base: Option<TimeBase>,
    /// The length the container states, in milliseconds.
    pub(crate) declared_ms: Option<u64>,
    estimated_length: bool,
}

impl AudioContainer {
    pub(crate) fn open(path: &Path) -> Result<Self, AppError> {
        let format = ContainerOpener::open(path)?;
        let track = format
            .default_track(TrackType::Audio)
            .ok_or_else(|| AppError::Decode("the file has no audio track".to_owned()))?;
        let Some(CodecParameters::Audio(params)) = &track.codec_params else {
            return Err(AppError::Decode(
                "the audio track has no codec parameters".to_owned(),
            ));
        };
        // An MP3 with no Xing/Info/LAME header has only a length guessed from its bitrate.
        let estimated_length =
            params.codec == CODEC_ID_MP3 && track.delay.is_none() && track.padding.is_none();
        Ok(Self {
            track_id: track.id,
            time_base: track.time_base,
            declared_ms: DurationProbe::declared_millis(track),
            params: params.clone(),
            estimated_length,
            format,
        })
    }

    /// The next packet of the audio track; packets of other tracks are skipped.
    pub(crate) fn next_packet(&mut self) -> SymphoniaResult<Option<Packet>> {
        while let Some(packet) = self.format.next_packet()? {
            if packet.track_id == self.track_id {
                return Ok(Some(packet));
            }
        }
        Ok(None)
    }

    pub(crate) fn make_decoder(&self) -> SymphoniaResult<Box<dyn AudioDecoder>> {
        symphonia::default::get_codecs()
            .make_audio_decoder(&self.params, &AudioDecoderOptions::default())
    }

    /// True when `declared_ms` is a guess (an MP3 without a length header), not a stated length.
    pub(crate) fn has_estimated_length(&self) -> bool {
        self.estimated_length
    }
}
