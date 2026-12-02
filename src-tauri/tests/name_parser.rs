use dropify_lib::metadata::{KnownArtists, NameParser};
use std::sync::Arc;

fn parse(file_name: &str) -> (Option<String>, Option<String>) {
    let known = Arc::new(KnownArtists::new(vec!["Example".to_owned()]));
    let guess = NameParser::new(known).parse(file_name);
    (guess.artist, guess.title)
}

fn expect(artist: Option<&str>, title: Option<&str>) -> (Option<String>, Option<String>) {
    (artist.map(str::to_owned), title.map(str::to_owned))
}

#[test]
fn telegram_id_prefix_and_dash_split() {
    assert_eq!(
        parse("Example.mp3"),
        expect(Some("Example"), Some("Terror"))
    );
}

#[test]
fn underscores_and_bracketed_id() {
    assert_eq!(
        parse("Example"),
        expect(Some("Example"), Some("Ta"))
    );
}

#[test]
fn track_number_and_feat_kept_in_title() {
    assert_eq!(
        parse("Example.m4a"),
        expect(Some("Example"), Some("Example (feat. Example)"))
    );
}

#[test]
fn repeated_artist_is_removed() {
    assert_eq!(
        parse("Example.mp3"),
        expect(Some("Example"), Some("Estesnaei (feat. Sina Sae)"))
    );
}

#[test]
fn bar_suffix_cut_and_known_artist_prefix() {
    assert_eq!(
        parse("Example"),
        expect(Some("Example"), Some("Example"))
    );
}

#[test]
fn official_audio_marker_and_id_removed() {
    assert_eq!(
        parse("Example.m4a"),
        expect(Some("Example"), Some("Example"))
    );
}

#[test]
fn trailing_dash_digits_removed() {
    assert_eq!(
        parse("Example"),
        expect(None, Some("Example"))
    );
}

#[test]
fn digits_only_has_no_guess() {
    assert_eq!(parse("Example"), expect(None, None));
}

#[test]
fn channel_handle_removed() {
    assert_eq!(
        parse("Example"),
        expect(Some("Example"), Some("Example"))
    );
}

#[test]
fn bitrate_marker_removed() {
    assert_eq!(
        parse("Example.mp3"),
        expect(None, Some("Ranandegi Dar Masti"))
    );
}

#[test]
fn title_left_as_ft_is_missing() {
    assert_eq!(
        parse("Example"),
        expect(Some("Example"), None)
    );
}

#[test]
fn trailing_dash_trimmed() {
    assert_eq!(
        parse("Example.mp3"),
        expect(Some("Example"), Some("Example"))
    );
}

#[test]
fn two_digit_groups_only_has_no_guess() {
    assert_eq!(parse("Example"), expect(None, None));
}

#[test]
fn extra_dash_stays_in_title() {
    assert_eq!(
        parse("Example - Terror - Remix.mp3"),
        expect(Some("Example"), Some("Terror - Remix"))
    );
}

#[test]
fn name_that_only_starts_with_artist_letters_is_not_split() {
    assert_eq!(
        parse("Example"),
        expect(None, Some("Example"))
    );
}

#[test]
fn name_equal_to_known_artist_is_a_title() {
    assert_eq!(parse("Example"), expect(None, Some("Example")));
}

#[test]
fn mixed_persian_english_without_separator_keeps_persian_letters() {
    assert_eq!(
        parse("Example_می\u{200C}رسم_Young_Sudden.mp3"),
        expect(None, Some("Example می\u{200C}رسم Example"))
    );
}

#[test]
fn known_artists_can_be_replaced_after_a_scan() {
    let known = Arc::new(KnownArtists::new(vec![]));
    let parser = NameParser::new(Arc::clone(&known));
    assert_eq!(parser.parse("Example").artist, None);
    known.replace(vec!["Example".to_owned()]);
    assert_eq!(
        parser.parse("Example").artist.as_deref(),
        Some("Example")
    );
}

#[test]
fn longest_known_artist_wins() {
    let known = Arc::new(KnownArtists::new(vec![
        "Big".to_owned(),
        "Example".to_owned(),
    ]));
    assert_eq!(
        known.match_prefix("big_shaggy Song").as_deref(),
        Some("Example")
    );
}
