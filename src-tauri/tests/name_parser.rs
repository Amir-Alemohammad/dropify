use dropify_lib::metadata::{KnownArtists, NameParser};
use std::sync::Arc;

fn parse(file_name: &str) -> (Option<String>, Option<String>) {
    let known = Arc::new(KnownArtists::new(vec!["Rad Namdar".to_owned()]));
    let guess = NameParser::new(known).parse(file_name);
    (guess.artist, guess.title)
}

fn expect(artist: Option<&str>, title: Option<&str>) -> (Option<String>, Option<String>) {
    (artist.map(str::to_owned), title.map(str::to_owned))
}

#[test]
fn telegram_id_prefix_and_dash_split() {
    assert_eq!(
        parse("1779036482_Kavian - Lantern.mp3"),
        expect(Some("Kavian"), Some("Lantern"))
    );
}

#[test]
fn underscores_and_bracketed_id() {
    assert_eq!(
        parse("Rad_Namdar_-_Mah [Qw8rT5nBc2e].mp3"),
        expect(Some("Rad Namdar"), Some("Mah"))
    );
}

#[test]
fn track_number_and_feat_kept_in_title() {
    assert_eq!(
        parse("01. Old Harbor, Kavian - SIREN11 (feat. Kavian).m4a"),
        expect(Some("Old Harbor, Kavian"), Some("SIREN11 (feat. Kavian)"))
    );
}

#[test]
fn repeated_artist_is_removed() {
    assert_eq!(
        parse("1671830492_Darya - Darya - Sepideh (feat. Nima Roo).mp3"),
        expect(Some("Darya"), Some("Sepideh (feat. Nima Roo)"))
    );
}

#[test]
fn bar_suffix_cut_and_known_artist_prefix() {
    assert_eq!(
        parse("Rad_Namdar_Gole_Sorkh_｜_OFFICIAL_TRACK_راد_نامدار_گل_سرخ_kP4zWq8Ye.m4a"),
        expect(Some("Rad Namdar"), Some("Gole Sorkh"))
    );
}

#[test]
fn official_audio_marker_and_id_removed() {
    assert_eq!(
        parse("Darya - Parvaz I Official Audio [mXk3J9aL-d7].m4a"),
        expect(Some("Darya"), Some("Parvaz"))
    );
}

#[test]
fn trailing_dash_digits_removed() {
    assert_eq!(
        parse("Shabe Barooni-1473829015.mp3"),
        expect(None, Some("Shabe Barooni"))
    );
}

#[test]
fn digits_only_has_no_guess() {
    assert_eq!(parse("3095571846.mp3"), expect(None, None));
}

#[test]
fn channel_handle_removed() {
    assert_eq!(
        parse("@NewTracks - Rooya - Quiet Storm.mp3"),
        expect(Some("Rooya"), Some("Quiet Storm"))
    );
}

#[test]
fn bitrate_marker_removed() {
    assert_eq!(
        parse("Pedalzani Dar Baran (320).mp3"),
        expect(None, Some("Pedalzani Dar Baran"))
    );
}

#[test]
fn title_left_as_ft_is_missing() {
    assert_eq!(
        parse("Rad_Namdar_ft._ [Hv2pRz6QyUo].mp3"),
        expect(Some("Rad Namdar"), None)
    );
}

#[test]
fn trailing_dash_trimmed() {
    assert_eq!(
        parse("Hinata - 044K -.mp3"),
        expect(Some("Hinata"), Some("044K"))
    );
}

#[test]
fn two_digit_groups_only_has_no_guess() {
    assert_eq!(parse("20481_1760224581337.mp3"), expect(None, None));
}

#[test]
fn extra_dash_stays_in_title() {
    assert_eq!(
        parse("Kavian - Lantern - Remix.mp3"),
        expect(Some("Kavian"), Some("Lantern - Remix"))
    );
}

#[test]
fn name_that_only_starts_with_artist_letters_is_not_split() {
    assert_eq!(
        parse("Rad Namdaar Mah.mp3"),
        expect(None, Some("Rad Namdaar Mah"))
    );
}

#[test]
fn name_equal_to_known_artist_is_a_title() {
    assert_eq!(parse("Rad Namdar.mp3"), expect(None, Some("Rad Namdar")));
}

#[test]
fn mixed_persian_english_without_separator_keeps_persian_letters() {
    assert_eq!(
        parse("Rooya_رو\u{200C}یا_Quiet_Storm.mp3"),
        expect(None, Some("Rooya رو\u{200C}یا Quiet Storm"))
    );
}

#[test]
fn known_artists_can_be_replaced_after_a_scan() {
    let known = Arc::new(KnownArtists::new(vec![]));
    let parser = NameParser::new(Arc::clone(&known));
    assert_eq!(parser.parse("Kavian Lantern.mp3").artist, None);
    known.replace(vec!["Kavian".to_owned()]);
    assert_eq!(
        parser.parse("Kavian Lantern.mp3").artist.as_deref(),
        Some("Kavian")
    );
}

#[test]
fn longest_known_artist_wins() {
    let known = Arc::new(KnownArtists::new(vec![
        "Big".to_owned(),
        "Old Harbor".to_owned(),
    ]));
    assert_eq!(
        known.match_prefix("old_harbor Song").as_deref(),
        Some("Old Harbor")
    );
}

fn known_kavian_and_rad(name: &str) -> (Option<String>, Option<String>) {
    let known = Arc::new(KnownArtists::new(vec![
        "Kavian".to_owned(),
        "Rad Namdar".to_owned(),
    ]));
    let guess = NameParser::new(known).parse(name);
    (guess.artist, guess.title)
}

#[test]
fn known_artist_followed_by_hyphen_leaves_clean_title() {
    assert_eq!(
        known_kavian_and_rad("Kavian-Lantern.mp3"),
        expect(Some("Kavian"), Some("Lantern"))
    );
    assert_eq!(
        known_kavian_and_rad("Rad Namdar-Mah.mp3"),
        expect(Some("Rad Namdar"), Some("Mah"))
    );
    assert_eq!(
        known_kavian_and_rad("Rad Namdar -Mah.mp3"),
        expect(Some("Rad Namdar"), Some("Mah"))
    );
}

#[test]
fn bracketed_video_markers_are_cut() {
    assert_eq!(
        parse("Kavian - Lantern (Official Video).mp3"),
        expect(Some("Kavian"), Some("Lantern"))
    );
    assert_eq!(
        parse("Kavian - Lantern [Official Music Video].mp3"),
        expect(Some("Kavian"), Some("Lantern"))
    );
    assert_eq!(
        parse("Kavian - Lantern (lyrics).mp3"),
        expect(Some("Kavian"), Some("Lantern"))
    );
    assert_eq!(
        parse("Kavian - Lantern [Visualizer].mp3"),
        expect(Some("Kavian"), Some("Lantern"))
    );
}

#[test]
fn feat_brackets_are_kept() {
    assert_eq!(
        parse("Kavian - Lantern (feat. X).mp3"),
        expect(Some("Kavian"), Some("Lantern (feat. X)"))
    );
}

#[test]
fn en_and_em_dash_split_like_hyphen() {
    assert_eq!(
        parse("Kavian – Lantern.mp3"),
        expect(Some("Kavian"), Some("Lantern"))
    );
    assert_eq!(
        parse("Kavian — Lantern.mp3"),
        expect(Some("Kavian"), Some("Lantern"))
    );
}

#[test]
fn leading_track_number_with_dash_or_dot_is_removed() {
    assert_eq!(
        parse("01 - Kavian - Lantern.mp3"),
        expect(Some("Kavian"), Some("Lantern"))
    );
    assert_eq!(parse("01.Lantern.mp3"), expect(None, Some("Lantern")));
    assert_eq!(parse("01- Lantern.mp3"), expect(None, Some("Lantern")));
}

#[test]
fn number_joined_by_a_bare_dash_is_kept() {
    assert_eq!(parse("01-Lantern.mp3"), expect(None, Some("01-Lantern")));
    assert_eq!(parse("50-Cent.mp3"), expect(None, Some("50-Cent")));
}

#[test]
fn years_are_not_track_numbers() {
    assert_eq!(
        parse("1999 - Lantern.mp3"),
        expect(Some("1999"), Some("Lantern"))
    );
}

#[test]
fn persian_digit_only_name_has_no_guess() {
    assert_eq!(parse("۲۴۱۸۲۶۵۴۵۲.mp3"), expect(None, None));
}

#[test]
fn leading_decimals_are_kept() {
    assert_eq!(parse("2.5 Remix.mp3"), expect(None, Some("2.5 Remix")));
    assert_eq!(parse("1.5x.mp3"), expect(None, Some("1.5x")));
    assert_eq!(parse("3.14 Pi.mp3"), expect(None, Some("3.14 Pi")));
}

#[test]
fn other_bracketed_markers_are_cut() {
    assert_eq!(
        parse("Kavian - Lantern (Official Audio).mp3"),
        expect(Some("Kavian"), Some("Lantern"))
    );
    assert_eq!(
        parse("Kavian - Lantern [Lyric Video].mp3"),
        expect(Some("Kavian"), Some("Lantern"))
    );
    assert_eq!(
        parse("Kavian - Lantern (Audio).mp3"),
        expect(Some("Kavian"), Some("Lantern"))
    );
}
