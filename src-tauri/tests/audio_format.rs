use std::collections::HashSet;

use dropify_lib::constants::formats::SUPPORTED_EXTENSIONS;
use dropify_lib::types::AudioFormat;

#[test]
fn every_supported_extension_maps_to_a_format() {
    for extension in SUPPORTED_EXTENSIONS {
        assert!(
            AudioFormat::from_extension(extension).is_some(),
            "{extension} has no format"
        );
        assert!(AudioFormat::from_extension(&extension.to_uppercase()).is_some());
    }
}

#[test]
fn all_five_variants_are_reached_by_the_supported_extensions() {
    let formats: HashSet<AudioFormat> = SUPPORTED_EXTENSIONS
        .iter()
        .filter_map(|e| AudioFormat::from_extension(e))
        .collect();
    assert_eq!(formats.len(), 5);
}

#[test]
fn unsupported_extensions_give_none() {
    for extension in ["txt", "opus", "aac", ""] {
        assert_eq!(AudioFormat::from_extension(extension), None);
    }
}

#[test]
fn db_string_round_trips_for_every_format() {
    for format in [
        AudioFormat::Mp3,
        AudioFormat::M4a,
        AudioFormat::Flac,
        AudioFormat::OggVorbis,
        AudioFormat::Wav,
    ] {
        assert_eq!(AudioFormat::from_db_str(format.as_db_str()), Some(format));
    }
}
