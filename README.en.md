# seedance-cli

[简体中文](README.md)

Native Rust CLI + Zed Agent Skill for MiMouse ModelHub. Early MVP, not a verified production release.

## Install (no Rust/Cargo)

Supported distributions: Homebrew (macOS Intel and Apple Silicon), Scoop (Windows x64), and APT local DEB (Ubuntu/Debian x64 and ARM64, glibc >= 2.35). All use precompiled executables. No standalone graphical installers.

### macOS

```sh
brew tap noregret-l/seedance-cli https://github.com/NoRegret-L/seedance-cli.git
brew install noregret-l/seedance-cli/seedance-cli
```

Review the third-party formula if Homebrew requests trust. After tapping, the short command brew install seedance-cli also works if the name is unambiguous.

### Windows

```powershell
scoop bucket add seedance https://github.com/NoRegret-L/seedance-cli.git
scoop install seedance/seedance-cli
```

If migrating from Windows Setup v0.2.1, uninstall that application in Windows Settings first.

### Ubuntu / Debian

Download the matching .deb and SHA256SUMS from [Releases](https://github.com/NoRegret-L/seedance-cli/releases) (choose v0.2.3 or newer; prereleases may not appear under Latest). Verify the downloaded file against SHA256SUMS, then run sudo apt install ./seedance-cli-v0.2.3-linux-x64.deb (replace x64 with arm64 for ARM64 and adjust version to match the download). This is local package installation, not an APT repository.

### Configure Zed

Restart Zed after installation. Run in your user terminal:

    seedance-cli --version
    seedance-cli config
    seedance-cli install-skill
    seedance-cli doctor

Windows: set MODELHUB_API_KEY securely in your user environment instead of the config command (persistent interactive key storage is currently Unix-only). Never put keys in Git, chat or shell history. On macOS/Linux initialize as your own user, not root.

### Update / uninstall

| Platform | Update | Uninstall |
| --- | --- | --- |
| macOS | brew update && brew upgrade seedance-cli | brew uninstall seedance-cli |
| Windows | scoop update; scoop update seedance-cli | scoop uninstall seedance-cli |
| Ubuntu/Debian | download the new DEB and sudo apt install ./FILE.deb | sudo apt remove seedance-cli |

Package-manager removal intentionally preserves API settings, jobs and Skills. Review or back up customized Skills before using seedance-cli install-skill --force. For developers only, source installation is available through Cargo. Older standalone installer releases are historical and unsupported.

## API endpoint (Base URL)

This CLI targets MiMouse ModelHub. All three models use the same endpoint:

| Setting | Value |
| --- | --- |
| Base URL | `https://modelhub.mimouse.com/v1` |
| Video generation | `POST https://modelhub.mimouse.com/v1/videos` |
| Authentication header | `x-bf-vk` |
| API key environment variable | `MODELHUB_API_KEY` |
| Key management | [MiMouse ModelHub](https://modelhub.mimouse.com/) |

The Base URL is built into the CLI; no additional endpoint configuration in Zed or your shell is necessary. Custom Base URLs, a `--base-url` flag and the `OPENAI_BASE_URL` environment variable are not supported in this version. Do not confuse the full `/v1/videos` endpoint with the Base URL. The CLI does not directly use Volcengine Ark or OpenAI authentication protocols.

Run `seedance-cli doctor` to confirm that `base_url` is `https://modelhub.mimouse.com/v1`. This checks local configuration only; it does not submit a paid request or validate remote authentication.

## Supported models

| Model ID | Billing tokens / second | Documented CLI workflows |
| --- | ---: | --- |
| seedance-2.0-mini | 500,000 | Text (default) |
| seedance-2.0-fast | 1,000,000 | Text; faster generation per provider description |
| doubao-seedance-2.5 | 2,000,000 | Text, first/last image frames, reference audio |

Mini/Fast share the documented optional request fields. Exact supported duration/size ranges and reference behavior are not established by their model pages; the CLI passes explicit positive seconds and size through, but blocks unverified references and ratio. No automatic upgrade to a more expensive model.

## Generate

Free preview (no network call):

    seedance-cli generate --prompt "海边日落的延时摄影" --seconds 5 --size 1280x720

Fast preview (5 seconds = estimated 5,000,000 billing tokens):

    seedance-cli generate --model seedance-2.0-fast --prompt "海边日落的延时摄影" --seconds 5 --size 1280x720

Add --yes only after approving paid usage. The response and idempotency key are saved in the user config directory under jobs/. No automatic paid retries.

    seedance-cli generate --model doubao-seedance-2.5 --prompt "缓慢推镜" --seconds 5 --first-frame https://example.com/first.png

2.5 requires 5/10/15 seconds; 720P only; text ratio 16:9, 9:16 or 1:1. Image ratio follows the image. Mini/Fast reference support is unverified and disabled. Reference URLs must be publicly accessible; the CLI performs only basic URL checks, not DNS or supplier accessibility checks.

## Local images and pic.sl.al

Image references are enabled for doubao-seedance-2.5. Preview a local JPEG, PNG or WebP with `seedance-cli upload-image ./first.png`; the command does not contact the network unless explicitly approved with `--yes`. The host advertises a 200 MB limit. Files become public; do not upload private or sensitive material. Metadata is not stripped. Detection checks signatures, not full decoding.

The native host protocol is based on observed browser requests and responses. After explicit approval, `seedance-cli upload-image ./first.png --yes` obtains a fresh session cookie, requests a temporary token at POST /api/upload-token, then posts the raw image bytes to /api/upload. Successful and duplicate responses return data.url. No image-host-schema.json, manually configured token, or browser cookie is required. Session credentials are kept in memory and not printed or persisted.

Live CLI uploads have not yet been verified. If the host refuses requests or requires a browser challenge, manually upload approved images at https://pic.sl.al/ and pass the direct URL to --first-frame or --last-frame. No bypass or automatic retry. The CLI never forwards ModelHub credentials to the image host. Video submission requires separate approval.

## Zed

Run seedance-cli install-skill, then select /seedance in Zed's native Agent. Example: "生成 5 秒海边日落视频，先预览费用". The embedded skill uses the binary rather than HTTP shell commands. To upgrade an existing Skill, inspect or back up any local customizations, then explicitly run `seedance-cli install-skill --force`. Without --force, differing files are preserved.

## Task status and downloading: contract pending

The supplied official model pages document POST /v1/videos, x-bf-vk, Idempotency-Key and the request fields. They do not establish the task query path or response schema. Therefore no guessed polling endpoint is enabled.

Once verified against https://modelhub.mimouse.com/help?doc=api#api-media, create task-schema.json in the config directory shown by doctor. It must contain:

- status_path: documented GET path relative to /v1 with {id} placeholder
- status_pointer: JSON Pointer to the status string
- success_values, failure_values, pending_values: documented arrays of status strings
- video_url_pointer: JSON Pointer to the result HTTPS video URL

Then use:

    seedance-cli status TASK_ID
    seedance-cli wait TASK_ID --output output/video.mp4

Alternatively download a known HTTPS video URL using seedance-cli download URL --output output/video.mp4. Downloads never send the API key, do not follow redirects and never overwrite an existing output.

## Development

    cargo test

Dependencies: clap, reqwest/rustls, serde, tokio, rpassword, dirs, tempfile, uuid, anyhow. These avoid custom argument parsing, TLS, JSON parsing and temporary-file handling. Main remaining risks are API contract mismatch, unavailable references and uncertain submission outcomes. Paid requests have a local pre-submission journal and idempotency header; server idempotency behavior has not been tested. No live request has been made. Polling defaults are operational settings, not model parameters.

Official reference: https://modelhub.mimouse.com/help?doc=api#api-media
