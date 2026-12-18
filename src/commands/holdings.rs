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
mod tests;
