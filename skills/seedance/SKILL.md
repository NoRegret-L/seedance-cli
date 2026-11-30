---
name: seedance
description: Generate Seedance videos via the native MiMouse ModelHub Rust CLI; preview costs, submit approved jobs, query and download results.
---

# Seedance video generation

Use seedance-cli, not ad hoc HTTP scripts. Run seedance-cli doctor first if configuration is unknown.
Use seedance-cli models to see documented model constraints.
Default to seedance-2.0-mini (500,000 billing tokens/second) for text-only requests unless the user selects another model.
Use seedance-2.0-fast (1,000,000 billing tokens/second) when the user selects Fast or explicitly prioritizes speed and approves its cost. Example: seedance-cli generate --model seedance-2.0-fast --prompt "..." --seconds 5 --size 1280x720.
Do not assume Mini/Fast support reference inputs or ratio; duration and size ranges are not verified. Do not automatically switch models.
Use doubao-seedance-2.5 (2,000,000 billing tokens/second) for documented image/audio references, only with user approval of the model and estimated usage.

1. Compose a prompt with subject, action, camera, lighting and temporal progression.
2. Run seedance-cli generate --prompt "..." with the requested flags, WITHOUT --yes, for a free preview.
3. Show estimated billing tokens and ask for explicit approval before adding --yes.
4. Submit once; preserve request ID and response. Never retry an ambiguous submission.
5. Only query/wait if doctor confirms a verified task schema is configured and the real task ID is known. Use wait --output output/video.mp4 to download when supported.

Do not read or print API keys. Do not upload local files to public hosts automatically. References require public HTTP(S) URLs; ask the user for a suitable URL. Do not fabricate status, task IDs or output files. Do not assume a task has completed just because submission returned HTTP 2xx.
