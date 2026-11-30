//! Explicit public uploads to pic.sl.al using the observed browser API contract.
//! Fresh per-command session; no stored credentials or ModelHub key forwarding.
use anyhow::{ensure, Context, Result};
use reqwest::{cookie::{CookieStore, Jar}, header::HeaderValue, Client, Url};
use serde_json::{json, Value};
use std::{fs, io::Read, path::Path, sync::Arc, time::Duration};
use uuid::Uuid;

pub const BASE: &str = "https://pic.sl.al";
const MAX_BYTES: u64 = 200_000_000; // provider's advertised 200 MB file limit

fn image_mime(bytes: &[u8]) -> Result<(&'static str, &'static str)> {
    let k = infer::get(bytes).context("Unrecognized image signature")?;
    match k.mime_type() {
        "image/jpeg" => Ok(("image/jpeg", "jpg")),
        "image/png" => Ok(("image/png", "png")),
        "image/webp" => Ok(("image/webp", "webp")),
        _ => anyhow::bail!("Only JPEG, PNG and WebP images are enabled for upload"),
    }
}

fn upload_token(body: &Value) -> Result<HeaderValue> {
    ensure!(body.get("ok").and_then(Value::as_bool) == Some(true),
        "Image host refused the token request");
    ensure!(body.get("expires_in").and_then(Value::as_u64).is_some_and(|n| n > 0),
        "Image host returned an invalid token lifetime");
    let token = body.get("token").and_then(Value::as_str).filter(|s| !s.trim().is_empty())
        .context("Image host response is missing the upload token")?;
    let mut header = HeaderValue::from_str(token)
        .map_err(|_| anyhow::anyhow!("Image host returned an invalid upload token"))?;
    header.set_sensitive(true);
    Ok(header)
}

fn upload_result(body: &Value) -> Result<(Url, bool)> {
    ensure!(body.get("success").and_then(Value::as_bool) == Some(true),
        "Image host did not confirm upload success");
    let value = body.pointer("/data/url").and_then(Value::as_str)
        .context("Successful upload response is missing data.url")?;
    let u = Url::parse(value).map_err(|_| anyhow::anyhow!("Expected an absolute image URL"))?;
    ensure!(u.scheme() == "https" && u.host_str() == Some("pic.sl.al")
        && u.port_or_known_default() == Some(443) && u.username().is_empty()
        && u.password().is_none() && u.fragment().is_none() && u.path().starts_with("/f/"),
        "Expected a direct HTTPS file link on pic.sl.al");
    let duplicate = body.get("code").and_then(Value::as_str) == Some("duplicate")
        || body.pointer("/data/is_duplicate").and_then(Value::as_bool) == Some(true);
    Ok((u, duplicate))
}

fn ajax(client: &Client, path: &str) -> reqwest::RequestBuilder {
    client.post(format!("{BASE}{path}"))
        .header("origin", BASE)
        .header("x-requested-with", "XMLHttpRequest")
        .header("accept", "application/json")
}

pub async fn run(path: &Path, yes: bool) -> Result<()> {
    let file = fs::File::open(path).context("Cannot open local image")?;
    let meta = file.metadata()?;
    ensure!(meta.is_file() && meta.len() > 0 && meta.len() <= MAX_BYTES,
        "Expected a regular nonempty image file no larger than 200 MB");
    if !yes {
        let mut header = Vec::new();
        file.take(8192).read_to_end(&mut header)?;
        let (mime, _) = image_mime(&header)?;
        println!("{}", serde_json::to_string_pretty(&json!({
            "dry_run": true, "file": path, "bytes": meta.len(), "mime": mime,
            "image_host": BASE, "public_upload": true, "network_called": false
        }))?);
        return Ok(());
    }

    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    ensure!(!bytes.is_empty() && bytes.len() as u64 <= MAX_BYTES, "Image exceeds host limit");
    let (mime, ext) = image_mime(&bytes)?;
    // A random filename avoids exposing the original path/name.
    let filename = format!("{}.{ext}", Uuid::new_v4());
    let jar = Arc::new(Jar::default());
    let client = Client::builder()
        .user_agent(concat!("seedance-cli/", env!("CARGO_PKG_VERSION")))
        .cookie_provider(jar.clone())
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .timeout(Duration::from_secs(180)).build()?;

    let home = Url::parse(&format!("{BASE}/"))?;
    let session = client.get(home.clone()).send().await
        .context("Cannot establish pic.sl.al session; use the website manually if required")?;
    ensure!(session.status().is_success(),
        "Image host session HTTP {}; use the website manually if blocked", session.status());
    let has_session = jar.cookies(&home).and_then(|h| h.to_str().ok().map(|s|
        s.split(';').any(|c| c.trim_start().starts_with("__Host-imgsess=")))).unwrap_or(false);
    ensure!(has_session, "Image host did not issue a session cookie; use the website manually");
    drop(session);

    let response = ajax(&client, "/api/upload-token").header("content-length", "0")
        .send().await.context("Cannot obtain a fresh image upload token")?;
    ensure!(response.status().is_success(), "Image host token HTTP {}", response.status());
    let token_json: Value = response.json().await
        .map_err(|_| anyhow::anyhow!("Image host token response is not valid JSON"))?;
    let token = upload_token(&token_json)?;
    // The token is obtained immediately before upload; never cached, printed or persisted.
    let response = ajax(&client, "/api/upload")
        .header("content-type", mime)
        .header("x-filename", filename)
        .header("x-upload-token", token)
        .body(bytes)
        .send().await.context("Upload outcome uncertain; do not retry automatically")?;
    ensure!(response.status().is_success(), "Image host upload HTTP {}; do not retry automatically", response.status());
    let body: Value = response.json().await
        .map_err(|_| anyhow::anyhow!("Upload response is not valid JSON; outcome uncertain"))?;
    let (url, duplicate) = upload_result(&body)?;
    println!("{}", json!({"url":url.as_str(),"public_upload":true,"is_duplicate":duplicate}));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn token_response() {
        let h = upload_token(&json!({"ok":true,"token":"synthetic-token","expires_in":600})).unwrap();
        assert!(h.is_sensitive());
        assert_eq!(h.to_str().unwrap(), "synthetic-token");
        for v in [json!({"ok":false,"token":"test","expires_in":600}),
            json!({"ok":true,"token":"","expires_in":600}),
            json!({"ok":true,"token":"test","expires_in":0}),
            json!({"ok":true,"token":"test\ninvalid","expires_in":600})] {
            assert!(upload_token(&v).is_err());
        }
    }
    #[test]
    fn duplicate_is_success() {
        let (u, duplicate) = upload_result(&json!({"success":true,"code":"duplicate",
            "data":{"url":"https://pic.sl.al/f/pic/test.png","is_duplicate":true}})).unwrap();
        assert!(duplicate);
        assert_eq!(u.as_str(), "https://pic.sl.al/f/pic/test.png");
    }
    #[test]
    fn ordinary_upload_success() {
        let (_, duplicate) = upload_result(&json!({"success":true,"code":"success",
            "data":{"url":"https://pic.sl.al/f/pic/test.png","is_duplicate":false}})).unwrap();
        assert!(!duplicate);
    }
    #[test]
    fn reject_failed_or_external_response() {
        for url in ["https://example.com/f/test.png", "http://pic.sl.al/f/test.png",
            "https://pic.sl.al:444/f/test.png", "https://pic.sl.al/", "https://user@pic.sl.al/f/test.png"] {
            assert!(upload_result(&json!({"success":true,"data":{"url":url}})).is_err());
        }
        assert!(upload_result(&json!({"success":false,"data":{"url":"https://pic.sl.al/f/test.png"}})).is_err());
        assert!(upload_result(&json!({"success":true})).is_err());
    }
    #[test]
    fn detect_supported_image_signature() {
        assert_eq!(image_mime(b"\x89PNG\r\n\x1a\n").unwrap().0, "image/png");
        assert!(image_mime(b"not an image").is_err());
    }
}
