use super::*;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};

/// Fake secret for tests: 16 bytes of 7, base64-encoded. Never a real key.
fn test_key(private_key: &str) -> Key {
    Key {
        id: "test-key-id".to_string(),
        private_key: private_key.to_string(),
    }
}

fn valid_private_key() -> String {
    STANDARD.encode([7u8; 64])
}

fn key_json(secret: &str) -> String {
    format!(r#"{{ "id": "test-key-id", "privateKey": {secret:?} }}"#)
}

#[test]
fn rejects_invalid_base64() {
    let key = test_key("not base64!");

    let result = build_jwt(&key, "GET", "/batch");

    assert!(result.is_err());
}

#[test]
fn rejects_wrong_length() {
    // valid base64, wrong length
    let key = test_key(&STANDARD.encode([7u8; 8]));

    let err = build_jwt(&key, "GET", "/batch").unwrap_err();

    assert!(err.to_string().contains("expected 64-byte key, got"));
}

#[test]
fn route_claim_has_method_host_and_path() {
    let key = test_key(&valid_private_key());

    let token = build_jwt(&key, "GET", "/batch").unwrap();

    // take the middle part, decode it, and read the JSON
    let payload = token.split('.').nth(1).unwrap();
    let bytes = URL_SAFE_NO_PAD.decode(payload).unwrap();
    let claims: serde_json::Value = serde_json::from_slice(&bytes).unwrap();

    assert_eq!(claims["uri"], "GET api.coinbase.com/batch");
}

#[test]
fn accepts_valid_key() {
    parse_key(&key_json(&valid_private_key())).unwrap();
}

#[test]
fn rejects_invalid_json() {
    let err = parse_key("this is not json").err().unwrap();

    assert!(err.to_string().contains("not a valid key format"));
}

#[test]
fn rejects_missing_json_field() {
    // valid JSON, but there is no `privateKey`
    let result = parse_key(r#"{ "id": "test-key-id" }"#);

    assert!(result.is_err());
}

#[test]
fn rejects_secret_not_in_base64() {
    let result = parse_key(&key_json("not base64!"));

    assert!(result.is_err());
}

#[test]
fn rejects_secret_wrong_length() {
    // valid base64, wrong length
    let short = STANDARD.encode([7u8; 48]);

    let err = parse_key(&key_json(&short)).err().unwrap();

    assert!(err.to_string().contains("expected 64-byte key, got 48"));
}

#[test]
fn build_query_with_no_params_is_empty() {
    assert_eq!(build_query(&[]), "");
}

#[test]
fn build_query_with_one_param() {
    assert_eq!(build_query(&[("status", "open")]), "?status=open");
}

#[test]
fn build_query_joins_params_with_ampersand() {
    let query = build_query(&[("status", "open"), ("tag", "home")]);

    assert_eq!(query, "?status=open&tag=home");
}

#[test]
fn request_error_shows_the_status_and_body() {
    let message = request_error("/orders", StatusCode::BAD_REQUEST, "bad limit");

    assert_eq!(
        message,
        "GET /orders failed with 400 Bad Request\nresponse body: bad limit"
    );
}

#[test]
fn request_error_adds_the_verify_hint_for_401_and_403() {
    for status in [StatusCode::UNAUTHORIZED, StatusCode::FORBIDDEN] {
        let message = request_error("/orders", status, "denied");

        assert!(message.contains("response body: denied"));
        assert!(message.ends_with("\n\nCheck the API key with 'coin auth --verify'"));
    }
}
