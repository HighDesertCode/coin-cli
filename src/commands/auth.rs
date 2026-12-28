use anyhow::{Context, Result, bail};
use reqwest::StatusCode;
use serde::Deserialize;

use std::fs;
use std::path::{Path, PathBuf};

use crate::client::{parse_key, send_request};
use crate::keystore::{load_key, save_key};

const PERMISSIONS_ENDPOINT: &str = "/api/v3/brokerage/key_permissions";

#[derive(Deserialize)]
struct PermissionsResponse {
    can_view: bool,
    can_trade: bool,
    can_transfer: bool,
}

pub(crate) fn run(path: Option<&Path>, force: bool, verify: bool) -> Result<()> {
    if verify {
        return flag_verify();
    }

    let Some(path) = path else {
        bail!("a path is required unless --verify is used")
    };

    let content: String =
        // nosemgrep: rust.actix.path-traversal.tainted-path.tainted-path -- the path is a CLI argument from the user running the command
        fs::read_to_string(path).with_context(|| format!("unable to read {}", path.display()))?;

    parse_key(&content)?;

    let saved_location: PathBuf = save_key(&content, force)?;

    println!(
        "Saved the API key to {}\nIf the downloaded file is a separate copy, it still contains the secret. Delete it once verified working.\nVerify permissions with 'coin auth --verify'",
        saved_location.display()
    );

    Ok(())
}

fn flag_verify() -> Result<()> {
    let api_key = load_key()?;
    let response = send_request(&api_key, PERMISSIONS_ENDPOINT, &[])?;

    let status = response.status();
    let body = response.text()?;

    if status.is_success() {
        let parsed = parse_permissions(&body)?;

        let perms_list = flag_verify_permissions_list(&parsed);

        println!("{perms_list}");

        Ok(())
    } else if status == StatusCode::UNAUTHORIZED {
        bail!(
            "the saved key was not accepted. Run 'coin auth <PATH> --force' to replace the current key if a new one was created"
        );
    } else {
        bail!("GET {PERMISSIONS_ENDPOINT} failed with {status}\nresponse body: {body}");
    }
}

fn flag_verify_permissions_list(permissions: &PermissionsResponse) -> String {
    let view = permissions.can_view;
    let trade = permissions.can_trade;
    let transfer = permissions.can_transfer;

    let perms = format!(
        "{}\n  {:<12}{view}\n  {:<12}{trade}\n  {:<12}{transfer}",
        "The saved API key works", "View", "Trade", "Transfer"
    );

    perms
}

fn parse_permissions(body: &str) -> Result<PermissionsResponse> {
    let response: PermissionsResponse =
        serde_json::from_str(body).context("failed to parse the permissions response")?;

    Ok(response)
}

#[cfg(test)]
mod tests;
