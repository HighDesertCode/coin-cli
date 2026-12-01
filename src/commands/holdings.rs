use anyhow::{Context, Result, bail};
use comfy_table::Table;
use serde::Deserialize;
use std::collections::HashMap;

use crate::client::{Key, send_request};
use crate::commands::orders::{ORDERS_ENDPOINT, Order, QUERY, parse_orders};
use crate::keystore::load_key;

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

#[derive(Deserialize)]
struct EquityPosition {
    cbrn: String,
    account_uuid: String,
    total_balance_equity: Amount,
    total_balance_fiat: Amount,
}

#[derive(Deserialize)]
struct SpotPosition {
    account_uuid: String,
    average_entry_price: Option<Amount>,
}

#[derive(Deserialize)]
struct Amount {
    value: String,
}

struct HoldingsRow {
    ticker: String,
    cost: String,
    shares: String,
    value: String,
}

pub fn run() -> Result<()> {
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
    let needed: Vec<&str> = breakdown
        .equity_positions
        .iter()
        .map(|position| position.cbrn.as_str())
        .collect();
    let tickers = fetch_tickers(&api_key, &needed)?;

    // fourth, one row per holding
    let mut rows: Vec<HoldingsRow> = Vec::new();

    for holding in &breakdown.equity_positions {
        let ticker = tickers.get(&holding.cbrn).map_or("-", String::as_str);

        let cost = match find_average_cost(&breakdown.spot_positions, &holding.account_uuid) {
            Some(raw) => format_price(raw)?,
            None => "-".to_string(),
        };

        let shares = holding.total_balance_equity.value.clone();

        let value = format_price(&holding.total_balance_fiat.value)?;

        rows.push(HoldingsRow {
            ticker: ticker.to_string(),
            cost,
            shares,
            value,
        });
    }

    if rows.is_empty() {
        println!("No holdings to show");
    } else {
        build_table(&rows);
    }

    Ok(())
}

fn build_table(holdings: &[HoldingsRow]) {
    let mut table = Table::new();
    table.set_header(vec!["Ticker", "Cost", "Shares", "Value"]);

    for holding in holdings {
        table.add_row(vec![
            &holding.ticker,
            &holding.cost,
            &holding.shares,
            &holding.value,
        ]);
    }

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
        bail!("GET {path} failed with {status}\nresponse body: {body}")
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

    Ok(format!("${price:.2}"))
}

fn collect_tickers(orders: &[Order], tickers: &mut HashMap<String, String>) {
    for order in orders {
        let ticker = &order.product_details.equity_details.ticker;
        let cbrn = &order.product_details.equity_details.base_cbrn;

        tickers
            .entry(cbrn.clone())
            .or_insert_with(|| ticker.clone());
    }
}

fn fetch_tickers(api_key: &Key, needed: &[&str]) -> Result<HashMap<String, String>> {
    let mut tickers = HashMap::new();
    let mut cursor = String::new();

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

        cursor = parsed.cursor;
    }

    Ok(tickers)
}
