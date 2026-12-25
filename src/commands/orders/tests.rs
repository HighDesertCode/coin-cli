use super::*;

#[test]
fn parses_orders_response() {
    let body = include_str!("../../../tests/fixtures/orders.json");

    let parsed = parse_orders(body).unwrap();

    assert_eq!(parsed.orders.len(), 2);
    assert_eq!(parsed.orders[0].side, "BUY");
    assert_eq!(parsed.orders[0].filled_size, "2");
    assert_eq!(parsed.orders[1].ticker(), "GLOBX");
    assert!(!parsed.has_next);
}

#[test]
fn rejects_invalid_response() {
    let err = parse_orders("this is invalid json").err().unwrap();

    assert!(
        err.to_string()
            .contains("failed to parse the orders response")
    );
}

#[test]
fn parses_an_empty_order_list() {
    let parsed = parse_orders(r#"{ "orders": [], "has_next": false, "cursor": "" }"#).unwrap();

    assert!(parsed.orders.is_empty());
}

#[test]
fn reads_has_next_when_more_orders_exist() {
    let parsed = parse_orders(r#"{ "orders": [], "has_next": true, "cursor": "" }"#).unwrap();

    assert!(parsed.has_next);
}

#[test]
fn parses_a_response_without_a_cursor() {
    let parsed = parse_orders(r#"{ "orders": [], "has_next": false }"#).unwrap();

    assert_eq!(parsed.cursor, "");
}

#[test]
fn filter_by_ticker_keeps_matching_orders() {
    let body = include_str!("../../../tests/fixtures/orders.json");
    let parsed = parse_orders(body).unwrap();

    let orders = filter_by_ticker(parsed.orders, "ACME");

    assert_eq!(orders.len(), 1);
    assert_eq!(orders[0].ticker(), "ACME");
}

#[test]
fn filter_by_ticker_ignores_case() {
    let body = include_str!("../../../tests/fixtures/orders.json");
    let parsed = parse_orders(body).unwrap();

    let orders = filter_by_ticker(parsed.orders, "globx");

    assert_eq!(orders.len(), 1);
}

#[test]
fn filter_by_ticker_returns_nothing_for_an_unknown_ticker() {
    let body = include_str!("../../../tests/fixtures/orders.json");
    let parsed = parse_orders(body).unwrap();

    let orders = filter_by_ticker(parsed.orders, "ZZZZ");

    assert!(orders.is_empty());
}

#[test]
fn rejects_an_invalid_created_time() {
    let body = r#"{ "has_next": false, "orders": [
            { "side": "BUY", "filled_value": "10", "filled_size": "1",
            "created_time": "yesterday", "order_type": "MARKET",
            "product_id": "acme-product-id",
            "product_details": { "equity_details": { "ticker": "ACME", "base_cbrn": "v1:equity:::acme:" } } }
        ] }"#;

    let err = parse_orders(body).err().unwrap();

    assert!(
        err.to_string()
            .contains("failed to parse the orders response")
    );
}

const CRYPTO_ORDER: &str = r#"{ "orders": [
        { "side": "BUY", "filled_size": "0.001", "filled_value": "95.20",
        "created_time": "2026-02-01T10:00:00Z", "order_type": "MARKET",
        "product_type": "SPOT", "product_id": "BTC-USDC",
        "product_details": null }
    ], "has_next": false }"#;

#[test]
fn parses_a_crypto_order_without_product_details() {
    let parsed = parse_orders(CRYPTO_ORDER).unwrap();

    assert_eq!(parsed.orders.len(), 1);
    assert!(parsed.orders[0].product_details.is_none());
}

#[test]
fn ticker_of_a_crypto_order_is_the_base_of_the_product_id() {
    let parsed = parse_orders(CRYPTO_ORDER).unwrap();

    assert_eq!(parsed.orders[0].ticker(), "BTC");
}

#[test]
fn ticker_of_an_equity_order_comes_from_the_equity_details() {
    let body = include_str!("../../../tests/fixtures/orders.json");
    let parsed = parse_orders(body).unwrap();

    assert_eq!(parsed.orders[0].ticker(), "ACME");
    assert_eq!(parsed.orders[1].ticker(), "GLOBX");
}

#[test]
fn ticker_is_the_whole_product_id_when_it_has_no_dash() {
    let body = CRYPTO_ORDER.replace("BTC-USDC", "BTC");
    let parsed = parse_orders(&body).unwrap();

    assert_eq!(parsed.orders[0].ticker(), "BTC");
}

#[test]
fn filter_by_ticker_matches_a_crypto_order() {
    let parsed = parse_orders(CRYPTO_ORDER).unwrap();

    let orders = filter_by_ticker(parsed.orders, "btc");

    assert_eq!(orders.len(), 1);
}

#[test]
fn short_type_abbreviates_market_and_limit() {
    assert_eq!(short_type("MARKET"), "MKT");
    assert_eq!(short_type("LIMIT"), "LMT");
}

#[test]
fn short_type_keeps_other_types_unchanged() {
    assert_eq!(short_type("STOP_LIMIT"), "STOP_LIMIT");
}
