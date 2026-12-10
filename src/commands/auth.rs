use anyhow::{Context, Result};

use std::fs;
use std::path::{Path, PathBuf};

use crate::client::parse_key;
use crate::keystore::save_key;

pub fn run(path: &Path, force: bool) -> Result<()> {
    let content: String =
        // nosemgrep: rust.actix.path-traversal.tainted-path.tainted-path -- the path is a CLI argument from the user running the command
        fs::read_to_string(path).with_context(|| format!("unable to read {}", path.display()))?;

    parse_key(&content)?;

    let saved_location: PathBuf = save_key(&content, force)?;

    println!(
        "Saved the API key to {}\nIf the downloaded file is a separate copy, it still contains the secret. Delete it once verified working.",
        saved_location.display()
    );

    Ok(())
}
