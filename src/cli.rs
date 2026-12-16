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
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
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
    pub fn asset_filter(self) -> &'static str {
        match self {
            Asset::Crypto => "SPOT",
            Asset::Equity => "EQUITY",
        }
    }
}

// The order side to show, for `--side`
#[derive(Clone, Copy, ValueEnum)]
pub enum Side {
    Buy,
    Sell,
}

impl Side {
    // The value Coinbase expects for the `order_side` parameter
    pub fn side_filter(self) -> &'static str {
        match self {
            Side::Buy => "BUY",
            Side::Sell => "SELL",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    use std::path::Path;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    // ------ tests for the auth command ------
    #[test]
    fn rejects_auth_without_path_or_verify() {
        assert!(Cli::try_parse_from(["coin", "auth"]).is_err());
    }

    #[test]
    fn parse_auth_with_path() {
        let cli = Cli::try_parse_from(["coin", "auth", "cdp_api_key.json"]).unwrap();

        assert!(matches!(
            cli.command,
            Command::Auth {
                path: Some(ref path),
                force: false,
                verify: false
            } if path == Path::new("cdp_api_key.json")
        ));
    }

    #[test]
    fn parse_auth_with_force() {
        for flag in ["--force", "-f"] {
            let cli = Cli::try_parse_from(["coin", "auth", "cdp_api_key.json", flag]).unwrap();

            assert!(matches!(cli.command, Command::Auth { force: true, .. }));
        }
    }

    #[test]
    fn parse_auth_with_verify() {
        let cli = Cli::try_parse_from(["coin", "auth", "--verify"]).unwrap();

        assert!(matches!(
            cli.command,
            Command::Auth {
                path: None,
                force: false,
                verify: true
            }
        ));
    }

    #[test]
    fn rejects_auth_verify_with_path() {
        assert!(Cli::try_parse_from(["coin", "auth", "cdp_api_key.json", "--verify"]).is_err());
    }

    #[test]
    fn rejects_auth_verify_with_force() {
        assert!(Cli::try_parse_from(["coin", "auth", "--verify", "--force"]).is_err());
    }

    // ------ tests for the orders command ------
    #[test]
    fn parse_orders() {
        let cli = Cli::try_parse_from(["coin", "orders"]).unwrap();

        assert!(matches!(cli.command, Command::Orders { .. }));
    }

    #[test]
    fn rejects_unknown_command() {
        assert!(Cli::try_parse_from(["coin", "delete"]).is_err());
    }

    #[test]
    fn orders_limit_defaults_to_20() {
        let cli = Cli::try_parse_from(["coin", "orders"]).unwrap();

        assert!(matches!(cli.command, Command::Orders { limit: 20, .. }));
    }

    #[test]
    fn orders_accepts_limit() {
        let cli = Cli::try_parse_from(["coin", "orders", "--limit", "5"]).unwrap();

        assert!(matches!(cli.command, Command::Orders { limit: 5, .. }));
    }

    #[test]
    fn orders_rejects_a_limit_that_is_not_a_number() {
        assert!(Cli::try_parse_from(["coin", "orders", "--limit", "abc"]).is_err());
    }

    #[test]
    fn orders_side_defaults_to_none() {
        let cli = Cli::try_parse_from(["coin", "orders"]).unwrap();

        assert!(matches!(cli.command, Command::Orders { side: None, .. }));
    }

    #[test]
    fn orders_accepts_side() {
        let cli = Cli::try_parse_from(["coin", "orders", "--side", "sell"]).unwrap();

        assert!(matches!(
            cli.command,
            Command::Orders {
                side: Some(Side::Sell),
                ..
            }
        ));
    }

    #[test]
    fn orders_accepts_side_short_flag() {
        let cli = Cli::try_parse_from(["coin", "orders", "-S", "buy"]).unwrap();

        assert!(matches!(
            cli.command,
            Command::Orders {
                side: Some(Side::Buy),
                ..
            }
        ));
    }

    #[test]
    fn orders_lowercase_s_is_still_since() {
        let cli = Cli::try_parse_from(["coin", "orders", "-s", "2026-11-10"]).unwrap();

        assert!(matches!(
            cli.command,
            Command::Orders {
                since: Some(_),
                side: None,
                ..
            }
        ));
    }

    #[test]
    fn orders_rejects_an_unknown_side() {
        assert!(Cli::try_parse_from(["coin", "orders", "--side", "hold"]).is_err());
    }

    #[test]
    fn side_uses_the_spelling_coinbase_expects() {
        assert_eq!(Side::Buy.side_filter(), "BUY");
        assert_eq!(Side::Sell.side_filter(), "SELL");
    }

    #[test]
    fn orders_asset_defaults_to_none() {
        let cli = Cli::try_parse_from(["coin", "orders"]).unwrap();

        assert!(matches!(cli.command, Command::Orders { asset: None, .. }));
    }

    #[test]
    fn orders_accepts_asset_crypto() {
        let cli = Cli::try_parse_from(["coin", "orders", "--asset", "crypto"]).unwrap();

        assert!(matches!(
            cli.command,
            Command::Orders {
                asset: Some(Asset::Crypto),
                ..
            }
        ));
    }

    #[test]
    fn orders_accepts_asset_equity() {
        let cli = Cli::try_parse_from(["coin", "orders", "--asset", "equity"]).unwrap();

        assert!(matches!(
            cli.command,
            Command::Orders {
                asset: Some(Asset::Equity),
                ..
            }
        ));
    }

    #[test]
    fn orders_rejects_an_unknown_asset() {
        assert!(Cli::try_parse_from(["coin", "orders", "--asset", "spot"]).is_err());
    }

    #[test]
    fn orders_accepts_asset_with_side() {
        let cli =
            Cli::try_parse_from(["coin", "orders", "--asset", "crypto", "--side", "buy"]).unwrap();

        assert!(matches!(
            cli.command,
            Command::Orders {
                asset: Some(Asset::Crypto),
                side: Some(Side::Buy),
                ..
            }
        ));
    }

    #[test]
    fn asset_uses_the_spelling_coinbase_expects() {
        assert_eq!(Asset::Crypto.asset_filter(), "SPOT");
        assert_eq!(Asset::Equity.asset_filter(), "EQUITY");
    }

    #[test]
    fn orders_accepts_ticker() {
        let cli = Cli::try_parse_from(["coin", "orders", "--ticker", "NVDA"]).unwrap();

        assert!(matches!(cli.command, Command::Orders { ticker: Some(ref t), .. } if t == "NVDA"));
    }

    #[test]
    fn orders_ticker_defaults_to_none() {
        let cli = Cli::try_parse_from(["coin", "orders"]).unwrap();

        assert!(matches!(cli.command, Command::Orders { ticker: None, .. }));
    }

    #[test]
    fn orders_accepts_since_and_until() {
        let cli = Cli::try_parse_from([
            "coin",
            "orders",
            "--since",
            "2026-11-10",
            "--until",
            "2026-11-12",
        ])
        .unwrap();

        assert!(matches!(
            cli.command,
            Command::Orders {
                since: Some(_),
                until: Some(_),
                ..
            }
        ));
    }

    #[test]
    fn orders_rejects_a_since_that_is_not_a_date() {
        assert!(Cli::try_parse_from(["coin", "orders", "--since", "banana"]).is_err());
    }

    #[test]
    fn holdings_asset_defaults_to_none() {
        let cli = Cli::try_parse_from(["coin", "holdings"]).unwrap();

        assert!(matches!(cli.command, Command::Holdings { asset: None }));
    }

    #[test]
    fn holdings_accepts_asset_crypto() {
        let cli = Cli::try_parse_from(["coin", "holdings", "--asset", "crypto"]).unwrap();

        assert!(matches!(
            cli.command,
            Command::Holdings {
                asset: Some(Asset::Crypto)
            }
        ));
    }

    #[test]
    fn holdings_accepts_asset_short_flag() {
        let cli = Cli::try_parse_from(["coin", "holdings", "-a", "equity"]).unwrap();

        assert!(matches!(
            cli.command,
            Command::Holdings {
                asset: Some(Asset::Equity)
            }
        ));
    }

    #[test]
    fn holdings_rejects_an_unknown_asset() {
        assert!(Cli::try_parse_from(["coin", "holdings", "--asset", "spot"]).is_err());
    }
}
