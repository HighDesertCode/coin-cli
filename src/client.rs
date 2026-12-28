use anyhow::{Context, Result, ensure};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use ed25519_dalek::pkcs8::EncodePrivateKey;
use reqwest::StatusCode;
use reqwest::blocking::Response;

use std::time::{SystemTime, UNIX_EPOCH};

const HOST: &str = "api.coinbase.com";

#[derive(serde::Serialize)]
struct Claims {
    sub: String,
    iss: String,
    nbf: u64,
    exp: u64,
    uri: String,
}

#[derive(serde::Deserialize)]
pub(crate) struct Key {
    id: String,
    #[serde(rename = "privateKey")]
    private_key: String,
}

fn build_jwt(api_key: &Key, method: &str, path: &str) -> anyhow::Result<String> {
    let bytes = decoded_bytes(api_key)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();

    let uri = format!("{method} {HOST}{path}");

    let claims = Claims {
        sub: api_key.id.clone(),
        iss: "cdp".to_string(),
        nbf: now,
        exp: now + 120,
        uri,
    };

    // Set the header and key then sign the token
    let mut header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::EdDSA);
    header.kid = Some(api_key.id.clone());

    let seed: [u8; 32] = bytes[..32].try_into()?;

    let signing_key = ed25519_dalek::SigningKey::from_bytes(&seed);
    let der = signing_key.to_pkcs8_der()?;
    let key = jsonwebtoken::EncodingKey::from_ed_der(der.as_bytes());

    let token = jsonwebtoken::encode(&header, &claims, &key)?;

    Ok(token)
}

fn decoded_bytes(api_key: &Key) -> Result<Vec<u8>> {
    let bytes = STANDARD.decode(&api_key.private_key)?;

    ensure!(
        bytes.len() == 64,
        "expected 64-byte key, got {}",
        bytes.len()
    );

    Ok(bytes)
}

fn build_query(params: &[(&str, &str)]) -> String {
    if params.is_empty() {
        return String::new();
    }

    let mut pieces: Vec<String> = Vec::new();

    for (name, value) in params {
        pieces.push(format!("{name}={value}"));
    }

    format!("?{}", pieces.join("&"))
}

pub(crate) fn send_request(api_key: &Key, path: &str, params: &[(&str, &str)]) -> Result<Response> {
    let token =
        build_jwt(api_key, "GET", path).context("cdp_api_key.json is not a valid CDP key file")?;

    let query = build_query(params);

    let url = format!("https://{HOST}{path}{query}");

    let http_client = reqwest::blocking::Client::new();

    let response = http_client.get(url).bearer_auth(token).send()?;

    Ok(response)
}

pub(crate) fn parse_key(content: &str) -> Result<Key> {
    let key: Key = serde_json::from_str(content).context("not a valid key format")?;

    decoded_bytes(&key)?;

    Ok(key)
}

pub(crate) fn request_error(path: &str, status: StatusCode, body: &str) -> String {
    let mut message = format!("GET {path} failed with {status}\nresponse body: {body}");

    if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
        message.push_str("\n\nCheck the API key with 'coin auth --verify'");
    }

    message
}

#[cfg(test)]
#[path = "unit_tests/client.rs"]
mod tests;
