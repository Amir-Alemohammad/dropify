mod common;

use common::fixture;
use dropify_lib::errors::AppError;
use dropify_lib::player::TrackDecoder;
use rodio::Source;

const DURATION_TOLERANCE_MS: i64 = 50;
const SEEK_TOLERANCE_MS: i64 = 500;
const SEEK_TARGET_MS: u64 = 2_000;

/// Decodes the whole file and returns its length in milliseconds.
fn decoded_length_ms(name: &str) -> i64 {
    let mut decoder = TrackDecoder::open(&fixture(name)).expect("open");
    let (rate, channels) = (
        u64::from(decoder.sample_rate().get()),
        u64::from(decoder.channels().get()),
    );
    let mut samples = 0u64;
    for sample in decoder.by_ref() {
        assert!(sample.is_finite() && sample.abs() <= 1.5, "sample {sample}");
        samples += 1;
    }
    assert!(decoder.failure().is_none(), "{:?}", decoder.failure());
    (samples * 1000 / (rate * channels)) as i64
}

fn open_error(name: &str) -> AppError {
    match TrackDecoder::open(&fixture(name)) {
        Ok(_) => panic!("{name} must not open"),
        Err(error) => error,
    }
}

fn assert_close(actual: i64, expected: i64, tolerance: i64, what: &str) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{what}: {actual} ms, expected {expected} ms +-{tolerance}"
    );
}

#[test]
fn every_supported_format_decodes_to_its_length() {
    let cases = [
        ("tone-cbr.mp3", 3_000),
        ("tone-vbr.mp3", 150_000),
        ("tone.m4a", 3_000),
        ("tone.flac", 3_000),
        ("tone.ogg", 3_000),
        ("tone.wav", 3_000),
    ];
    for (name, expected_ms) in cases {
        assert_close(
            decoded_length_ms(name),
            expected_ms,
            DURATION_TOLERANCE_MS,
            name,
        );
    }
}

#[test]
fn probe_reports_length_rate_and_channels() {
    let info = TrackDecoder::probe(&fixture("tone.wav")).expect("probe");
    assert_close(info.duration_ms as i64, 3_000, DURATION_TOLERANCE_MS, "wav");
    assert_eq!((info.sample_rate, info.channels), (8_000, 1));
}

#[test]
fn mp3_without_a_xing_header_decodes_in_full() {
    assert_close(
        decoded_length_ms("tone-vbr-noxing.mp3"),
        5_000,
        100,
        "no-xing mp3",
    );
}

#[test]
fn opus_is_an_unsupported_codec() {
    let error = open_error("tone-opus.ogg");
    assert_eq!(error.code(), "unsupported_codec", "{error}");
    let error = TrackDecoder::probe(&fixture("tone-opus.ogg")).expect_err("must fail");
    assert_eq!(error.code(), "unsupported_codec", "{error}");
}

#[test]
fn truncated_file_fails_with_decode_failed() {
    let error = decode_to_end_error("truncated.mp3").expect("must fail");
    assert_eq!(error.code(), "decode_failed", "{error}");
}

/// The error `open` returns, or the failure the source records when the stream ends early.
fn decode_to_end_error(name: &str) -> Option<AppError> {
    match TrackDecoder::open(&fixture(name)) {
        Err(error) => Some(error),
        Ok(mut decoder) => {
            decoder.by_ref().for_each(drop);
            decoder.take_failure()
        }
    }
}

#[test]
fn missing_file_is_an_io_error() {
    let error = open_error("absent.mp3");
    assert_eq!(error.code(), "io");
}

#[test]
fn seek_lands_near_the_target_with_and_without_xing() {
    for name in ["tone-vbr.mp3", "tone-vbr-noxing.mp3"] {
        let mut decoder = TrackDecoder::open(&fixture(name)).expect("open");
        let landed = decoder.seek(SEEK_TARGET_MS).expect("seek");
        assert_close(
            landed as i64,
            SEEK_TARGET_MS as i64,
            SEEK_TOLERANCE_MS,
            name,
        );
        assert!(
            decoder.next().is_some(),
            "{name} yields samples after a seek"
        );
    }
}

#[test]
fn seek_then_decode_yields_the_remaining_length() {
    let mut decoder = TrackDecoder::open(&fixture("tone-vbr-noxing.mp3")).expect("open");
    let landed = decoder.seek(SEEK_TARGET_MS).expect("seek") as i64;
    let rate = i64::from(decoder.sample_rate().get());
    let remaining_ms = decoder.by_ref().count() as i64 * 1000 / rate;
    assert_close(landed + remaining_ms, 5_000, 150, "position plus remainder");
}

#[test]
fn seek_past_the_end_fails() {
    let mut decoder = TrackDecoder::open(&fixture("tone.wav")).expect("open");
    assert!(decoder.seek(60_000).is_err());
}
