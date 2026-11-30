use anyhow::{ensure, Context, Result};
#[cfg(not(unix))]
use anyhow::bail;
use clap::{Args, Parser, Subcommand, ValueEnum};
use reqwest::{Client, Url};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{fs, io::Write, path::{Path, PathBuf}, time::{Duration, Instant}};
use uuid::Uuid;
mod image_host;

const BASE: &str = "https://modelhub.mimouse.com/v1";
const SKILL: &str = include_str!("../skills/seedance/SKILL.md");

#[derive(Clone, Copy, ValueEnum, Debug)]
enum Model {
    #[value(name = "seedance-2.0-mini")]
    Mini,
    #[value(name = "seedance-2.0-fast")]
    Fast,
    #[value(name = "doubao-seedance-2.5")]
    V25,
}
impl Model {
    fn id(self) -> &'static str {
        match self { Self::Mini => "seedance-2.0-mini", Self::Fast => "seedance-2.0-fast", Self::V25 => "doubao-seedance-2.5" }
    }
    fn rate(self) -> u64 {
        match self { Self::Mini => 500_000, Self::Fast => 1_000_000, Self::V25 => 2_000_000 }
    }
}

#[derive(Parser)]
#[command(version, about = "MiMouse ModelHub Seedance video generator")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Save API key interactively (Unix); configure verified task schema separately.
    Config,
    /// Inspect local configuration without making a paid request.
    Doctor,
    /// List documented models (not a live inventory).
    Models,
    /// Validate, preview or explicitly submit a video job.
    Generate(Generate),
    /// Inspect an existing request's local journal.
    Job { request_id: Uuid },
    /// Query a task using an explicitly configured API contract.
    Status { task_id: String },
    /// Poll a task using a verified status schema.
    Wait {
        task_id: String,
        #[arg(long, default_value_t = 600)]
        timeout: u64,
        #[arg(long, default_value_t = 5)]
        interval: u64,
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Preview or explicitly publish a local image to pic.sl.al.
    UploadImage {
        file: PathBuf,
        /// Approve public upload to a third-party host.
        #[arg(long)]
        yes: bool,
    },
    /// Download a known HTTPS video URL without sending API credentials.
    Download { url: String, #[arg(short, long)] output: PathBuf },
    /// Install the embedded Agent Skill globally.
    InstallSkill {
        /// Explicitly replace an existing differing Skill.
        #[arg(long)]
        force: bool,
    },
}
#[derive(Args)]
struct Generate {
    #[arg(long, value_enum, default_value = "seedance-2.0-mini")]
    model: Model,
    #[arg(long)]
    prompt: String,
    #[arg(long)]
    seconds: Option<u32>,
    #[arg(long)]
    size: Option<String>,
    #[arg(long)]
    ratio: Option<String>,
    #[arg(long)]
    first_frame: Option<String>,
    #[arg(long)]
    last_frame: Option<String>,
    #[arg(long)]
    reference_audio: Option<String>,
    #[arg(long)]
    audio: Option<bool>,
    #[arg(long)]
    watermark: Option<bool>,
    #[arg(long)]
    negative_prompt: Option<String>,
    #[arg(long)]
    seed: Option<i64>,
    #[arg(long)]
    prompt_extend: Option<bool>,
    /// Explicitly approve a paid submission. Without this, only preview.
    #[arg(long)]
    yes: bool,
}
#[derive(Serialize, Deserialize)]
struct TaskSchema {
    // All values must come from the actual provider documentation.
    status_path: String,
    status_pointer: String,
    success_values: Vec<String>,
    failure_values: Vec<String>,
    pending_values: Vec<String>,
    video_url_pointer: String,
}
fn root() -> Result<PathBuf> {
    Ok(dirs::config_dir().context("No user config directory")?.join("seedance-cli"))
}
fn private_write(path: &Path, data: &[u8], replace: bool) -> Result<()> {
    let parent = path.parent().context("Missing parent")?;
    fs::create_dir_all(parent)?;
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        temp.as_file().set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    temp.write_all(data)?;
    temp.as_file().sync_all()?;
    if replace { temp.persist(path)?; } else { temp.persist_noclobber(path)?; }
    Ok(())
}
fn key() -> Result<String> {
    if let Ok(k) = std::env::var("MODELHUB_API_KEY") {
        ensure!(!k.trim().is_empty(), "Empty MODELHUB_API_KEY");
        return Ok(k.trim().to_owned());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let path = root()?.join("api-key");
        ensure!(fs::symlink_metadata(&path)?.file_type().is_file(), "Key must be a regular file");
        ensure!(fs::metadata(&path)?.permissions().mode() & 0o077 == 0, "Key permissions must be 0600");
        let k = fs::read_to_string(path)?;
        ensure!(!k.trim().is_empty(), "Empty saved key");
        Ok(k.trim().to_owned())
    }
    #[cfg(not(unix))]
    bail!("Set MODELHUB_API_KEY in your environment")
}
fn client() -> Result<Client> {
    Ok(Client::builder().redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(60)).build()?)
}
fn reference_url(s: &str) -> Result<()> {
    let u = Url::parse(s).context("Reference must be a public HTTP(S) URL")?;
    ensure!(matches!(u.scheme(), "http" | "https") && u.host_str().is_some()
        && u.username().is_empty() && u.password().is_none(), "Invalid reference URL");
    let h = u.host_str().unwrap_or_default();
    ensure!(h != "localhost" && !h.ends_with(".localhost") && !h.ends_with(".local"),
        "Local references are not supported");
    if let Ok(ip) = h.trim_matches(['[', ']']).parse::<std::net::IpAddr>() {
        match ip {
            std::net::IpAddr::V4(i) => ensure!(!i.is_private() && !i.is_loopback()
                && !i.is_link_local() && !i.is_unspecified() && !i.is_broadcast()
                && !i.is_multicast(), "Reference must be public"),
            std::net::IpAddr::V6(i) => ensure!(!i.is_loopback() && !i.is_unspecified()
                && !i.is_unique_local() && !i.is_unicast_link_local() && !i.is_multicast(),
                "Reference must be public"),
        }
    }
    Ok(())
}
fn payload(g: &Generate) -> Result<Value> {
    ensure!(!g.prompt.trim().is_empty(), "Prompt cannot be empty");
    let mut v = json!({"model":g.model.id(), "prompt":g.prompt});
    if matches!(g.model, Model::V25) {
        ensure!(g.prompt.chars().count() <= 32_000, "Prompt exceeds 32000 characters");
        ensure!(g.negative_prompt.is_none() && g.seed.is_none() && g.prompt_extend.is_none(),
            "These options are not documented for 2.5");
        let seconds = g.seconds.context("2.5 requires --seconds 5, 10 or 15")?;
        ensure!([5,10,15].contains(&seconds), "2.5 supports only 5/10/15 seconds");
        let size = g.size.as_deref().unwrap_or("1280x720");
        ensure!(matches!(size,"720P" | "1280x720"), "2.5 supports only 720P");
        v["size"] = json!(size);
        ensure!(g.last_frame.is_none() || g.first_frame.is_some(), "Last frame requires first frame");
        if g.first_frame.is_none() {
            let ratio = g.ratio.as_deref().unwrap_or("16:9");
            ensure!(matches!(ratio,"16:9" | "9:16" | "1:1"), "Invalid 2.5 ratio");
            v["ratio"] = json!(ratio);
        } else {
            ensure!(g.ratio.is_none(), "Image determines ratio; omit --ratio");
        }
        let mut refs = Vec::new();
        for (url, kind, role) in [
            (&g.first_frame,"image_url","first_frame"),
            (&g.last_frame,"image_url","last_frame"),
            (&g.reference_audio,"audio_url","reference"),
        ] {
            if let Some(url) = url {
                reference_url(url)?;
                refs.push(json!({"type":kind,"url":url,"role":role}));
            }
        }
        if !refs.is_empty() { v["input_references"] = json!(refs); }
    } else {
        ensure!(g.first_frame.is_none() && g.last_frame.is_none() && g.reference_audio.is_none()
            && g.ratio.is_none(), "Mini/Fast reference/ratio support not verified; use 2.5");
        if let Some(size) = &g.size { v["size"] = json!(size); }
        if let Some(x) = &g.negative_prompt { v["negative_prompt"] = json!(x); }
        if let Some(x) = g.seed { v["seed"] = json!(x); }
        if let Some(x) = g.prompt_extend { v["prompt_extend"] = json!(x); }
    }
    if let Some(x) = g.seconds {
        ensure!(x > 0, "Seconds must be positive");
        v["seconds"] = json!(x.to_string());
    }
    if let Some(x) = g.audio { v["audio"] = json!(x); }
    if let Some(x) = g.watermark { v["watermark"] = json!(x); }
    Ok(v)
}
fn schema() -> Result<TaskSchema> {
    let path = root()?.join("task-schema.json");
    let s: TaskSchema = serde_json::from_slice(&fs::read(&path)
        .context("Task contract not configured. See README; do not guess provider endpoints.")?)?;
    ensure!(s.status_path.starts_with('/') && !s.status_path.starts_with("//")
        && s.status_path.matches("{id}").count() == 1 && !s.status_path.contains(".."),
        "status_path must be relative to /v1 and contain exactly one {{id}}");
    ensure!(!s.success_values.is_empty() && !s.failure_values.is_empty()
        && !s.pending_values.is_empty(), "Status sets cannot be empty");
    for x in &s.success_values {
        ensure!(!s.failure_values.contains(x) && !s.pending_values.contains(x), "Overlapping states");
    }
    for x in &s.failure_values {
        ensure!(!s.pending_values.contains(x), "Overlapping states");
    }
    Ok(s)
}
async fn query(c: &Client, s: &TaskSchema, id: &str) -> Result<Value> {
    ensure!(!id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b)),
        "Unsupported task ID characters");
    let path = s.status_path.replace("{id}", id);
    let r = c.get(format!("{BASE}{path}")).header("x-bf-vk", key()?)
        .send().await?.error_for_status()?;
    Ok(r.json().await?)
}
async fn download(url: &str, output: &Path) -> Result<()> {
    let u = Url::parse(url)?;
    ensure!(u.scheme() == "https" && u.host_str().is_some() && u.username().is_empty()
        && u.password().is_none(), "Download requires an HTTPS URL without userinfo");
    let mut r = client()?.get(u).send().await?.error_for_status()?;
    ensure!(r.status().is_success(), "Download redirects are not followed");
    let mime = r.headers().get(reqwest::header::CONTENT_TYPE)
        .and_then(|x| x.to_str().ok()).unwrap_or("");
    ensure!(mime.starts_with("video/") || mime.starts_with("application/octet-stream"),
        "Response is not a video");
    let parent = output.parent().filter(|x| !x.as_os_str().is_empty()).unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let mut f = tempfile::NamedTempFile::new_in(parent)?;
    while let Some(chunk) = r.chunk().await? { f.write_all(&chunk)?; }
    f.as_file().sync_all()?;
    f.persist_noclobber(output)?;
    println!("{}", output.display());
    Ok(())
}
#[tokio::main]
async fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Config => {
            #[cfg(unix)]
            {
                let k = rpassword::prompt_password("MiMouse API key: ")?;
                ensure!(!k.trim().is_empty(), "Empty key");
                private_write(&root()?.join("api-key"), k.trim().as_bytes(), true)?;
                println!("API key saved with mode 0600.");
            }
            #[cfg(not(unix))]
            bail!("Use MODELHUB_API_KEY environment variable on this platform");
        }
        Command::Doctor => {
            println!("{}", json!({"base_url":BASE,"key_available":key().is_ok(),
                "task_schema_configured":schema().is_ok(),"network_tested":false,
                "image_host":image_host::BASE,"image_host_protocol":"session-token-raw", "image_host_network_tested":false,
                "config_dir":root()?}));
        }
        Command::Models => {
            println!("{}", json!([
                {"id":Model::Mini.id(),"tokens_per_second":Model::Mini.rate()},
                {"id":Model::Fast.id(),"tokens_per_second":Model::Fast.rate()},
                {"id":Model::V25.id(),"tokens_per_second":Model::V25.rate(),
                 "seconds":[5,10,15],"size":["720P","1280x720"],"ratio":["16:9","9:16","1:1"]}
            ]));
        }
        Command::Generate(g) => {
            let body = payload(&g)?;
            let tokens = g.seconds.map(|s| u64::from(s)*g.model.rate());
            if !g.yes {
                println!("{}", serde_json::to_string_pretty(&json!({
                    "dry_run":true,"request":body,"estimated_billing_tokens":tokens
                }))?);
                return Ok(());
            }
            let api_key = key()?;
            let c = client()?;
            let id = Uuid::new_v4();
            let path = root()?.join("jobs").join(format!("{id}.json"));
            let mut record = json!({"request_id":id.to_string(),"state":"submission_unknown","request":body});
            private_write(&path, &serde_json::to_vec_pretty(&record)?, false)?;
            eprintln!("Request ID: {id}; journal: {}",path.display());
            // No automatic retry. A lost response may still correspond to a paid job.
            let r = c.post(format!("{BASE}/videos"))
                .header("x-bf-vk",api_key).header("Idempotency-Key",id.to_string())
                .json(&body).send().await.context("Submission outcome unknown; do not resubmit blindly")?;
            let status = r.status();
            let raw = r.text().await.context("Response lost; do not resubmit blindly")?;
            record["http_status"] = json!(status.as_u16());
            record["response"] = serde_json::from_str(&raw).unwrap_or(Value::String(raw));
            record["state"] = json!(if status.is_success() {"response_received"} else {"submission_unknown"});
            private_write(&path, &serde_json::to_vec_pretty(&record)?, true)?;
            ensure!(status.is_success(), "HTTP {status}; inspect journal before retrying");
            println!("{}",serde_json::to_string_pretty(&record)?);
        }
        Command::Job { request_id } => {
            println!("{}",fs::read_to_string(root()?.join("jobs").join(format!("{request_id}.json")))?);
        }
        Command::Status { task_id } => {
            println!("{}",serde_json::to_string_pretty(&query(&client()?,&schema()?,&task_id).await?)?);
        }
        Command::Wait { task_id, timeout, interval, output } => {
            ensure!(timeout > 0 && interval > 0, "Timeout and interval must be positive");
            let s = schema()?;
            let c = client()?;
            let started = Instant::now();
            loop {
                let remaining = Duration::from_secs(timeout).checked_sub(started.elapsed())
                    .context("Wait timed out; resume with the same task ID")?;
                let v = tokio::time::timeout(remaining, query(&c,&s,&task_id)).await??;
                let state = v.pointer(&s.status_pointer).and_then(Value::as_str)
                    .context("Unknown status response; check task schema")?;
                if s.success_values.iter().any(|x| x == state) {
                    if let Some(out) = output.as_ref() {
                        let url = v.pointer(&s.video_url_pointer).and_then(Value::as_str)
                            .context("Missing documented video URL")?;
                        download(url,out).await?;
                    } else { println!("{}",serde_json::to_string_pretty(&v)?); }
                    break;
                }
                ensure!(!s.failure_values.iter().any(|x| x == state), "Task failed: {state}");
                ensure!(s.pending_values.iter().any(|x| x == state), "Unrecognized task status: {state}");
                eprintln!("Task status: {state}");
                let remaining = Duration::from_secs(timeout).saturating_sub(started.elapsed());
                tokio::time::sleep(Duration::from_secs(interval).min(remaining)).await;
            }
        }
        Command::UploadImage { file, yes } => image_host::run(&file, yes).await?,
        Command::Download { url, output } => download(&url,&output).await?,
        Command::InstallSkill { force } => {
            let p = dirs::home_dir().context("No home directory")?
                .join(".agents/skills/seedance/SKILL.md");
            if p.exists() {
                if fs::read_to_string(&p)? != SKILL {
                    ensure!(force, "Existing Skill differs; inspect before using install-skill --force");
                    private_write(&p, SKILL.as_bytes(), true)?;
                }
            } else { private_write(&p, SKILL.as_bytes(), false)?; }
            println!("{}",p.display());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn args(extra: &[&str]) -> Generate {
        let c = Cli::try_parse_from(["seedance-cli","generate","--prompt","test"]
            .into_iter().chain(extra.iter().copied())).unwrap();
        match c.command { Command::Generate(g) => g, _ => unreachable!() }
    }
    #[test] fn mini_wire_format() {
        let v = payload(&args(&["--seconds","5"])).unwrap();
        assert_eq!(v["model"],"seedance-2.0-mini");
        assert_eq!(v["seconds"],"5");
    }
    #[test] fn fast_wire_format() {
        let g = args(&["--model","seedance-2.0-fast","--seconds","5","--size","1280x720",
            "--audio","true","--negative-prompt","blur","--seed","42","--watermark","false",
            "--prompt-extend","true"]);
        let v = payload(&g).unwrap();
        assert_eq!(v, json!({"model":"seedance-2.0-fast","prompt":"test","seconds":"5",
            "size":"1280x720","audio":true,"negative_prompt":"blur","seed":42,
            "watermark":false,"prompt_extend":true}));
        assert_eq!(u64::from(g.seconds.unwrap()) * g.model.rate(), 5_000_000);
    }
    #[test] fn fast_optional_parameters() {
        let v = payload(&args(&["--model","seedance-2.0-fast"])).unwrap();
        assert_eq!(v, json!({"model":"seedance-2.0-fast","prompt":"test"}));
    }
    #[test] fn fast_rejects_unverified_references_and_ratio() {
        for flags in [
            ["--first-frame","https://example.com/a.png"],
            ["--last-frame","https://example.com/b.png"],
            ["--reference-audio","https://example.com/a.mp3"],
            ["--ratio","16:9"],
            ["--seconds","0"],
        ] {
            assert!(payload(&args(&["--model","seedance-2.0-fast",flags[0],flags[1]])).is_err());
        }
    }
    #[test] fn model_rates_and_default_unchanged() {
        assert_eq!(args(&[]).model.id(), "seedance-2.0-mini");
        assert_eq!(Model::Mini.rate(),500_000);
        assert_eq!(Model::Fast.rate(),1_000_000);
        assert_eq!(Model::V25.rate(),2_000_000);
    }
    #[test] fn v25_invalid_duration() {
        assert!(payload(&args(&["--model","doubao-seedance-2.5","--seconds","3"])).is_err());
    }
    #[test] fn v25_reference() {
        let v = payload(&args(&["--model","doubao-seedance-2.5","--seconds","5",
            "--first-frame","https://example.com/a.png"])).unwrap();
        assert_eq!(v["input_references"][0]["role"],"first_frame");
        assert!(v.get("ratio").is_none());
    }
    #[test] fn mini_rejects_unverified_references() {
        assert!(payload(&args(&["--first-frame","https://example.com/a.png"])).is_err());
    }
    #[test] fn local_reference_rejected() {
        assert!(reference_url("http://127.0.0.1/a.png").is_err());
    }
}
