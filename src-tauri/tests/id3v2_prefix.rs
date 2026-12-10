mod common;

use std::io::Cursor;

use common::handmade_id3_tag::HandmadeId3Tag;
use dropify_lib::metadata::Id3v2Prefix;

/// Bytes standing in for the audio after the tags.
const AUDIO: [u8; 64] = [0xAB; 64];

fn prefix_of(bytes: &[u8]) -> u64 {
    Id3v2Prefix::length(&mut Cursor::new(bytes)).expect("length")
}

/// An ID3v2 header: version `major`.0, `flags`, and `size` as four syncsafe bytes.
fn header(major: u8, flags: u8, size: [u8; 4]) -> Vec<u8> {
    let mut header = b"ID3".to_vec();
    header.extend([major, 0, flags]);
    header.extend(size);
    header
}

fn with_audio(mut bytes: Vec<u8>) -> Vec<u8> {
    bytes.extend(AUDIO);
    bytes
}

#[test]
fn a_file_without_a_tag_has_no_prefix() {
    assert_eq!(prefix_of(&AUDIO), 0);
    assert_eq!(prefix_of(b""), 0);
    assert_eq!(prefix_of(b"ID"), 0);
}

#[test]
fn a_tag_is_its_header_plus_its_declared_size() {
    let mut file = header(3, 0, [0, 0, 1, 2]);
    file.extend(vec![0; 130]);
    assert_eq!(prefix_of(&with_audio(file)), 140);
}

#[test]
fn the_footer_flag_adds_exactly_ten_bytes() {
    let mut file = header(4, 0x10, [0, 0, 0, 5]);
    file.extend([0; 5]);
    file.extend(b"3DI\x04\x00\x10\x00\x00\x00\x05");
    assert_eq!(prefix_of(&with_audio(file)), 25);
}

#[test]
fn tags_in_a_row_are_all_skipped() {
    let mut file = header(3, 0, [0, 0, 0, 4]);
    file.extend([0; 4]);
    file.extend(header(4, 0, [0, 0, 0, 6]));
    file.extend([0; 6]);
    assert_eq!(prefix_of(&with_audio(file)), 14 + 16);
}

#[test]
fn a_handmade_tag_is_measured_to_its_last_byte() {
    for tag in [
        HandmadeId3Tag::v2_3(1_000),
        HandmadeId3Tag::v2_4_with_footer(1_000),
    ] {
        let bytes = tag.bytes();
        let tag_len = bytes.len() as u64;
        assert_eq!(prefix_of(&with_audio(bytes)), tag_len);
    }
}

#[test]
fn a_header_cut_short_is_not_skipped() {
    assert_eq!(prefix_of(b"ID3\x03\x00\x00\x00"), 0);
}

#[test]
fn a_size_past_the_end_of_the_file_is_not_skipped() {
    let mut file = header(3, 0, [0, 0, 1, 0]);
    file.extend([0; 100]);
    assert_eq!(prefix_of(&file), 0);
}

#[test]
fn a_footer_past_the_end_of_the_file_is_not_skipped() {
    let mut file = header(4, 0x10, [0, 0, 0, 5]);
    file.extend([0; 5]);
    assert_eq!(prefix_of(&file), 0);
}

#[test]
fn a_size_byte_with_its_top_bit_set_is_not_skipped() {
    let mut file = header(3, 0, [0, 0, 0, 0x85]);
    file.extend(vec![0; 200]);
    assert_eq!(prefix_of(&file), 0);
}

#[test]
fn an_unknown_version_is_not_skipped() {
    for (major, revision) in [(0xFF, 0), (1, 0), (5, 0), (3, 0xFF)] {
        let mut file = b"ID3".to_vec();
        file.extend([major, revision, 0, 0, 0, 0, 4]);
        file.extend(AUDIO);
        assert_eq!(prefix_of(&file), 0, "version {major}.{revision}");
    }
}

#[test]
fn a_bad_second_tag_drops_the_whole_skip() {
    let mut file = header(3, 0, [0, 0, 0, 4]);
    file.extend([0; 4]);
    file.extend(header(3, 0, [0, 0, 2, 0]));
    assert_eq!(prefix_of(&with_audio(file)), 0);
}
