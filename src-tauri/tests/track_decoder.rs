mod common;

use std::path::Path;

use common::fixture;
use common::handmade_id3_tag::HandmadeId3Tag;
use dropify_lib::errors::AppError;
use dropify_lib::metadata::DurationProbe;
use dropify_lib::player::TrackDecoder;
use rodio::Source;

const DURATION_TOLERANCE_MS: i64 = 50;
const SEEK_TOLERANCE_MS: i64 = 500;
const SEEK_TARGET_MS: u64 = 2_000;

/// Decodes the whole file and returns its length in milliseconds.
fn decoded_length_ms(name: &str) -> i64 {
    decoded_path_length_ms(&fixture(name))
}

fn decoded_path_length_ms(path: &Path) -> i64 {
    let name = path.display();
    let mut decoder = TrackDecoder::open(path).expect("open");
    let failure = decoder.failure_slot();
    let (rate, channels) = (
        u64::from(decoder.sample_rate().get()),
        u64::from(decoder.channels().get()),
    );
    let mut samples = 0u64;
    for sample in decoder.by_ref() {
        assert!(sample.is_finite() && sample.abs() <= 1.5, "sample {sample}");
        samples += 1;
    }
    assert!(
        failure.take().is_none(),
        "{name} must decode without a failure"
    );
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
    decode_path_to_end_error(&fixture(name))
}

fn decode_path_to_end_error(path: &Path) -> Option<AppError> {
    match TrackDecoder::open(path) {
        Err(error) => Some(error),
        Ok(mut decoder) => {
            let failure = decoder.failure_slot();
            decoder.by_ref().for_each(drop);
            failure.take()
        }
    }
}

/// An interrupted download: an MP3 with no length header, cut in the middle of a frame.
#[test]
fn mp3_without_a_length_header_cut_mid_frame_fails_with_decode_failed() {
    let bytes = std::fs::read(fixture("tone-vbr-noxing.mp3")).expect("read fixture");
    let dir = tempfile::tempdir().expect("temp dir");
    let cut = dir.path().join("cut-noxing.mp3");
    std::fs::write(&cut, &bytes[..bytes.len() / 2 + 7]).expect("write cut file");
    let error = decode_path_to_end_error(&cut).expect("must fail");
    assert_eq!(error.code(), "decode_failed", "{error}");
}

#[test]
fn mp3_without_a_length_header_ending_cleanly_does_not_fail() {
    assert!(decode_to_end_error("tone-vbr-noxing.mp3").is_none());
}

#[test]
fn missing_file_is_an_io_error() {
    let error = open_error("absent.mp3");
    assert_eq!(error.code(), "io");
}

/// Seeks to `target_ms`, decodes to the end and checks position plus remainder against the
/// real length: a wrong landing spot shifts the sum.
fn assert_seek_keeps_the_timeline(name: &str, target_ms: u64, total_ms: i64) {
    assert_seek_keeps_the_path_timeline(&fixture(name), target_ms, total_ms);
}

fn assert_seek_keeps_the_path_timeline(path: &Path, target_ms: u64, total_ms: i64) {
    let name = &path.display().to_string();
    let mut decoder = TrackDecoder::open(path).expect("open");
    let landed = decoder.seek(target_ms).expect("seek") as i64;
    assert_close(landed, target_ms as i64, SEEK_TOLERANCE_MS, name);
    let per_ms = i64::from(decoder.sample_rate().get()) * i64::from(decoder.channels().get());
    let remaining_ms = decoder.by_ref().count() as i64 * 1000 / per_ms;
    assert_close(landed + remaining_ms, total_ms, 100, name);
}

#[test]
fn seek_keeps_the_timeline_with_a_xing_header() {
    assert_seek_keeps_the_timeline("tone-vbr.mp3", SEEK_TARGET_MS, 150_000);
}

#[test]
fn seek_keeps_the_timeline_without_a_xing_header() {
    assert_seek_keeps_the_timeline("tone-vbr-noxing.mp3", SEEK_TARGET_MS, 5_000);
}

#[test]
fn seek_beyond_the_guessed_length_of_an_mp3_still_works() {
    assert_seek_keeps_the_timeline("tone-vbr-noxing.mp3", 4_000, 5_000);
}

#[test]
fn seek_back_after_playing_works() {
    let mut decoder = TrackDecoder::open(&fixture("tone-vbr-noxing.mp3")).expect("open");
    decoder.seek(4_000).expect("seek forward");
    decoder.seek(1_000).expect("seek back");
    assert!(decoder.next().is_some());
}

#[test]
fn mp3_without_a_xing_header_reports_its_walked_length() {
    let path = fixture("tone-vbr-noxing.mp3");
    let info = TrackDecoder::probe(&path).expect("probe");
    assert_close(info.duration_ms as i64, 5_000, 100, "probe");
    let total = TrackDecoder::open(&path).expect("open").total_duration();
    assert_close(
        total.expect("total").as_millis() as i64,
        5_000,
        100,
        "total",
    );
}

#[test]
fn span_length_is_the_current_packet_in_whole_frames() {
    let mut decoder = TrackDecoder::open(&fixture("tone.flac")).expect("open");
    let channels = usize::from(decoder.channels().get());
    for _ in 0..3 {
        let span = decoder.current_span_len().expect("span");
        assert!(span > 0 && span.is_multiple_of(channels), "span {span}");
        let taken = decoder.by_ref().take(span).count();
        assert_eq!(taken, span);
    }
}

#[test]
fn a_failure_is_readable_after_the_source_is_moved() {
    let decoder = TrackDecoder::open(&fixture("truncated.mp3")).expect("open");
    let failure = decoder.failure_slot();
    let moved: Box<dyn Source> = Box::new(decoder);
    moved.for_each(drop);
    assert_eq!(failure.take().expect("failure").code(), "decode_failed");
}

#[test]
fn seek_past_the_end_fails() {
    let mut decoder = TrackDecoder::open(&fixture("tone.wav")).expect("open");
    assert!(decoder.seek(60_000).is_err());
}

/// A large cover whose bytes look like MPEG Layer I frames, as in some Telegram downloads (R104).
const LARGE_COVER_BYTES: usize = 150 * 1024;
const TONE_CBR_MS: i64 = 3_000;

/// The file opens as MP3 (not as the false frames inside its tags), and its length, decoding
/// and seeking all match the audio behind the tags.
fn assert_plays_the_audio_behind_its_tags(path: &Path) {
    let info = TrackDecoder::probe(path).expect("probe");
    assert_close(info.duration_ms as i64, TONE_CBR_MS, 100, "probe");
    let probed = DurationProbe::probe(path).expect("duration") as i64;
    assert_close(probed, TONE_CBR_MS, 100, "duration probe");
    assert_close(decoded_path_length_ms(path), TONE_CBR_MS, 100, "decode");
    assert_seek_keeps_the_path_timeline(path, 1_000, TONE_CBR_MS);
}

#[test]
fn mp3_behind_a_large_id3v2_3_tag_with_false_frame_headers_plays() {
    let dir = tempfile::tempdir().expect("temp dir");
    let tags = [HandmadeId3Tag::v2_3(LARGE_COVER_BYTES)];
    let path = HandmadeId3Tag::write_mp3(dir.path(), "tagged.mp3", &tags, &fixture("tone-cbr.mp3"));
    assert_plays_the_audio_behind_its_tags(&path);
}

#[test]
fn mp3_behind_several_id3v2_tags_plays() {
    let dir = tempfile::tempdir().expect("temp dir");
    let tags = [
        HandmadeId3Tag::v2_3(LARGE_COVER_BYTES),
        HandmadeId3Tag::v2_3(LARGE_COVER_BYTES / 2),
    ];
    let path = HandmadeId3Tag::write_mp3(dir.path(), "twice.mp3", &tags, &fixture("tone-cbr.mp3"));
    assert_plays_the_audio_behind_its_tags(&path);
}

#[test]
fn mp3_behind_an_id3v2_4_tag_with_a_footer_plays() {
    let dir = tempfile::tempdir().expect("temp dir");
    let tags = [HandmadeId3Tag::v2_4_with_footer(LARGE_COVER_BYTES)];
    let path = HandmadeId3Tag::write_mp3(dir.path(), "footer.mp3", &tags, &fixture("tone-cbr.mp3"));
    assert_plays_the_audio_behind_its_tags(&path);
}
