use dropify_lib::metadata::JunkTagFilter;

fn title(value: &str) -> Option<String> {
    JunkTagFilter::clean_title(value, "Some Stem")
}

fn artist(value: &str) -> Option<String> {
    JunkTagFilter::clean_artist(value)
}

#[test]
fn empty_and_whitespace_are_junk() {
    for value in ["", "   ", "\t\n"] {
        assert_eq!(title(value), None);
        assert_eq!(artist(value), None);
    }
}

#[test]
fn real_values_pass_through_trimmed() {
    assert_eq!(artist("  Nightfall "), Some("Nightfall".to_owned()));
    assert_eq!(title("سارا وحدت"), Some("سارا وحدت".to_owned()));
    assert_eq!(title("Track Record"), Some("Track Record".to_owned()));
}

#[test]
fn title_equal_to_file_stem_is_junk() {
    assert_eq!(JunkTagFilter::clean_title("Rad_Namdar", "rad namdar"), None);
    assert_eq!(JunkTagFilter::clean_title(" Ta ", "Ta"), None);
    assert_eq!(
        JunkTagFilter::clean_title("Ta", "Rad Namdar - Ta"),
        Some("Ta".to_owned())
    );
}

#[test]
fn artist_is_not_compared_with_a_stem() {
    assert_eq!(artist("Ta"), Some("Ta".to_owned()));
}

#[test]
fn digits_only_is_junk_including_persian_and_arabic_indic() {
    for value in ["12345", "۱۲۳", "١٢٣", "1 2 3"] {
        assert_eq!(title(value), None, "{value}");
        assert_eq!(artist(value), None, "{value}");
    }
    assert_eq!(title("21 Savage"), Some("21 Savage".to_owned()));
}

#[test]
fn urls_are_junk() {
    for value in [
        "http://example.com/a",
        "https://t.me/channel",
        "www.site.ir",
        "example.com",
        "t.me/x",
        "t.me",
        "Visit example.ir now",
    ] {
        assert_eq!(title(value), None, "{value}");
        assert_eq!(artist(value), None, "{value}");
    }
}

#[test]
fn telegram_handles_are_junk_when_value_starts_with_one() {
    for value in ["@NewTracks", "@NewTracks - Songs", " @chan "] {
        assert_eq!(artist(value), None, "{value}");
        assert_eq!(title(value), None, "{value}");
    }
    assert_eq!(artist("Mail me @ home"), Some("Mail me @ home".to_owned()));
}

#[test]
fn default_values_are_junk_case_insensitively() {
    for value in [
        "Unknown",
        "UNKNOWN ARTIST",
        " unknown artist ",
        "<unknown>",
        "<Unknown>",
        "Track 1",
        "track 42",
        "Track 99",
    ] {
        assert_eq!(artist(value), None, "{value}");
        assert_eq!(title(value), None, "{value}");
    }
}

#[test]
fn near_defaults_are_kept() {
    for value in ["Track 100", "Track 0", "Track 123", "Unknown Pleasures"] {
        assert_eq!(artist(value), Some(value.to_owned()), "{value}");
    }
}
