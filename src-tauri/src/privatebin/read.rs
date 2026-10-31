//! Reads PrivateBin v2 pastes without sending the fragment key to the server.
use std::io::Read;

use flate2::read::DeflateDecoder;
use reqwest::Url;

use super::*;

const MAX_BYTES: u64 = 8 * 1024 * 1024;

fn invalid() -> CommandError {
    CommandError::Unavailable("Invalid or unsupported PrivateBin paste".into())
}

pub fn read(link: &str) -> Result<String, CommandError> {
    read_from(link, &server())
}

pub(super) fn read_from(link: &str, server: &str) -> Result<String, CommandError> {
    let (url, key) = paste_location(link, server)?;
    let client = reqwest::blocking::Client::builder()
        .timeout(TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| CommandError::Network(error.to_string()))?;
    let response = client
        .get(url)
        .header("X-Requested-With", "JSONHttpRequest")
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
        .map_err(|error| CommandError::Network(error.to_string()))?;
    let mut text = String::new();
    response
        .take(MAX_BYTES + 1)
        .read_to_string(&mut text)
        .map_err(|error| CommandError::Network(error.to_string()))?;
    if text.len() as u64 > MAX_BYTES {
        return Err(invalid());
    }
    open(&text, &key)
}

fn paste_location(link: &str, server: &str) -> Result<(Url, Vec<u8>), CommandError> {
    let mut url = Url::parse(link).map_err(|_| invalid())?;
    let configured = Url::parse(server).map_err(|_| invalid())?;
    if url.origin() != configured.origin()
        || url.path().trim_end_matches('/') != configured.path().trim_end_matches('/')
        || !url.username().is_empty()
        || url.password().is_some()
        || !url
            .query()
            .is_some_and(|id| !id.is_empty() && id.bytes().all(|c| c.is_ascii_hexdigit()))
    {
        return Err(invalid());
    }
    let fragment = url.fragment().ok_or_else(invalid)?.trim_start_matches('-');
    let key = bs58::decode(fragment).into_vec().map_err(|_| invalid())?;
    if key.len() != KEY_LEN {
        return Err(invalid());
    }
    url.set_fragment(None);
    Ok((url, key))
}

pub(super) fn open(text: &str, master: &[u8]) -> Result<String, CommandError> {
    let body: Value = serde_json::from_str(text).map_err(|_| invalid())?;
    let params = parameters(&body)?;
    let iv = decode(params[0].as_str().ok_or_else(invalid)?)?;
    let salt = decode(params[1].as_str().ok_or_else(invalid)?)?;
    if iv.len() != IV_LEN || salt.len() != SALT_LEN {
        return Err(invalid());
    }
    let ciphertext = decode(body["ct"].as_str().ok_or_else(invalid)?)?;
    let plain = cipher(master, &salt)?
        .decrypt(
            Nonce::<U16>::from_slice(&iv),
            Payload {
                msg: &ciphertext,
                aad: body["adata"].to_string().as_bytes(),
            },
        )
        .map_err(|_| invalid())?;
    let text = inflate(&plain, params[7] == "zlib")?;
    let paste: Value = serde_json::from_str(&text).map_err(|_| invalid())?;
    paste["paste"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(invalid)
}

fn parameters(body: &Value) -> Result<&Value, CommandError> {
    let params = &body["adata"][0];
    if body["v"] != 2
        || params[2] != ITERATIONS
        || params[3] != 256
        || params[4] != 128
        || params[5] != "aes"
        || params[6] != "gcm"
        || !matches!(params[7].as_str(), Some("zlib" | "none"))
    {
        return Err(invalid());
    }
    Ok(params)
}

fn inflate(plain: &[u8], compressed: bool) -> Result<String, CommandError> {
    if !compressed {
        return String::from_utf8(plain.to_vec()).map_err(|_| invalid());
    }
    let mut text = String::new();
    DeflateDecoder::new(plain)
        .take(MAX_BYTES + 1)
        .read_to_string(&mut text)
        .map_err(|_| invalid())?;
    if text.len() as u64 > MAX_BYTES {
        return Err(invalid());
    }
    Ok(text)
}

fn decode(text: &str) -> Result<Vec<u8>, CommandError> {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::new();
    let mut word = 0u32;
    let mut bits = 0;
    let digits = text.trim_end_matches('=');
    if !text.len().is_multiple_of(4) || text.len() - digits.len() > 2 {
        return Err(invalid());
    }
    for digit in digits.bytes() {
        let value = ALPHABET
            .iter()
            .position(|kept| *kept == digit)
            .ok_or_else(invalid)?;
        word = (word << 6) | value as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((word >> bits) as u8);
        }
    }
    Ok(out)
}
