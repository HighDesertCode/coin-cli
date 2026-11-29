use anyhow::{Context, Result, bail};
use comfy_table::Table;
use serde::Deserialize;

use crate::client::{Key, send_request};
use crate::keystore::load_key;

const ENDPOINT: &str = "/api/v3/brokerage/portfolios";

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
}

pub fn run() -> Result<()> {
    let api_key = load_key()?;

    // first, list Portfolios (GET /portfolios), to find the default portfolio's uuid
    let portfolios_body = fetch(&api_key, ENDPOINT, &[])?;
    let portfolios = parse_portfolios(&portfolios_body)?.portfolios;
    let portfolio = find_portfolio(&portfolios)?;

    // second, get Portfolio Breakdown (GET /portfolios/{uuid}), for the positions
    let breakdown_path = format!("{ENDPOINT}/{}", portfolio.uuid);
    let breakdown_body = fetch(&api_key, &breakdown_path, &[])?;
    let breakdown = parse_breakdown(&breakdown_body)?.breakdown;

    // third, one row per stock, with its average cost from the matching spot position
    for position in &breakdown.equity_positions {
        let cost =
            find_average_cost(&breakdown.spot_positions, &position.account_uuid).unwrap_or("-");

        println!("{} {}", position.cbrn, cost);
    }

    Ok(())
}

fn build_table(holdings: &[HoldingsRow]) {
    let mut table = Table::new();
    table.set_header(vec!["Ticker", "Cost"]);

    for holding in holdings {
        table.add_row(vec![&holding.ticker, &holding.cost]);
    }

    println!("{table}");
}

// reusable API fetch function for 3 different network calls
fn fetch(api_key: &Key, path: &str, params: &[(&str, &str)]) -> Result<String> {
    let response = send_request(&api_key, path, params)?;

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

fn find_ticker<'a>() {
    
}

fn format_price(raw: &str) -> Result<String> {
    let price: f64 = raw
        .parse()
        .with_context(|| format!("invalid price: {raw}"))?;

    Ok(format!("${price:.2}"))
}