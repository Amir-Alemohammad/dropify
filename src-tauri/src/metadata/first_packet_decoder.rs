use std::path::Path;

use symphonia::core::codecs::audio::{AudioCodecParameters, AudioDecoderOptions};
use symphonia::core::codecs::CodecParameters;
use symphonia::core::formats::{FormatReader, TrackType};
use symphonia::core::packet::Packet;

use super::container_opener::ContainerOpener;
use crate::errors::AppError;

/// Proves a file's audio still opens: finds its first audio packet and decodes it.
/// A codec this build has no decoder for (such as Opus) counts as proven once the packet
/// was read.
pub struct FirstPacketDecoder;

impl FirstPacketDecoder {
    pub fn check(path: &Path) -> Result<(), AppError> {
        let mut format = ContainerOpener::open(path)
            .map_err(|_| Self::failure("the container cannot be opened"))?;
        let track = format
            .default_track(TrackType::Audio)
            .ok_or_else(|| Self::failure("the file has no audio track"))?;
        let track_id = track.id;
        let params = match &track.codec_params {
            Some(CodecParameters::Audio(params)) => params.clone(),
            _ => return Err(Self::failure("the audio track has no codec parameters")),
        };
        let packet = Self::first_packet(format.as_mut(), track_id)?;
        Self::decode(&params, &packet)
    }

    /// Decodes `packet`. Only a codec with no registered decoder is passed on the packet
    /// read alone; every decoder error is a failure.
    fn decode(params: &AudioCodecParameters, packet: &Packet) -> Result<(), AppError> {
        let codecs = symphonia::default::get_codecs();
        if codecs.get_audio_decoder(params.codec).is_none() {
            return Ok(());
        }
        let mut decoder = codecs
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .map_err(|e| Self::failure(e.to_string()))?;
        decoder
            .decode(packet)
            .map(drop)
            .map_err(|e| Self::failure(e.to_string()))
    }

    fn first_packet(format: &mut dyn FormatReader, track_id: u32) -> Result<Packet, AppError> {
        loop {
            let packet = format
                .next_packet()
                .map_err(|e| Self::failure(e.to_string()))?
                .ok_or_else(|| Self::failure("the file has no audio packet"))?;
            if packet.track_id == track_id {
                return Ok(packet);
            }
        }
    }

    fn failure(reason: impl Into<String>) -> AppError {
        AppError::Decode(format!("first packet: {}", reason.into()))
    }
}
