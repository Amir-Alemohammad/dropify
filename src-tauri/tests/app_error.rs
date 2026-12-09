use dropify_lib::errors::AppError;
use dropify_lib::types::AppErrorPayload;
use serde_json::json;

fn serialised(error: AppError) -> serde_json::Value {
    serde_json::to_value(error).expect("serialise AppError")
}

#[test]
fn every_variant_serialises_to_code_and_message() {
    let io = std::io::Error::new(std::io::ErrorKind::NotFound, "disk gone");
    let cases = [
        (AppError::Io(io), "io", "disk gone"),
        (AppError::Database("locked".into()), "database", "locked"),
        (AppError::NotFound("track 7".into()), "not_found", "track 7"),
        (
            AppError::InvalidInput("empty".into()),
            "invalid_input",
            "empty",
        ),
        (AppError::Decode("bad frame".into()), "decode", "bad frame"),
        (
            AppError::UnsupportedCodec("opus".into()),
            "unsupported_codec",
            "opus",
        ),
        (
            AppError::DecodeFailed("cut short".into()),
            "decode_failed",
            "cut short",
        ),
        (
            AppError::TagWrite("read only".into()),
            "tag_write",
            "read only",
        ),
        (AppError::Folder("missing".into()), "folder", "missing"),
        (AppError::Internal("oops".into()), "internal", "oops"),
    ];

    for (error, code, message) in cases {
        let value = serialised(error);
        assert_eq!(value["code"], code);
        assert!(
            value["message"]
                .as_str()
                .expect("message")
                .contains(message),
            "{value} should mention {message}"
        );
        assert_eq!(value.as_object().expect("object").len(), 2);
    }
}

#[test]
fn payload_round_trips_through_json() {
    let payload = AppErrorPayload {
        code: "folder".into(),
        message: "missing".into(),
    };
    let value = serde_json::to_value(&payload).expect("serialise");
    assert_eq!(value, json!({ "code": "folder", "message": "missing" }));
}

#[test]
fn io_errors_convert_with_question_mark() {
    fn fails() -> Result<(), AppError> {
        std::fs::read("/definitely/not/here")?;
        Ok(())
    }
    assert_eq!(fails().expect_err("must fail").code(), "io");
}
