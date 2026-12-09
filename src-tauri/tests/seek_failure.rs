use std::io::{Error as IoError, ErrorKind};

use dropify_lib::player::SeekFailure;
use symphonia::core::errors::{Error, SeekErrorKind};

fn is_past_end(error: Error) -> bool {
    matches!(SeekFailure::from_reader(error), SeekFailure::PastEnd)
}

fn failure_code(error: Error) -> &'static str {
    match SeekFailure::from_reader(error) {
        SeekFailure::Failed(error) => error.code(),
        SeekFailure::PastEnd => panic!("a read failure must not count as the end"),
    }
}

#[test]
fn an_out_of_range_position_is_past_the_end() {
    assert!(is_past_end(Error::SeekError(SeekErrorKind::OutOfRange)));
}

#[test]
fn running_into_the_end_of_the_file_is_past_the_end() {
    let eof = IoError::new(ErrorKind::UnexpectedEof, "end of file");
    assert!(is_past_end(Error::IoError(eof)));
}

#[test]
fn a_read_error_is_a_failure() {
    let broken = IoError::other("input/output error");
    assert_eq!(failure_code(Error::IoError(broken)), "decode_failed");
}

#[test]
fn a_damaged_stream_is_a_failure() {
    assert_eq!(
        failure_code(Error::DecodeError("invalid frame")),
        "decode_failed"
    );
}

#[test]
fn an_unsupported_feature_is_a_failure() {
    assert_eq!(
        failure_code(Error::Unsupported("feature")),
        "unsupported_codec"
    );
}

#[test]
fn past_the_end_becomes_a_decode_error_for_a_plain_seek() {
    assert_eq!(SeekFailure::PastEnd.into_error().code(), "decode_failed");
}
