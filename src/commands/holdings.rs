use anyhow::{Context, Result, bail};
use comfy_table::{Cell, Table};
use serde::Deserialize;
use std::collections::HashMap;

use crate::cli::Asset;
use crate::client::{Key, send_request};
use crate::commands::orders::{ORDERS_ENDPOINT, Order, QUERY, parse_orders};
use crate::keystore::load_key;
use crate::style::{MAIN_COLOR, TABLE_STYLE, align_right, table_headers};

const PAGE_SIZE: &str = "1000";
const HOLDINGS_ENDPOINT: &str = "/api/v3/brokerage/portfolios";

#[derive(Deserialize)]
struct BreakdownResponse {
    breakdown: Breakdown,
}

#[derive(Deserialize)]
struct Breakdown {
    equity_positions: Vec<EquityPosition>,
    spot_positions: Vec<SpotPosition>,
}

#[derive(Deserialize)]
struct PortfoliosResponse {
    portfolios: Vec<Portfolio>,
}

#[derive(Deserialize)]
struct Portfolio {
    uuid: String,
    deleted: bool,
    #[serde(rename = "type")]
    kind: String,
}

/// A stock holding, from `equity_positions` in the portfolio breakdown.
/// Has no average cost; that comes from the matching `SpotPosition`.
#[derive(Deserialize)]
struct EquityPosition {
    cbrn: String,
    account_uuid: String,
    total_balance_equity: Amount,
    total_balance_fiat: Amount,
}

/// An entry in `spot_positions`, which mixes three kinds:
/// crypto (`asset` set, `is_cash` false), cash (`is_cash` true),
/// and a second copy of each stock (`asset` empty), matched to its
/// `EquityPosition` by `account_uuid` and used only for the average cost.
#[derive(Deserialize)]
struct SpotPosition {
    account_uuid: String,
    average_entry_price: Option<Amount>,
    asset: String,
    is_cash: bool,
    total_balance_crypto: f64,
    total_balance_fiat: f64,
}

#[derive(Deserialize)]
struct Amount {
    value: String,
}

struct HoldingsRow {
    ticker: String,
    cost: String,
    quantity: String,
    value: String,
}

pub fn run(asset: Option<Asset>) -> Result<()> {
    let api_key = load_key()?;

    // first, list Portfolios (GET /portfolios), to find the default portfolio's uuid
    let portfolios_body = fetch(&api_key, HOLDINGS_ENDPOINT, &[])?;
    let portfolios = parse_portfolios(&portfolios_body)?.portfolios;
    let portfolio = find_portfolio(&portfolios)?;

    // second, get Portfolio Breakdown (GET /portfolios/{uuid}), for the positions
    let breakdown_path = format!("{HOLDINGS_ENDPOINT}/{}", portfolio.uuid);
    let breakdown_body = fetch(&api_key, &breakdown_path, &[])?;
    let breakdown = parse_breakdown(&breakdown_body)?.breakdown;

    // third, fetch orders page by page → cbrn → ticker map
    // (skipped for --asset crypto, which needs no tickers)
    let needed: Vec<&str> = breakdown
        .equity_positions
        .iter()
        .map(|position| position.cbrn.as_str())
        .collect();

    let tickers = if matches!(asset, Some(Asset::Crypto)) {
        HashMap::new()
    } else {
        fetch_tickers(&api_key, &needed)?
    };

    // fourth, one row per holding
    let mut rows: Vec<HoldingsRow> = Vec::new();

    match asset {
        Some(Asset::Crypto) => {
            for position in crypto_positions(&breakdown.spot_positions) {
                rows.push(crypto_row(position)?);
            }
        }
        Some(Asset::Equity) => {
            for holding in &breakdown.equity_positions {
                let equity_rows = (equity_row(holding, &tickers, &breakdown.spot_positions))?;

                rows.push(equity_rows);
            }
        }
        None => {
            for position in crypto_positions(&breakdown.spot_positions) {
                rows.push(crypto_row(position)?);
            }

            for holding in &breakdown.equity_positions {
                let equity_rows = (equity_row(holding, &tickers, &breakdown.spot_positions))?;

                rows.push(equity_rows);
            }
        }
    }

    if rows.is_empty() {
        println!("No holdings to show");
    } else {
        build_table(&rows);
    }

    Ok(())
}

/// Builds the table row for one stock.
/// `spot_positions` is only used to look up the stock's average cost.
fn equity_row(
    holding: &EquityPosition,
    tickers: &HashMap<String, String>,
    spot_positions: &[SpotPosition],
) -> Result<HoldingsRow> {
    let ticker = tickers.get(&holding.cbrn).map_or("-", String::as_str);

    let cost = match find_average_cost(spot_positions, &holding.account_uuid) {
        Some(raw) => format_price(raw)?,
        None => "-".to_string(),
    };

    let quantity = holding.total_balance_equity.value.clone();

    let value = format_price(&holding.total_balance_fiat.value)?;

    Ok(HoldingsRow {
        ticker: ticker.to_string(),
        cost,
        quantity,
        value,
    })
}

fn crypto_row(position: &SpotPosition) -> Result<HoldingsRow> {
    let ticker = position.asset.clone();

    let cost = match &position.average_entry_price {
        Some(amount) => format_price(&amount.value)?,
        None => "-".to_string(),
    };

    let quantity = position.total_balance_crypto.to_string();

    let value = format_price(&position.total_balance_fiat.to_string())?;

    Ok(HoldingsRow {
        ticker,
        cost,
        quantity,
        value,
    })
}

fn build_table(holdings: &[HoldingsRow]) {
    let mut table = Table::new();

    table
        .load_style(TABLE_STYLE)
        .set_header(table_headers(&["TICKER", "AVG COST", "QTY", "VALUE"]));

    for holding in holdings {
        table.add_row(vec![
            Cell::new(&holding.ticker).fg(MAIN_COLOR),
            Cell::new(&holding.cost),
            Cell::new(&holding.quantity),
            Cell::new(&holding.value),
        ]);
    }

    align_right(&mut table, &[1, 2, 3]);

    println!("{table}");
}

// reusable API fetch function for 3 different network calls
fn fetch(api_key: &Key, path: &str, params: &[(&str, &str)]) -> Result<String> {
    let response = send_request(api_key, path, params)?;

    let status = response.status();
    let body = response.text()?;

    if status.is_success() {
        Ok(body)
    } else {
        bail!(
            "GET {path} failed with {status}\nresponse body: {body}\n\nCheck permissions with 'coin auth --verify'"
        )
    }
}

fn parse_breakdown(body: &str) -> Result<BreakdownResponse> {
    let response: BreakdownResponse =
        serde_json::from_str(body).context("failed to parse the breakdown response")?;

    Ok(response)
}

fn parse_portfolios(body: &str) -> Result<PortfoliosResponse> {
    let response: PortfoliosResponse =
        serde_json::from_str(body).context("failed to parse the portfolios response")?;

    Ok(response)
}

fn find_portfolio(portfolios: &[Portfolio]) -> Result<&Portfolio> {
    portfolios
        .iter()
        .find(|p| p.kind == "DEFAULT" && !p.deleted)
        .context("no default portfolio found")
}

fn find_average_cost<'a>(
    spot_positions: &'a [SpotPosition],
    account_uuid: &str,
) -> Option<&'a str> {
    spot_positions
        .iter()
        .find(|s| s.account_uuid == account_uuid)
        .and_then(|s| s.average_entry_price.as_ref())
        .map(|a| a.value.as_str())
}

fn format_price(raw: &str) -> Result<String> {
    let price: f64 = raw
        .parse()
        .with_context(|| format!("invalid price: {raw}"))?;

    if price >= 1.0 {
        Ok(format!("${price:.2}"))
    } else {
        Ok(format!("${price:.6}"))
    }
}

fn collect_tickers(orders: &[Order], tickers: &mut HashMap<String, String>) {
    for order in orders {
        let Some(product_details) = &order.product_details else {
            continue;
        };

        let ticker = &product_details.equity_details.ticker;
        let cbrn = &product_details.equity_details.base_cbrn;

        tickers
            .entry(cbrn.clone())
            .or_insert_with(|| ticker.clone());
    }
}

/// Builds a map from each stock's `cbrn` to its ticker.
/// The portfolio breakdown identifies a stock only by its `cbrn`, so the
/// ticker is looked up from the equity order history, page by page, until
/// every `cbrn` in `needed` has one. Crypto positions carry their own name
/// and need no lookup.
fn fetch_tickers(api_key: &Key, needed: &[&str]) -> Result<HashMap<String, String>> {
    let mut tickers = HashMap::new();
    let mut cursor = String::new();

    if needed.is_empty() {
        return Ok(HashMap::new());
    }

    loop {
        let mut params = vec![("limit", PAGE_SIZE), QUERY];
        if !cursor.is_empty() {
            params.push(("cursor", cursor.as_str()));
        }

        let body = fetch(api_key, ORDERS_ENDPOINT, &params)?;
        let parsed = parse_orders(&body)?;

        collect_tickers(&parsed.orders, &mut tickers);

        let found_all = needed.iter().all(|id| tickers.contains_key(*id));
        if found_all || !parsed.has_next {
            break;
        }

        if parsed.cursor.is_empty() || parsed.cursor == cursor {
            bail!(
                "ticker lookup stopped: orders API reported more pages but returned no new cursor"
            );
        }

        cursor = parsed.cursor;
    }

    Ok(tickers)
}

fn crypto_positions(spot_positions: &[SpotPosition]) -> Vec<&SpotPosition> {
    let mut crypto_list = Vec::new();

    for position in spot_positions {
        if position.is_cash {
            continue;
        }

        if position.asset.is_empty() {
            continue;
        }

        if position.total_balance_crypto == 0.0 {
            continue;
        }

        crypto_list.push(position);
    }

    crypto_list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_price_with_two_decimals() {
        assert_eq!(format_price("153.7275").unwrap(), "$153.73");
        assert_eq!(format_price("4").unwrap(), "$4.00");
    }

    #[test]
    fn rejects_a_price_that_is_not_a_number() {
        let err = format_price("abc").err().unwrap();

        assert!(err.to_string().contains("invalid price: abc"));
    }

    #[test]
    fn parses_portfolios_response() {
        let body = include_str!("../../tests/fixtures/portfolios.json");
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
        let body = include_str!("../../tests/fixtures/portfolios.json");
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
        let body = include_str!("../../tests/fixtures/breakdown.json");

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
        let body = include_str!("../../tests/fixtures/breakdown.json");
        let breakdown = parse_breakdown(body).unwrap().breakdown;

        let cost = find_average_cost(&breakdown.spot_positions, "account-acme");

        assert_eq!(cost, Some("200.25"));
    }

    #[test]
    fn average_cost_is_none_without_a_matching_spot_position() {
        let body = include_str!("../../tests/fixtures/breakdown.json");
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
        let body = include_str!("../../tests/fixtures/orders.json");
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
        let body = include_str!("../../tests/fixtures/breakdown.json");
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
        let body = include_str!("../../tests/fixtures/breakdown.json");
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
        let body = include_str!("../../tests/fixtures/breakdown.json");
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
        let body = include_str!("../../tests/fixtures/breakdown.json");
        let breakdown = parse_breakdown(body).unwrap().breakdown;
        let crypto = crypto_positions(&breakdown.spot_positions);

        let row = crypto_row(crypto[0]).unwrap();

        assert_eq!(row.ticker, "BTC");
        assert_eq!(row.cost, "$60000.00");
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
    fn format_price_keeps_small_prices_readable() {
        assert_eq!(format_price("0.00002").unwrap(), "$0.000020");
    }

    #[test]
    fn format_price_uses_two_decimals_from_one_dollar_up() {
        assert_eq!(format_price("1").unwrap(), "$1.00");
        assert_eq!(format_price("60000").unwrap(), "$60000.00");
    }
}
