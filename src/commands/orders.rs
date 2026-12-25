use anyhow::{Context, Result, bail};
use comfy_table::{Cell, Color, Table};
use jiff::civil::Date;
use jiff::{Timestamp, tz::TimeZone};
use serde::Deserialize;

use crate::cli::{Asset, Side};
use crate::client::send_request;
use crate::keystore::load_key;
use crate::style::{
    MAIN_COLOR, TABLE_STYLE, align_right, format_date, format_dollars, start_of_day, table_headers,
};

pub(crate) const ORDERS_ENDPOINT: &str = "/api/v3/brokerage/orders/historical/batch";
pub(crate) const QUERY: (&str, &str) = ("product_type", "EQUITY");

#[derive(Deserialize)]
pub(crate) struct OrdersResponse {
    pub(crate) orders: Vec<Order>,
    pub(crate) has_next: bool,

    #[serde(default)]
    pub(crate) cursor: String,
}

#[derive(Deserialize)]
pub(crate) struct Order {
    side: String,
    filled_value: String,
    filled_size: String,
    created_time: Timestamp,
    product_id: String,
    #[serde(rename = "order_type")]
    typing: String,
    pub(crate) product_details: Option<ProductDetails>,
}

impl Order {
    fn ticker(&self) -> &str {
        if let Some(product_details) = &self.product_details {
            &product_details.equity_details.ticker
        } else if let Some((before, _after)) = self.product_id.split_once('-') {
            before
        } else {
            &self.product_id
        }
    }
}

#[derive(Deserialize)]
pub(crate) struct ProductDetails {
    pub(crate) equity_details: EquityDetails,
}

#[derive(Deserialize)]
pub(crate) struct EquityDetails {
    pub(crate) ticker: String,
    pub(crate) base_cbrn: String,
}

pub(crate) fn run(
    asset: Option<Asset>,
    limit: u32,
    side: Option<Side>,
    ticker: Option<String>,
    since: Option<Date>,
    until: Option<Date>,
) -> Result<()> {
    let zone = TimeZone::system();

    let mut params: Vec<(&str, &str)> = Vec::new();

    // since flag
    let start: Option<String> = match since {
        Some(date) => Some(start_of_day(date, &zone)?.to_string()),
        None => None,
    };
    if let Some(start) = &start {
        params.push(("start_date", start));
    }

    // until flag
    let end: Option<String> = match until {
        Some(date) => Some(start_of_day(date.tomorrow()?, &zone)?.to_string()),
        None => None,
    };
    if let Some(end) = &end {
        params.push(("end_date", end));
    }

    // limit flag
    let limit = limit.to_string();
    params.push(("limit", &limit));

    // side flag
    if let Some(side) = side {
        params.push(("order_side", side.side_filter()));
    }

    // asset flag
    if let Some(asset) = asset {
        params.push(("product_type", asset.asset_filter()));
    }

    let api_key = load_key()?;
    let response = send_request(&api_key, ORDERS_ENDPOINT, &params)?;

    let status = response.status();
    let body = response.text()?;

    if status.is_success() {
        let parsed = parse_orders(&body)?;

        let mut orders = parsed.orders;

        // ticker flag
        if let Some(ticker) = ticker {
            orders = filter_by_ticker(orders, &ticker);
        }

        if orders.is_empty() {
            if parsed.has_next {
                println!(
                    "No matching orders among those fetched.\nMore orders exist; try a higher --limit."
                );
            } else {
                println!("No orders to show");
            }
        } else {
            build_table(&orders)?;

            match asset {
                Some(Asset::Crypto) => {
                    println!("Note: crypto bought outside Advanced Trade is not included");
                }
                Some(Asset::Equity) => {}
                None => println!("Note: crypto bought outside Advanced Trade is not included"),
            }

            if parsed.has_next {
                println!("More orders exist than are shown.");
            }
        }
    } else {
        bail!(
            "GET {ORDERS_ENDPOINT} failed with {status}\nresponse body: {body}\n\nCheck permissions with 'coin auth --verify'"
        );
    }

    Ok(())
}

pub(crate) fn parse_orders(body: &str) -> Result<OrdersResponse> {
    let response: OrdersResponse =
        serde_json::from_str(body).context("failed to parse the orders response")?;

    Ok(response)
}

fn build_table(orders: &[Order]) -> Result<()> {
    let zone = TimeZone::system();
    let mut table = Table::new();

    table.load_style(TABLE_STYLE).set_header(table_headers(&[
        "SIDE", "TICKER", "QTY", "TOTAL", "TYPE", "DATE",
    ]));

    for order in orders {
        let ticker = order.ticker();
        let side_color = match order.side.as_str() {
            "BUY" => Color::Green,
            "SELL" => Color::Red,
            _ => Color::Reset,
        };

        table.add_row(vec![
            Cell::new(&order.side).fg(side_color),
            Cell::new(ticker).fg(MAIN_COLOR),
            Cell::new(&order.filled_size),
            Cell::new(format_dollars(&order.filled_value)?),
            Cell::new(short_type(&order.typing)),
            Cell::new(format_date(order.created_time, &zone)).fg(Color::DarkGrey),
        ]);
    }

    align_right(&mut table, &[2, 3]);

    println!("{table}");

    Ok(())
}

fn filter_by_ticker(orders: Vec<Order>, ticker: &str) -> Vec<Order> {
    let mut matching: Vec<Order> = Vec::new();

    for order in orders {
        if order.ticker().eq_ignore_ascii_case(ticker) {
            matching.push(order);
        }
    }

    matching
}

fn short_type(order_type: &str) -> &str {
    match order_type {
        "MARKET" => "MKT",
        "LIMIT" => "LMT",
        _ => order_type,
    }
}

#[cfg(test)]
mod tests;
