use std::path::Path;

use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::codecs::CodecParameters;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::{FormatReader, TrackType};
use symphonia::core::packet::Packet;

use super::DurationProbe;
use crate::errors::AppError;

/// Proves a file's audio still opens: finds its first audio packet and decodes it.
/// A codec this build has no decoder for counts as proven once the packet was read.
pub struct FirstPacketDecoder;

impl FirstPacketDecoder {
    pub fn check(path: &Path) -> Result<(), AppError> {
        let mut format = DurationProbe::open(path)
            .ok_or_else(|| Self::failure("the container cannot be opened"))?;
        let track = format
            .default_track(TrackType::Audio)
            .ok_or_else(|| Self::failure("the file has no audio track"))?;
        let track_id = track.id;
        let params = match &track.codec_params {
            Some(CodecParameters::Audio(params)) => params.clone(),
            _ => return Err(Self::failure("the audio track has no codec parameters")),
        };
        let packet = Self::first_packet(format.as_mut(), track_id)?;
        let decoder = symphonia::default::get_codecs()
            .make_audio_decoder(&params, &AudioDecoderOptions::default());
        match decoder {
            Ok(mut decoder) => decoder
                .decode(&packet)
                .map(drop)
                .map_err(|e| Self::failure(e.to_string())),
            Err(SymphoniaError::Unsupported(_)) => Ok(()),
            Err(error) => Err(Self::failure(error.to_string())),
        }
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
