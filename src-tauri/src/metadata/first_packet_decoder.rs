use std::path::Path;

use symphonia::core::codecs::audio::{AudioCodecParameters, AudioDecoderOptions};
use symphonia::core::packet::Packet;

use super::audio_container::AudioContainer;
use crate::errors::AppError;

/// Proves a file's audio still opens: finds its first audio packet and decodes it.
/// A codec this build has no decoder for (such as Opus) counts as proven once the packet
/// was read.
pub struct FirstPacketDecoder;

impl FirstPacketDecoder {
    pub fn check(path: &Path) -> Result<(), AppError> {
        let mut container = AudioContainer::open(path).map_err(|e| Self::failure(e.reason()))?;
        let packet = container
            .next_packet()
            .map_err(|e| Self::failure(e.to_string()))?
            .ok_or_else(|| Self::failure("the file has no audio packet"))?;
        Self::decode(&container.params, &packet)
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

    fn failure(reason: impl Into<String>) -> AppError {
        AppError::Decode(format!("first packet: {}", reason.into()))
    }
}
