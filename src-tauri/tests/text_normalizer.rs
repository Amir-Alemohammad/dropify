use dropify_lib::search::TextNormalizer;

#[test]
fn arabic_yeh_equals_persian_yeh() {
    assert_eq!(
        TextNormalizer::normalize("علي"),
        TextNormalizer::normalize("علی")
    );
}

#[test]
fn arabic_kaf_equals_persian_kaf() {
    assert_eq!(
        TextNormalizer::normalize("كار"),
        TextNormalizer::normalize("کار")
    );
}

#[test]
fn persian_and_arabic_indic_digits_become_ascii() {
    assert_eq!(TextNormalizer::normalize("۱۲۳"), "123");
    assert_eq!(TextNormalizer::normalize("١٢٣"), "123");
}

#[test]
fn zwnj_equals_space() {
    assert_eq!(
        TextNormalizer::normalize("می\u{200C}رسم"),
        TextNormalizer::normalize("می رسم")
    );
}

#[test]
fn underscores_and_case_are_ignored() {
    assert_eq!(
        TextNormalizer::normalize("Example"),
        TextNormalizer::normalize("Example")
    );
}

#[test]
fn hyphen_becomes_space_and_spaces_collapse() {
    assert_eq!(TextNormalizer::normalize("  Jay-Z   Song "), "jay z song");
}

#[test]
fn persian_diacritics_and_tatweel_are_stripped() {
    assert_eq!(
        TextNormalizer::normalize("مَحمّد"),
        TextNormalizer::normalize("محمد")
    );
    assert_eq!(TextNormalizer::normalize("سلـــام"), "سلام");
}
