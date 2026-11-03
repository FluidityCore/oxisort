//! Uploads text to a PrivateBin server (v2 format), encrypted on this side.
//! The server never sees the key: it only travels in the URL fragment.
//!
//! Adapted from RimSort app/utils/privatebin.py (GPL-3.0).

use std::io::Write;
use std::time::Duration;

use aes_gcm::aead::consts::U16;
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::aes::Aes256;
use aes_gcm::{AesGcm, Nonce};
use flate2::Compression;
use flate2::write::DeflateEncoder;
use pbkdf2::pbkdf2_hmac;
use reqwest::header::{CONTENT_TYPE, USER_AGENT};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::Sha256;

use crate::error::CommandError;

mod read;
pub use read::read;

const DEFAULT_SERVER: &str = "https://privatebin.net";
const TIMEOUT: Duration = Duration::from_secs(60);
const ITERATIONS: u32 = 100_000;
const EXPIRATION: &str = "1week";
const IV_LEN: usize = 16;
const SALT_LEN: usize = 8;
const KEY_LEN: usize = 32;

/// AES-256-GCM with the 16-byte nonce PrivateBin uses.
type Cipher = AesGcm<Aes256, U16>;

/// What goes to the server, and the key that opens it.
struct Paste {
    body: String,
    /// Base58 of the master key, for the URL fragment.
    key: String,
}

#[derive(Deserialize)]
struct Reply {
    status: i64,
    id: Option<String>,
    message: Option<String>,
}

/// The server to upload to: `OXISORT_PRIVATEBIN_URL` (end-to-end tests point
/// it at a local server), else privatebin.net.
pub fn server() -> String {
    std::env::var("OXISORT_PRIVATEBIN_URL")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| DEFAULT_SERVER.into())
}

/// Uploads `text` to `server` and returns the link that opens it.
pub fn upload(server: &str, text: &str) -> Result<String, CommandError> {
    let paste = encrypt(text)?;
    let client = reqwest::blocking::Client::builder()
        .timeout(TIMEOUT)
        .build()
        .map_err(|error| CommandError::Network(error.to_string()))?;
    let reply = post(&client, server, paste.body)?;
    let id = parse_reply(&reply)?;
    Ok(paste_url(server, &id, &paste.key))
}

fn post(
    client: &reqwest::blocking::Client,
    server: &str,
    body: String,
) -> Result<String, CommandError> {
    client
        .post(server)
        .header(CONTENT_TYPE, "application/json")
        .header("X-Requested-With", "JSONHttpRequest")
        .header(USER_AGENT, "Oxisort")
        .body(body)
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
        .and_then(reqwest::blocking::Response::text)
        .map_err(|error| CommandError::Network(error.to_string()))
}

fn parse_reply(text: &str) -> Result<String, CommandError> {
    let reply: Reply = serde_json::from_str(text)
        .map_err(|error| CommandError::Network(format!("Invalid PrivateBin reply: {error}")))?;
    match (reply.status, reply.id) {
        (0, Some(id)) if !id.is_empty() => Ok(id),
        _ => Err(CommandError::Network(
            reply
                .message
                .unwrap_or_else(|| "PrivateBin rejected the paste".into()),
        )),
    }
}

fn paste_url(server: &str, id: &str, key: &str) -> String {
    format!("{}/?{id}#{key}", server.trim_end_matches('/'))
}

/// The request body for `text`, with a fresh random key.
fn encrypt(text: &str) -> Result<Paste, CommandError> {
    let master: [u8; KEY_LEN] = random()?;
    let iv: [u8; IV_LEN] = random()?;
    let salt: [u8; SALT_LEN] = random()?;
    let adata = adata(&iv, &salt);
    let ciphertext = seal(&master, &iv, &salt, &adata, text)?;
    let body = json!({
        "v": 2,
        "adata": adata,
        "ct": base64(&ciphertext),
        "meta": { "expire": EXPIRATION },
    });
    Ok(Paste {
        body: body.to_string(),
        key: bs58::encode(master).into_string(),
    })
}

/// The cipher parameters PrivateBin authenticates along with the text.
fn adata(iv: &[u8], salt: &[u8]) -> Value {
    json!([
        [
            base64(iv),
            base64(salt),
            ITERATIONS,
            256,
            128,
            "aes",
            "gcm",
            "zlib"
        ],
        "plaintext",
        0,
        0
    ])
}

fn seal(
    master: &[u8],
    iv: &[u8],
    salt: &[u8],
    adata: &Value,
    text: &str,
) -> Result<Vec<u8>, CommandError> {
    let compressed = deflate(&json!({ "paste": text }).to_string())?;
    let cipher = cipher(master, salt)?;
    cipher
        .encrypt(
            Nonce::<U16>::from_slice(iv),
            Payload {
                msg: &compressed,
                aad: adata.to_string().as_bytes(),
            },
        )
        .map_err(|_| CommandError::Internal("Could not encrypt the paste".into()))
}

fn cipher(master: &[u8], salt: &[u8]) -> Result<Cipher, CommandError> {
    let mut key = [0u8; KEY_LEN];
    pbkdf2_hmac::<Sha256>(master, salt, ITERATIONS, &mut key);
    Cipher::new_from_slice(&key).map_err(|error| CommandError::Internal(error.to_string()))
}

/// Raw deflate, as PrivateBin's `zlib` compression.
fn deflate(text: &str) -> Result<Vec<u8>, CommandError> {
    let io = |error: std::io::Error| CommandError::Internal(error.to_string());
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(text.as_bytes()).map_err(io)?;
    encoder.finish().map_err(io)
}

/// Standard base64 with padding.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let word = chunk.iter().enumerate().fold(0u32, |word, (index, byte)| {
            word | u32::from(*byte) << (16 - 8 * index)
        });
        for index in 0..4 {
            if index <= chunk.len() {
                out.push(char::from(
                    ALPHABET[(word >> (18 - 6 * index) & 63) as usize],
                ));
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn random<const N: usize>() -> Result<[u8; N], CommandError> {
    let mut bytes = [0u8; N];
    getrandom::fill(&mut bytes).map_err(|error| CommandError::Internal(error.to_string()))?;
    Ok(bytes)
}

#[cfg(test)]
mod tests;
