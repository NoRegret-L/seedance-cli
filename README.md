# seedance-cli

Native Rust CLI + Zed Agent Skill for MiMouse ModelHub. Early MVP, not a verified production release.

## Install

Requires Rust/Cargo.

    cargo install --git https://github.com/NoRegret-L/seedance-cli
    seedance-cli config
    seedance-cli install-skill
    seedance-cli doctor

On Windows supply MODELHUB_API_KEY through a secure environment configuration; persistent key storage is currently Unix-only. The environment variable overrides the saved key. Never put secrets in shell history or Git.

## Generate

Free preview (no network call):

    seedance-cli generate --prompt "海边日落的延时摄影" --seconds 5 --size 1280x720

Add --yes only after approving paid usage. The response and idempotency key are saved in the user config directory under jobs/. No automatic paid retries.

    seedance-cli generate --model doubao-seedance-2.5 --prompt "缓慢推镜" --seconds 5 --first-frame https://example.com/first.png

2.5 requires 5/10/15 seconds; 720P only; text ratio 16:9, 9:16 or 1:1. Image ratio follows the image. Mini reference support is unverified and disabled. Reference URLs must be publicly accessible; the CLI performs only basic URL checks, not DNS or supplier accessibility checks.

## Zed

Run seedance-cli install-skill, then select /seedance in Zed's native Agent. Example: "生成 5 秒海边日落视频，先预览费用". The embedded skill uses the binary rather than HTTP shell commands.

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
