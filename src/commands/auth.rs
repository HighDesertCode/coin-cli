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

pub fn run(path: Option<&Path>, force: bool, verify: bool) -> Result<()> {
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
mod tests {
    use super::*;

    #[test]
    fn parse_permissions_reads_the_three_flags() {
        let body = r#"{ "can_view": true, "can_trade": false, "can_transfer": false }"#;

        let parsed = parse_permissions(body).unwrap();

        assert!(parsed.can_view);
        assert!(!parsed.can_trade);
        assert!(!parsed.can_transfer);
    }

    #[test]
    fn parse_permissions_ignores_other_fields() {
        let body = r#"{
            "can_view": true,
            "can_trade": true,
            "can_transfer": false,
            "portfolio_uuid": "00000000-0000-0000-0000-000000000000",
            "portfolio_type": "DEFAULT"
        }"#;

        let parsed = parse_permissions(body).unwrap();

        assert!(parsed.can_trade);
    }

    #[test]
    fn parse_permissions_rejects_invalid_json() {
        let err = parse_permissions("this is invalid json").err().unwrap();

        assert!(
            err.to_string()
                .contains("failed to parse the permissions response")
        );
    }

    #[test]
    fn parse_permissions_rejects_a_missing_flag() {
        let body = r#"{ "can_view": true, "can_trade": true }"#;

        assert!(parse_permissions(body).is_err());
    }

    #[test]
    fn permissions_list_shows_each_permission_on_its_own_line() {
        let permissions = PermissionsResponse {
            can_view: true,
            can_trade: false,
            can_transfer: false,
        };

        let expected = "\
The saved API key works
  View        true
  Trade       false
  Transfer    false";

        assert_eq!(flag_verify_permissions_list(&permissions), expected);
    }
}
