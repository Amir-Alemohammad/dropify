use dropify_lib::search::TextNormalizer;
use serde::Deserialize;

const CASES_PATH: &str = "../docs/design/normalization-cases.json";

#[derive(Deserialize)]
struct NormalizationCase {
    name: String,
    input: String,
    expected: String,
}

fn load_cases() -> Vec<NormalizationCase> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(CASES_PATH);
    let json = std::fs::read_to_string(&path).expect("read normalization-cases.json");
    serde_json::from_str(&json).expect("parse normalization-cases.json")
}

#[test]
fn every_shared_case_normalizes_as_expected() {
    let cases = load_cases();
    assert!(!cases.is_empty());
    for case in cases {
        assert_eq!(
            TextNormalizer::normalize(&case.input),
            case.expected,
            "case: {}",
            case.name
        );
    }
}
