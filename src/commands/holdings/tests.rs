use super::*;

#[test]
fn parses_portfolios_response() {
    let body = include_str!("../../../tests/fixtures/portfolios.json");
    let parsed = parse_portfolios(body).unwrap();

    assert_eq!(parsed.portfolios.len(), 3);
    assert_eq!(parsed.portfolios[2].uuid, "portfolio-default");
    assert_eq!(parsed.portfolios[2].kind, "DEFAULT");
}

#[test]
fn rejects_invalid_portfolios_response() {
    let err = parse_portfolios("this is invalid json").err().unwrap();

    assert!(
        err.to_string()
            .contains("failed to parse the portfolios response")
    );
}

#[test]
fn finds_the_default_portfolio() {
    let body = include_str!("../../../tests/fixtures/portfolios.json");
    let parsed = parse_portfolios(body).unwrap();

    let portfolio = find_portfolio(&parsed.portfolios).unwrap();

    assert_eq!(portfolio.uuid, "portfolio-default");
}

#[test]
fn errors_when_there_is_no_default_portfolio() {
    let body = r#"{ "portfolios": [
            { "uuid": "portfolio-deleted", "type": "DEFAULT", "deleted": true },
            { "uuid": "portfolio-trading", "type": "CONSUMER", "deleted": false }
        ] }"#;
    let parsed = parse_portfolios(body).unwrap();

    let err = find_portfolio(&parsed.portfolios).err().unwrap();

    assert!(err.to_string().contains("no default portfolio found"));
}

#[test]
fn parses_breakdown_response() {
    let body = include_str!("../../../tests/fixtures/breakdown.json");

    let breakdown = parse_breakdown(body).unwrap().breakdown;

    assert_eq!(breakdown.equity_positions.len(), 3);
    assert_eq!(breakdown.spot_positions.len(), 5);
    assert_eq!(breakdown.equity_positions[0].cbrn, "v1:equity:::acme:");
    assert_eq!(
        breakdown.equity_positions[1].total_balance_equity.value,
        "0.5"
    );
}

#[test]
fn finds_average_cost_by_account_uuid() {
    let body = include_str!("../../../tests/fixtures/breakdown.json");
    let breakdown = parse_breakdown(body).unwrap().breakdown;

    let cost = find_average_cost(&breakdown.spot_positions, "account-acme");

    assert_eq!(cost, Some("200.25"));
}

#[test]
fn average_cost_is_none_without_a_matching_spot_position() {
    let body = include_str!("../../../tests/fixtures/breakdown.json");
    let breakdown = parse_breakdown(body).unwrap().breakdown;

    let cost = find_average_cost(&breakdown.spot_positions, "account-initech");

    assert!(cost.is_none());
}

#[test]
fn average_cost_is_none_when_the_price_is_null() {
    let body = r#"{ "breakdown": {
        "equity_positions": [],
        "spot_positions": [
            { "asset": "", "is_cash": false, "account_uuid": "account-acme",
              "total_balance_crypto": 2, "total_balance_fiat": 401.00,
              "average_entry_price": null }
        ]
    } }"#;
    let breakdown = parse_breakdown(body).unwrap().breakdown;

    let cost = find_average_cost(&breakdown.spot_positions, "account-acme");

    assert!(cost.is_none());
}

#[test]
fn collects_a_ticker_for_each_cbrn() {
    let body = include_str!("../../../tests/fixtures/orders.json");
    let parsed = parse_orders(body).unwrap();
    let mut tickers = HashMap::new();

    collect_tickers(&parsed.orders, &mut tickers);

    assert_eq!(tickers.len(), 2);
    assert_eq!(
        tickers.get("v1:equity:::acme:").map(String::as_str),
        Some("ACME")
    );
    assert_eq!(
        tickers.get("v1:equity:::globx:").map(String::as_str),
        Some("GLOBX")
    );
}

#[test]
fn keeps_the_first_ticker_for_a_repeated_cbrn() {
    let body = r#"{ "has_next": false, "cursor": "", "orders": [
            { "side": "BUY", "filled_value": "10", "filled_size": "1",
            "created_time": "2026-01-02T00:00:00Z", "order_type": "MARKET",
            "product_id": "first-product-id",
            "product_details": { "equity_details": { "ticker": "FIRST", "base_cbrn": "v1:equity:::same:" } } },
            { "side": "BUY", "filled_value": "10", "filled_size": "1",
            "created_time": "2026-01-01T00:00:00Z", "order_type": "MARKET",
            "product_id": "second-product-id",
            "product_details": { "equity_details": { "ticker": "SECOND", "base_cbrn": "v1:equity:::same:" } } }
        ] }"#;
    let parsed = parse_orders(body).unwrap();
    let mut tickers = HashMap::new();

    collect_tickers(&parsed.orders, &mut tickers);

    assert_eq!(tickers.len(), 1);
    assert_eq!(
        tickers.get("v1:equity:::same:").map(String::as_str),
        Some("FIRST")
    );
}

#[test]
fn crypto_positions_keeps_only_crypto_with_a_balance() {
    let body = include_str!("../../../tests/fixtures/breakdown.json");
    let breakdown = parse_breakdown(body).unwrap().breakdown;

    let crypto = crypto_positions(&breakdown.spot_positions);

    assert_eq!(crypto.len(), 1);
    assert_eq!(crypto[0].asset, "BTC");
}

#[test]
fn crypto_positions_is_empty_without_crypto() {
    let body = r#"{ "breakdown": {
            "equity_positions": [],
            "spot_positions": [
                { "asset": "", "is_cash": false, "account_uuid": "account-acme",
                "total_balance_crypto": 2, "total_balance_fiat": 401.00,
                "average_entry_price": null },
                { "asset": "USD", "is_cash": true, "account_uuid": "account-usd",
                "total_balance_crypto": 150.25, "total_balance_fiat": 150.25,
                "average_entry_price": null }
            ]
        } }"#;
    let breakdown = parse_breakdown(body).unwrap().breakdown;

    assert!(crypto_positions(&breakdown.spot_positions).is_empty());
}

#[test]
fn equity_row_joins_the_ticker_and_average_cost() {
    let body = include_str!("../../../tests/fixtures/breakdown.json");
    let breakdown = parse_breakdown(body).unwrap().breakdown;
    let mut tickers = HashMap::new();
    tickers.insert("v1:equity:::acme:".to_string(), "ACME".to_string());

    let row = equity_row(
        &breakdown.equity_positions[0],
        &tickers,
        &breakdown.spot_positions,
    )
    .unwrap();

    assert_eq!(row.ticker, "ACME");
    assert_eq!(row.cost, "$200.25");
    assert_eq!(row.quantity, "2");
    assert_eq!(row.value, "$401.00");
}

#[test]
fn equity_row_shows_dashes_when_the_joins_find_nothing() {
    let body = include_str!("../../../tests/fixtures/breakdown.json");
    let breakdown = parse_breakdown(body).unwrap().breakdown;
    let tickers = HashMap::new();

    // initech has no order in the map and no twin in spot_positions
    let row = equity_row(
        &breakdown.equity_positions[2],
        &tickers,
        &breakdown.spot_positions,
    )
    .unwrap();

    assert_eq!(row.ticker, "-");
    assert_eq!(row.cost, "-");
}

#[test]
fn crypto_row_uses_the_spot_position_fields() {
    let body = include_str!("../../../tests/fixtures/breakdown.json");
    let breakdown = parse_breakdown(body).unwrap().breakdown;
    let crypto = crypto_positions(&breakdown.spot_positions);

    let row = crypto_row(crypto[0]).unwrap();

    assert_eq!(row.ticker, "BTC");
    assert_eq!(row.cost, "$60,000.00");
    assert_eq!(row.quantity, "0.0005");
    assert_eq!(row.value, "$30.00");
}

#[test]
fn crypto_row_shows_a_dash_without_an_average_cost() {
    let body = r#"{ "breakdown": {
            "equity_positions": [],
            "spot_positions": [
                { "asset": "BTC", "is_cash": false, "account_uuid": "account-btc",
                "total_balance_crypto": 0.0005, "total_balance_fiat": 30.00,
                "average_entry_price": null }
            ]
        } }"#;
    let breakdown = parse_breakdown(body).unwrap().breakdown;

    let row = crypto_row(&breakdown.spot_positions[0]).unwrap();

    assert_eq!(row.cost, "-");
}

#[test]
fn crypto_row_shows_a_small_value_in_cents() {
    let body = r#"{ "breakdown": {
            "equity_positions": [],
            "spot_positions": [
                { "asset": "BTC", "is_cash": false, "account_uuid": "account-btc",
                "total_balance_crypto": 0.00001, "total_balance_fiat": 0.5,
                "average_entry_price": null }
            ]
        } }"#;
    let breakdown = parse_breakdown(body).unwrap().breakdown;

    let row = crypto_row(&breakdown.spot_positions[0]).unwrap();

    assert_eq!(row.value, "$0.50");
}

fn row_tickers(asset: Option<Asset>) -> Vec<String> {
    let body = include_str!("../../../tests/fixtures/breakdown.json");
    let breakdown = parse_breakdown(body).unwrap().breakdown;
    let tickers = HashMap::from([
        ("v1:equity:::acme:".to_string(), "ACME".to_string()),
        ("v1:equity:::globx:".to_string(), "GLOBX".to_string()),
        ("v1:equity:::initech:".to_string(), "INITECH".to_string()),
    ]);

    let rows = build_rows(asset, &breakdown, &tickers).unwrap();

    rows.into_iter().map(|row| row.ticker).collect()
}

#[test]
fn build_rows_shows_only_crypto() {
    assert_eq!(row_tickers(Some(Asset::Crypto)), ["BTC"]);
}

#[test]
fn build_rows_shows_only_equity() {
    assert_eq!(
        row_tickers(Some(Asset::Equity)),
        ["ACME", "GLOBX", "INITECH"]
    );
}

#[test]
fn build_rows_shows_crypto_then_equity_by_default() {
    assert_eq!(row_tickers(None), ["BTC", "ACME", "GLOBX", "INITECH"]);
}
