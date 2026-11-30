# seedance-cli

Native Rust CLI + Zed Agent Skill for MiMouse ModelHub. Early MVP, not a verified production release.

## Install (no Rust or Cargo required)

Download a native installer from [GitHub Releases](https://github.com/NoRegret-L/seedance-cli/releases) (select v0.2.1 or newer; prereleases may not appear under Latest).

| Platform | Installer suffix | Install |
| --- | --- | --- |
| Windows x64 | windows-x64-setup.exe | Double-click; current-user install and PATH registration |
| macOS Apple Silicon | macos-arm64.pkg | Open in macOS Installer |
| macOS Intel | macos-x64.pkg | Open in macOS Installer |
| Debian/Ubuntu x64 | linux-x64.deb | Open in package manager or sudo apt install ./FILE.deb |
| Debian/Ubuntu ARM64 | linux-arm64.deb | Open in package manager or sudo apt install ./FILE.deb |

Verify the installer against SHA256SUMS before running it. Windows and macOS installers are unsigned; there is no publisher certificate or Apple notarization yet. Do not disable system-wide security protections.

Windows installs into your local application directory and registers that exact directory in user PATH. Uninstall from Windows Settings. Linux packages install to /usr/bin and support normal package-manager upgrades/removal (sudo apt remove seedance-cli). macOS installs to /usr/local/bin and records a package receipt (com.noregretl.seedance-cli); macOS has no general PKG uninstall UI. To remove it, inspect the receipt with pkgutil --pkg-info com.noregretl.seedance-cli, then remove only /usr/local/bin/seedance-cli and forget that receipt. Linux packages target glibc 2.35 or newer, not all distributions.

Restart Zed after installation. In your own user terminal:

    seedance-cli --version
    seedance-cli config
    seedance-cli install-skill
    seedance-cli doctor

On Windows, set MODELHUB_API_KEY via a secure user environment configuration instead of the config command (persistent CLI key storage is currently Unix-only). Windows Setup also attempts to install the embedded Skill for the current user without overwriting a customized Skill. On macOS/Linux, initialize the Skill as your own user, not root.

Existing credentials, jobs and user Skills are preserved by installer upgrades/removal. To update an existing customized Skill, inspect or back it up before explicitly using install-skill --force. No installer asks for or sends an API key.

Source installation for developers only: cargo install --git https://github.com/NoRegret-L/seedance-cli.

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
