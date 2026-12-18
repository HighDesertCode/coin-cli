use super::*;

#[test]
fn parse_permissions_reads_the_three_flags() {
    let body = r#"{ "can_view": true, "can_trade": false, "can_transfer": false }"#;

    let parsed = parse_permissions(body).unwrap();

    assert!(parsed.can_view);
    assert!(!parsed.can_trade);
    assert!(!parsed.can_transfer);
}

#[test]
fn parse_permissions_ignores_other_fields() {
    let body = r#"{
            "can_view": true,
            "can_trade": true,
            "can_transfer": false,
            "portfolio_uuid": "00000000-0000-0000-0000-000000000000",
            "portfolio_type": "DEFAULT"
        }"#;

    let parsed = parse_permissions(body).unwrap();

    assert!(parsed.can_trade);
}

#[test]
fn parse_permissions_rejects_invalid_json() {
    let err = parse_permissions("this is invalid json").err().unwrap();

    assert!(
        err.to_string()
            .contains("failed to parse the permissions response")
    );
}

#[test]
fn parse_permissions_rejects_a_missing_flag() {
    let body = r#"{ "can_view": true, "can_trade": true }"#;

    assert!(parse_permissions(body).is_err());
}

#[test]
fn permissions_list_shows_each_permission_on_its_own_line() {
    let permissions = PermissionsResponse {
        can_view: true,
        can_trade: false,
        can_transfer: false,
    };

    let expected = "\
The saved API key works
  View        true
  Trade       false
  Transfer    false";

    assert_eq!(flag_verify_permissions_list(&permissions), expected);
}
