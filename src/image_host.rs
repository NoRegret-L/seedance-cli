//! Explicit, opt-in public image uploads. Never forwards ModelHub credentials.
//! The provider contract is not shipped until verified.
use anyhow::{ensure, Context, Result};
use reqwest::{multipart, Client, Url};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{fs, io::Read, path::Path, time::Duration};

pub const BASE: &str = "https://pic.sl.al";
const MAX_BYTES: u64 = 200_000_000; // provider advertises a 200 MB file limit

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Contract {
    upload_path: String,
    file_field: String,
    url_pointer: String,
}

impl Contract {
    fn endpoint(&self) -> Result<Url> {
        ensure!(self.upload_path.starts_with('/') && !self.upload_path.starts_with("//")
            && !self.upload_path.contains("..")
            && self.upload_path.bytes().all(|b| b.is_ascii_alphanumeric() || b"/-._".contains(&b)),
            "Upload path must be an absolute path on pic.sl.al without query or traversal");
        ensure!(!self.file_field.is_empty()
            && self.file_field.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-" .contains(&b)),
            "Invalid multipart file field");
        ensure!(self.url_pointer.starts_with('/'), "url_pointer must be a nonempty JSON Pointer");
        Ok(Url::parse(&format!("{BASE}{}", self.upload_path))?)
    }
}

fn contract(root: &Path) -> Result<Contract> {
    let c: Contract = serde_json::from_slice(&fs::read(root.join("image-host-schema.json"))
        .context("pic.sl.al upload API is not configured/verified. Use https://pic.sl.al/ in your browser and pass its public URL to --first-frame or --last-frame.")?)?;
    c.endpoint()?;
    Ok(c)
}

pub fn configured(root: &Path) -> bool {
    contract(root).is_ok()
}

fn image_mime(bytes: &[u8]) -> Result<(&'static str, &'static str)> {
    let k = infer::get(bytes).context("Unrecognized image signature")?;
    match k.mime_type() {
        "image/jpeg" => Ok(("image/jpeg", "jpg")),
        "image/png" => Ok(("image/png", "png")),
        "image/webp" => Ok(("image/webp", "webp")),
        _ => anyhow::bail!("Only JPEG, PNG and WebP images are enabled for upload"),
    }
}

fn direct_url(c: &Contract, response: &Value) -> Result<Url> {
    let value = response.pointer(&c.url_pointer).and_then(Value::as_str)
        .context("Upload response does not contain the configured URL")?;
    let u = Url::parse(value).context("Expected an absolute image URL")?;
    ensure!(u.scheme() == "https" && u.host_str() == Some("pic.sl.al")
        && u.port_or_known_default() == Some(443) && u.username().is_empty()
        && u.password().is_none() && u.fragment().is_none() && u.path() != "/",
        "Expected a direct HTTPS link on pic.sl.al");
    Ok(u)
}

pub async fn run(root: &Path, path: &Path, yes: bool) -> Result<()> {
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
            "image_host": BASE, "image_host_configured": configured(root),
            "public_upload": true, "network_called": false
        }))?);
        return Ok(());
    }

    // Reject missing/unverified configuration before sending bytes.
    let c = contract(root)?;
    let endpoint = c.endpoint()?;
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    ensure!(!bytes.is_empty() && bytes.len() as u64 <= MAX_BYTES, "Image exceeds host limit");
    let (mime, ext) = image_mime(&bytes)?;
    // Do not disclose the original filename or local filesystem path.
    let part = multipart::Part::bytes(bytes).file_name(format!("image.{ext}")).mime_str(mime)?;
    let form = multipart::Form::new().part(c.file_field.clone(), part);
    let client = Client::builder().redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(180)).build()?;
    // Separate client; no x-bf-vk, API key, cookie or automatic retries.
    let response = client.post(endpoint).multipart(form).send().await
        .context("Upload outcome uncertain; do not retry automatically")?;
    ensure!(response.status().is_success(), "Image host HTTP {}; no automatic retry", response.status());
    let body: Value = response.json().await.context("Image host response is not the configured JSON contract")?;
    let url = direct_url(&c, &body)?;
    println!("{}", json!({"url":url.as_str(),"public_upload":true}));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn config() -> Contract {
        // Synthetic test fixtures, not claims about the actual provider API.
        Contract { upload_path: "/test-upload".into(), file_field: "file".into(),
            url_pointer: "/data/url".into() }
    }
    #[test]
    fn reject_external_endpoint() {
        let mut c = config();
        for path in ["//example.com/upload", "/../upload", "https://example.com", "/upload?x=1"] {
            c.upload_path = path.into();
            assert!(c.endpoint().is_err());
        }
    }
    #[test]
    fn enforce_direct_url_origin() {
        let c = config();
        assert!(direct_url(&c, &json!({"data":{"url":"https://pic.sl.al/test.png"}})).is_ok());
        assert!(direct_url(&c, &json!({"data":{"url":"https://example.com/test.png"}})).is_err());
        assert!(direct_url(&c, &json!({"data":{"url":"http://pic.sl.al/test.png"}})).is_err());
    }
    #[test]
    fn detect_supported_image_signature() {
        assert_eq!(image_mime(b"\x89PNG\r\n\x1a\n").unwrap().0, "image/png");
        assert!(image_mime(b"not an image").is_err());
    }
    #[test]
    fn missing_contract_disables_upload() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!configured(dir.path()));
    }
}
