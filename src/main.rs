mod cli;
mod client;
mod commands;
mod keystore;
mod style;

fn main() -> anyhow::Result<()> {
    let cli = <cli::Cli as clap::Parser>::parse();
    match cli.command {
        cli::Command::Auth {
            path,
            force,
            verify,
        } => commands::auth::run(path.as_deref(), force, verify),
        cli::Command::Orders {
            asset,
            limit,
            side,
            ticker,
            since,
            until,
        } => commands::orders::run(asset, limit, side, ticker, since, until),
        cli::Command::Holdings { asset } => commands::holdings::run(asset),
    }
}
