use anyhow::{Context, Result, bail};
use comfy_table::Table;
use serde::Deserialize;

use crate::cli::Side;
use crate::client::send_request;
use crate::keystore::load_key;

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
    created_time: String,
    #[serde(rename = "order_type")]
    typing: String,
    pub(crate) product_details: ProductDetails,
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

pub(crate) fn run(limit: u32, side: Option<Side>, ticker: Option<String>) -> Result<()> {
    let mut params: Vec<(&str, &str)> = Vec::new();

    params.push(QUERY);

    // limit flag
    let limit = limit.to_string();
    params.push(("limit", &limit));

    // side flag
    if let Some(side) = side {
        params.push(("order_side", side.side_filter()));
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
            build_table(&orders);

            if parsed.has_next {
                println!("More orders exist than are shown.");
            }
        }
    } else {
        bail!("GET {ORDERS_ENDPOINT} failed with {status}\nresponse body: {body}");
    }

    Ok(())
}

pub(crate) fn parse_orders(body: &str) -> Result<OrdersResponse> {
    let response: OrdersResponse =
        serde_json::from_str(body).context("failed to parse the orders response")?;

    Ok(response)
}

fn build_table(orders: &[Order]) {
    let mut table = Table::new();
    table.set_header(vec![
        "Side", "Ticker", "Shares", "Amount", "Type", "DateTime",
    ]);

    for order in orders {
        let ticker = order.product_details.equity_details.ticker.as_str();

        table.add_row(vec![
            order.side.as_str(),
            ticker,
            order.filled_size.as_str(),
            order.filled_value.as_str(),
            order.typing.as_str(),
            order.created_time.as_str(),
        ]);
    }

    println!("{table}");
}

fn filter_by_ticker(orders: Vec<Order>, ticker: &str) -> Vec<Order> {
    let mut matching: Vec<Order> = Vec::new();

    for order in orders {
        if order
            .product_details
            .equity_details
            .ticker
            .eq_ignore_ascii_case(ticker)
        {
            matching.push(order);
        }
    }

    matching
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_orders_response() {
        let body = include_str!("../../tests/fixtures/orders.json");

        let parsed = parse_orders(body).unwrap();

        assert_eq!(parsed.orders.len(), 2);
        assert_eq!(parsed.orders[0].side, "BUY");
        assert_eq!(parsed.orders[0].filled_size, "2");
        assert_eq!(
            parsed.orders[1].product_details.equity_details.ticker,
            "GLOBX"
        );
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
        let body = include_str!("../../tests/fixtures/orders.json");
        let parsed = parse_orders(body).unwrap();

        let orders = filter_by_ticker(parsed.orders, "ACME");

        assert_eq!(orders.len(), 1);
        assert_eq!(orders[0].product_details.equity_details.ticker, "ACME");
    }

    #[test]
    fn filter_by_ticker_ignores_case() {
        let body = include_str!("../../tests/fixtures/orders.json");
        let parsed = parse_orders(body).unwrap();

        let orders = filter_by_ticker(parsed.orders, "globx");

        assert_eq!(orders.len(), 1);
    }

    #[test]
    fn filter_by_ticker_returns_nothing_for_an_unknown_ticker() {
        let body = include_str!("../../tests/fixtures/orders.json");
        let parsed = parse_orders(body).unwrap();

        let orders = filter_by_ticker(parsed.orders, "ZZZZ");

        assert!(orders.is_empty());
    }
}
