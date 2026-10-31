use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread::{self, JoinHandle};

use flate2::read::DeflateDecoder;

use super::*;

fn unbase64(text: &str) -> Vec<u8> {
    let value = |c: u8| {
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
            .iter()
            .position(|a| *a == c)
            .expect("base64 digit") as u32
    };
    let digits: Vec<u8> = text.bytes().filter(|c| *c != b'=').collect();
    digits
        .chunks(4)
        .flat_map(|chunk| {
            let word = chunk
                .iter()
                .enumerate()
                .fold(0u32, |word, (i, c)| word | value(*c) << (18 - 6 * i));
            (0..chunk.len() - 1).map(move |i| (word >> (16 - 8 * i)) as u8)
        })
        .collect()
}

/// Opens a request body the way PrivateBin's page does with the link's key.
fn decrypt(body: &str, key: &str) -> String {
    let body: Value = serde_json::from_str(body).expect("json body");
    let master = bs58::decode(key).into_vec().expect("base58 key");
    let params = &body["adata"][0];
    let iv = unbase64(params[0].as_str().expect("iv"));
    let salt = unbase64(params[1].as_str().expect("salt"));
    assert_eq!(params[2], 100_000);
    assert_eq!(body["v"], 2);
    assert_eq!(body["meta"]["expire"], "1week");
    let ciphertext = unbase64(body["ct"].as_str().expect("ct"));
    let plain = cipher(&master, &salt)
        .expect("cipher")
        .decrypt(
            Nonce::<U16>::from_slice(&iv),
            Payload {
                msg: &ciphertext,
                aad: body["adata"].to_string().as_bytes(),
            },
        )
        .expect("decrypts");
    let mut json = String::new();
    DeflateDecoder::new(plain.as_slice())
        .read_to_string(&mut json)
        .expect("inflates");
    let paste: Value = serde_json::from_str(&json).expect("paste json");
    paste["paste"].as_str().expect("paste text").to_string()
}

struct Request {
    head: String,
    body: String,
}

/// Answers one request with `reply` and returns what it received.
fn fake_server(reply: &str) -> (String, JoinHandle<Request>) {
    let reply = reply.to_owned();
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}", listener.local_addr().expect("address"));
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let request = read_request(&mut stream);
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
            reply.len()
        );
        stream.write_all(response.as_bytes()).expect("respond");
        request
    });
    (url, handle)
}

fn read_request(stream: &mut std::net::TcpStream) -> Request {
    let mut data = Vec::new();
    let mut buf = [0u8; 4096];
    let (head, length) = loop {
        let read = stream.read(&mut buf).expect("read");
        data.extend_from_slice(&buf[..read]);
        let text = String::from_utf8_lossy(&data).into_owned();
        if let Some((head, _)) = text.split_once("\r\n\r\n") {
            let length = head
                .lines()
                .find_map(|line| {
                    line.to_ascii_lowercase()
                        .strip_prefix("content-length:")
                        .map(|v| v.trim().parse::<usize>().expect("length"))
                })
                .unwrap_or(0);
            break (head.to_string(), length);
        }
    };
    let start = head.len() + 4;
    while data.len() < start + length {
        let read = stream.read(&mut buf).expect("read body");
        data.extend_from_slice(&buf[..read]);
    }
    Request {
        head,
        body: String::from_utf8_lossy(&data[start..start + length]).into_owned(),
    }
}

#[test]
fn base64_matches_the_standard_vectors() {
    assert_eq!(base64(b""), "");
    assert_eq!(base64(b"f"), "Zg==");
    assert_eq!(base64(b"fo"), "Zm8=");
    assert_eq!(base64(b"foo"), "Zm9v");
    assert_eq!(base64(b"foob"), "Zm9vYg==");
    assert_eq!(base64(&[0xfb, 0xff]), "+/8=");
}

#[test]
fn what_is_encrypted_opens_with_the_key_of_the_link() {
    let text = "[ERROR] line one\nline two with ñ and 日本\n".repeat(50);
    let paste = encrypt(&text).expect("encrypts");
    assert_eq!(decrypt(&paste.body, &paste.key), text);
}

#[test]
fn every_paste_gets_its_own_key_and_nothing_readable() {
    let first = encrypt("secret log line").expect("first");
    let second = encrypt("secret log line").expect("second");
    assert_ne!(first.key, second.key);
    assert_ne!(first.body, second.body);
    assert!(!first.body.contains("secret log line"));
    assert!(!first.body.contains(&first.key));
    assert_eq!(bs58::decode(&first.key).into_vec().expect("key").len(), 32);
}

#[test]
fn the_wrong_key_does_not_open_it() {
    let paste = encrypt("secret").expect("encrypts");
    let other = encrypt("other").expect("other");
    let opened = std::panic::catch_unwind(|| decrypt(&paste.body, &other.key));
    assert!(opened.is_err());
}

#[test]
fn the_request_has_the_privatebin_shape_and_the_link_opens_it() {
    let (url, request) = fake_server(r#"{"status":0,"id":"abc123","deletetoken":"x"}"#);
    let link = upload(&url, "Error: something failed\nsecond line").expect("uploads");
    let request = request.join().expect("request");
    let head = request.head.to_ascii_lowercase();
    assert!(head.starts_with("post / http/1.1"));
    assert!(head.contains("x-requested-with: jsonhttprequest"));
    assert!(head.contains("content-type: application/json"));
    let (page, key) = link.split_once('#').expect("fragment");
    assert_eq!(page, format!("{url}/?abc123"));
    assert_eq!(
        decrypt(&request.body, key),
        "Error: something failed\nsecond line"
    );
    assert!(!request.head.contains(key) && !request.body.contains(key));
}

#[test]
fn a_rejected_paste_reports_the_servers_message() {
    let (url, request) = fake_server(r#"{"status":1,"message":"Paste is too big"}"#);
    let error = upload(&url, "x").expect_err("rejected");
    request.join().expect("request");
    assert!(matches!(error, CommandError::Network(message) if message == "Paste is too big"));
}

#[test]
fn the_link_joins_server_id_and_key() {
    assert_eq!(
        paste_url("https://privatebin.net/", "id", "key"),
        "https://privatebin.net/?id#key"
    );
}

#[test]
fn production_reader_opens_legacy_and_versioned_text_and_refuses_wrong_keys() {
    for text in [
        "A mod {packageid: example.mod}",
        r#"{"version":1,"mods":[]}"#,
    ] {
        let paste = encrypt(text).unwrap();
        let master = bs58::decode(&paste.key).into_vec().unwrap();
        assert_eq!(read::open(&paste.body, &master).unwrap(), text);
        assert!(read::open(&paste.body, &[0; 32]).is_err());
    }
}

#[test]
fn reader_refuses_malformed_and_unsupported_encryption_without_panicking() {
    let paste = encrypt("list").unwrap();
    let master = bs58::decode(&paste.key).into_vec().unwrap();
    let mut body: Value = serde_json::from_str(&paste.body).unwrap();
    body["adata"][0][0] = json!("YQ==");
    assert!(read::open(&body.to_string(), &master).is_err());
    body["adata"][0][2] = json!(4_000_000_000u64);
    assert!(read::open(&body.to_string(), &master).is_err());
    assert!(read::open("{}", &master).is_err());
    assert!(read::open("not JSON", &master).is_err());
}

#[test]
fn reader_fetches_encrypted_list_without_sending_the_key() {
    let paste = encrypt("Legacy {packageid: test.mod}").unwrap();
    let (server, request) = fake_server(&paste.body);
    let url = paste_url(&server, "abc123", &paste.key);
    assert_eq!(
        read::read_from(&url, &server).unwrap(),
        "Legacy {packageid: test.mod}"
    );
    let request = request.join().unwrap();
    assert!(request.head.starts_with("GET /?abc123 HTTP/1.1"));
    assert!(
        request
            .head
            .to_lowercase()
            .contains("x-requested-with: jsonhttprequest")
    );
    assert!(!request.head.contains(&paste.key));
    assert!(!request.body.contains(&paste.key));
    assert!(read::read_from(&url, "https://other.test").is_err());
    assert!(read::read_from(&format!("{server}/?abc123#wrong"), &server).is_err());
}
