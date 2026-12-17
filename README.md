<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://github.com/HighDesertCode/coin-cli/raw/HEAD/assets/logo-dark.svg?sanitize=true">
  <source media="(prefers-color-scheme: light)" srcset="https://github.com/HighDesertCode/coin-cli/raw/HEAD/assets/logo-light.svg?sanitize=true">
  <img alt="coin-cli" src="https://github.com/HighDesertCode/coin-cli/raw/HEAD/assets/logo-light.svg?sanitize=true">
</picture>

A Rust CLI for the Coinbase Advanced Trade API.

This is an unofficial tool and isn't affiliated with or endorsed by Coinbase. 

[![Crates.io](https://img.shields.io/crates/v/coin-cli?color=dea584&style=flat-square)](https://crates.io/crates/coin-cli)
[![MSRV](https://img.shields.io/crates/msrv/coin-cli?color=dea584&style=flat-square)](https://crates.io/crates/coin-cli)

[![Rust Test](https://img.shields.io/github/actions/workflow/status/HighDesertCode/coin-cli/rust-test.yml?branch=main&style=flat-square&label=tests)](https://github.com/HighDesertCode/coin-cli/actions/workflows/rust-test.yml)
[![Dependencies](https://img.shields.io/deps-rs/repo/github/HighDesertCode/coin-cli?style=flat-square&label=deps)](https://deps.rs/repo/github/HighDesertCode/coin-cli)

## Overview
Review the following for install, setup, and usage.

View more detailed [documentation](https://coin-cli.highdesertcode.io/documentation).

---

### Installation
#### Shell installer (Linux and macOS)

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/HighDesertCode/coin-cli/releases/latest/download/coin-cli-installer.sh | sh
```

#### PowerShell installer (Windows)

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/HighDesertCode/coin-cli/releases/latest/download/coin-cli-installer.ps1 | iex"
```

#### Homebrew

```sh
brew install HighDesertCode/tap/coin-cli
```

#### Docker

```sh
docker run --rm highdesertcode/coin-cli --help
```

See the [documentation](https://coin-cli.highdesertcode.io/documentation) for passing the API key to the container.

#### From source

Requires Rust 1.88 or newer and a C toolchain. Windows on ARM also needs Clang.

```sh
cargo install coin-cli
```

---

### Setup
You will need to create and download an API key as a `.json` file from Coinbase. This CLI is currently intended for read-only operations.

1. Visit the [API keys](https://portal.cdp.coinbase.com/api-keys/secret) screen.
2. Create a new API key, give it a name, update allowed IP addresses, then click **Advanced Settings**.
3. Under **Signature Algorithm**, make sure that `Ed25519` is selected and choose view-only.
4. Click on **Create**, pass 2FA check, then click on **Download API Key**.
5. Run `coin auth <path-to-downloaded-file>` to save the key. `coin` stores it in:
    * `~/.config/coin-cli/` on Linux and macOS.
    * `%APPDATA%\HighDesertCode\coin-cli\config\` on Windows.
6. Run `coin auth --verify` to check that the saved key works and see its permissions.

> [!CAUTION]
> Be mindful to handle your API key with care. Anyone with the file can access your account with the key's permissions.

---

### Usage
Run `coin --help` in the terminal to get more information on how to use the tool.

---

### Commands
* `auth`
    * Save or verify the Coinbase API key
* `holdings`
    * View crypto and equity holdings with average cost
* `orders`
    * View crypto and equity orders