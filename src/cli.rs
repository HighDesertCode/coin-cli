use clap::{ArgGroup, Parser, Subcommand, ValueEnum};
use jiff::civil::Date;

use std::path::PathBuf;

/// a Rust CLI for the Coinbase Advanced Trade API
#[derive(Parser)]
#[command(
    version,
    about,
    help_template = "coin {version}\n{about}\n\n{usage-heading} {usage}\n\n{all-args}{after-help}"
)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Command,
}

#[derive(Subcommand)]
pub(crate) enum Command {
    /// Save or verify the Coinbase API key
    #[command(group(ArgGroup::new("action").required(true).args(["path", "verify"])))]
    Auth {
        /// Path to the API key file downloaded from Coinbase
        path: Option<PathBuf>,

        /// Replace the saved key if one already exists
        #[arg(short, long)]
        force: bool,

        /// Check that the saved key works by calling the permissions endpoint
        #[arg(long, conflicts_with = "force")]
        verify: bool,
    },

    /// List equity and/or crypto holdings with average cost
    Holdings {
        /// Only show crypto or equity assets.
        #[arg(short = 'a', long, value_enum)]
        asset: Option<Asset>,
    },

    /// List equity and/or crypto orders from the account
    #[command(after_help = "Examples:\n  \
            coin orders --side buy\n  \
            coin orders --ticker NVDA --limit 5\n  \
            coin orders --since 2026-11-01 --until 2026-11-30\n\n\
            Dates use the local time zone. \
            --ticker filters the orders fetched, so it applies within --limit.\n\
            Crypto orders are limited to Advanced Trade; buys made in the main Coinbase app are not shown.")]
    Orders {
        /// Only show crypto or equity assets.
        #[arg(short = 'a', long, value_enum)]
        asset: Option<Asset>,

        /// Maximum number of orders to show
        #[arg(short = 'l', long, default_value_t = 20)]
        limit: u32,

        /// Only show buy or sell orders
        #[arg(short = 'S', long, value_enum)]
        side: Option<Side>,

        /// Only show orders for this ticker
        #[arg(short, long, value_name = "TICKER")]
        ticker: Option<String>,

        /// Only show orders on or after this date (YYYY-MM-DD)
        #[arg(short = 's', long, value_name = "DATE")]
        since: Option<Date>,

        /// Only show orders on or before this date (YYYY-MM-DD)
        #[arg(short = 'u', long, value_name = "DATE")]
        until: Option<Date>,
    },
}

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum Asset {
    Crypto,
    Equity,
}

impl Asset {
    pub(crate) fn asset_filter(self) -> &'static str {
        match self {
            Asset::Crypto => "SPOT",
            Asset::Equity => "EQUITY",
        }
    }
}

// The order side to show, for `--side`
#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum Side {
    Buy,
    Sell,
}

impl Side {
    // The value Coinbase expects for the `order_side` parameter
    pub(crate) fn side_filter(self) -> &'static str {
        match self {
            Side::Buy => "BUY",
            Side::Sell => "SELL",
        }
    }
}

#[cfg(test)]
#[path = "unit_tests/cli.rs"]
mod tests;
