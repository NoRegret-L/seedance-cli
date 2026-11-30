# Seedance CLI

[English](README.en.md)

面向 MiMouse ModelHub 的原生 Rust 视频生成命令行工具，内置 Zed Agent Skill。支持 Seedance 2.0 Mini、2.0 Fast 和 Doubao Seedance 2.5。

> 当前为早期预览版：CLI 编译及部分安装测试已通过，真实付费生成和任务查询协议尚未完成验证。

## 安装（无需 Rust / Cargo）

通过系统包管理器安装预编译二进制，无须本地编译，也不提供独立图形安装器。

| 系统 | 安装方式 | 支持架构 |
| --- | --- | --- |
| macOS | Homebrew | Apple Silicon、Intel |
| Windows | Scoop | x64 |
| Ubuntu / Debian | APT 本地 DEB | x64、ARM64（glibc >= 2.35） |

### macOS

首次添加软件源：

```bash
brew tap noregret-l/seedance-cli https://github.com/NoRegret-L/seedance-cli.git
brew install noregret-l/seedance-cli/seedance-cli
```

添加 Tap 后，如果没有同名软件冲突，也可以使用 `brew install seedance-cli`。如 Homebrew 提示信任第三方 Formula，请先检查其内容。

### Windows

在已安装 Scoop 的普通 PowerShell 中执行：

```powershell
scoop bucket add seedance https://github.com/NoRegret-L/seedance-cli.git
scoop install seedance/seedance-cli
```

如果之前安装过 v0.2.1 Windows Setup，请先通过 Windows 设置卸载旧版本，避免 PATH 冲突。

### Ubuntu / Debian

从 [GitHub Releases](https://github.com/NoRegret-L/seedance-cli/releases) 下载对应架构的 `.deb` 和 `SHA256SUMS`，核对 SHA-256 后安装：

```bash
sudo apt install ./seedance-cli-v0.2.3-linux-x64.deb
```

ARM64 用户将文件名中的 `x64` 替换为 `arm64`，并按实际下载版本调整文件名。当前采用 APT 本地包安装，不是在线 APT 软件源。

**发布状态：** v0.2.3 已通过 Homebrew、Scoop 和 APT 安装测试并发布。预发行版可能不会出现在 Latest 页面。

## API 服务地址（Base URL）

本 CLI 专用于 MiMouse ModelHub，三个模型共用以下服务地址：

| 配置项 | 值 |
| --- | --- |
| Base URL | `https://modelhub.mimouse.com/v1` |
| 视频生成接口 | `POST https://modelhub.mimouse.com/v1/videos` |
| 鉴权请求头 | `x-bf-vk` |
| API Key 环境变量 | `MODELHUB_API_KEY` |
| 密钥管理 | [MiMouse ModelHub](https://modelhub.mimouse.com/) |

Base URL 已内置于 CLI，无需在 Zed 或本地重复配置。当前版本不支持自定义 Base URL、`--base-url` 参数或 `OPENAI_BASE_URL` 环境变量。不要将完整的 `/v1/videos` 接口误作 Base URL；本项目也不直接使用火山引擎 Ark 或 OpenAI 的鉴权协议。

运行以下命令确认当前地址：

```bash
seedance-cli doctor
```

输出中的 `base_url` 应为 `https://modelhub.mimouse.com/v1`。该命令只检查本地配置，不会发送付费请求或验证远程鉴权。

## 快速配置 Zed

安装后重启 Zed，在普通用户终端执行：

```bash
seedance-cli --version
seedance-cli config
seedance-cli install-skill
seedance-cli doctor
```

- macOS / Linux：`config` 隐藏输入 API Key，并保存到权限受限的用户配置文件中。不要以 root 身份初始化。
- Windows：当前尚未实现交互式密钥持久化，请通过安全的用户环境配置设置 `MODELHUB_API_KEY`，代替 `config` 命令；设置后重启 Zed。
- 不要将 API Key 粘贴到聊天框、Git、项目文件或命令历史。
- `doctor` 仅检查本地配置，不会验证真实 API 鉴权。

在 Zed 原生 Agent 中选择 `/seedance`，例如输入：

> 生成一段 5 秒海边日落视频，先优化提示词并预览计费 Token。

内置 Skill 调用专用 CLI，不临时编写 HTTP 脚本。

## 支持的模型

| Model ID | 每秒计费 Token | 已实现的工作流 |
| --- | ---: | --- |
| `seedance-2.0-mini` | 500,000 | 文生视频（默认） |
| `seedance-2.0-fast` | 1,000,000 | 文生视频，服务商描述为更快生成 |
| `doubao-seedance-2.5` | 2,000,000 | 文生视频、首尾帧、音频参考 |

Mini 和 Fast 共享已公开的可选请求字段，包括 `seconds`、`size`、`audio`、`negative_prompt`、`seed`、`watermark` 和 `prompt_extend`。具体时长、尺寸范围和参考素材协议尚未确认，CLI 仅将显式指定的正整数时长和尺寸传递给服务商，不开放未经验证的参考素材及画幅参数。

2.5 支持 5 / 10 / 15 秒、720P（`720P` 或 `1280x720`），文生视频画幅为 16:9、9:16、1:1，图生视频由图片决定画幅。支持首帧、尾帧和音频 URL，不支持视频参考、编辑或延长。

不会自动切换到更昂贵的模型。

## 视频生成

### Mini：免费预览

```bash
seedance-cli generate --prompt "海边日落的延时摄影" --seconds 5 --size 1280x720
```

### Fast：快速生成

```bash
seedance-cli generate --model seedance-2.0-fast --prompt "海边日落的延时摄影" --seconds 5 --size 1280x720
```

5 秒预计计费 5,000,000 Token。

### 2.5：图片参考

```bash
seedance-cli generate --model doubao-seedance-2.5 --prompt "缓慢推镜" --seconds 5 --first-frame https://example.com/first.png
```

请替换为供应商可直接访问的真实公开 HTTP(S) 图片 URL。CLI 仅执行基本 URL 校验，不进行 DNS 或供应商访问能力验证；不会自动上传本地文件。

以上命令默认仅输出请求预览和预计计费 Token，不发起网络请求。确认付费后追加 `--yes` 才会提交生成任务。实际费用以服务商结算为准。

每次提交使用独立的 `Idempotency-Key`，请求和响应保存在用户配置目录的 `jobs/` 中。请求结果不明确时禁止盲目重复提交；服务端幂等行为尚未实测。

### 本地图片与图床（pic.sl.al）

图片参考目前仅用于 `doubao-seedance-2.5`。图床是独立第三方公共文件服务：[pic.sl.al](https://pic.sl.al/)，链接可能被其他人访问或索引，切勿上传隐私、证件、商业机密或其他敏感素材；原图可能含 EXIF 等元数据，本 CLI 不进行清理。

```bash
seedance-cli upload-image ./first.png
```

默认只检查文件及预览公开上传，不联网。支持 JPEG、PNG、WebP，单文件不超过 200 MB；格式仅做文件签名检查，并非完整图像解码。文件内容仅在显式 `--yes` 后才会发送，不携带 ModelHub 密钥。

确认允许公开上传后：

```bash
seedance-cli upload-image ./first.png --yes
```

CLI 自动请求首页获取会话 Cookie，调用 `POST /api/upload-token` 获取临时 Token，然后通过 `POST /api/upload` 发送原始图片二进制（不是 multipart）。成功或重复文件响应均从 `data.url` 提取公开直链。会话及 Token 仅在内存中使用，不保存或打印，不需要 `image-host-schema.json` 或手动配置图床密钥。

**验证状态：** 请求和响应结构已由实际浏览器抓包确认；CLI 真实联网上传尚未验证。若网站拒绝请求、需要浏览器会话或挑战，不尝试绕过，改用网页上传。

如自动上传失败，请打开 [图床网页](https://pic.sl.al/)，手动上传授权公开的图片，复制 URL 并传入：

```bash
seedance-cli generate --model doubao-seedance-2.5 --prompt "缓慢推镜" --seconds 5 --first-frame "PUBLIC_IMAGE_URL"
```

该命令仍然默认预览，视频付费提交需要单独确认。首尾帧可以分别上传后使用 `--first-frame` 和 `--last-frame`。

## CLI 命令

| 命令 | 用途 |
| --- | --- |
| `config` | 交互式配置 API Key（macOS / Linux） |
| `doctor` | 检查本地配置 |
| `models` | 查看已知模型及计费规格 |
| `generate` | 参数校验、免费预览、显式付费提交 |
| `job REQUEST_ID` | 查看本地任务记录 |
| `status TASK_ID` | 查询远程任务（需要已验证的任务协议配置） |
| `wait TASK_ID` | 轮询任务（同上） |
| `upload-image FILE` | 本地图片预览及显式公开上传（自动会话与 Token） |
| `download URL --output FILE` | 下载已知 HTTPS 视频地址 |
| `install-skill` | 安装全局 Zed Skill |

可通过 `seedance-cli --help` 和 `seedance-cli generate --help` 查看完整参数。

## 任务查询及下载（协议待确认）

已知官方提交接口为 `POST /v1/videos`，使用 `x-bf-vk` 鉴权以及 `Idempotency-Key`。当前模型文档未确认任务查询路径及响应结构，因此默认不启用猜测的轮询接口。

核对[完整媒体 API 文档](https://modelhub.mimouse.com/help?doc=api#api-media)后，在 `doctor` 显示的配置目录创建 `task-schema.json`，包含以下真实字段：

- `status_path`：相对于 `/v1` 的 GET 路径，包含 `{id}` 占位符。
- `status_pointer`：指向任务状态字符串的 JSON Pointer。
- `success_values`、`failure_values`、`pending_values`：服务商明确规定的状态值数组。
- `video_url_pointer`：指向结果 HTTPS 视频地址的 JSON Pointer。

配置完成并获得真实任务 ID 后执行：

```bash
seedance-cli status TASK_ID
seedance-cli wait TASK_ID --output output/video.mp4
```

如果已经获得真实的视频 HTTPS 地址，也可直接下载：

```bash
seedance-cli download URL --output output/video.mp4
```

下载不携带 API Key，不跟随重定向，不覆盖已有文件。

## 更新与卸载

| 平台 | 更新 | 卸载 |
| --- | --- | --- |
| macOS | `brew update && brew upgrade seedance-cli` | `brew uninstall seedance-cli` |
| Windows | 先执行 `scoop update`，再执行 `scoop update seedance-cli` | `scoop uninstall seedance-cli` |
| Ubuntu / Debian | 下载新版 DEB 后执行 `sudo apt install ./FILE.deb` | `sudo apt remove seedance-cli` |

包管理器升级或卸载会保留用户 API 配置、任务记录及 Skill。更新 Skill 前请检查或备份自定义内容，再显式运行：

```bash
seedance-cli install-skill --force
```

历史独立安装器不再维护。

## 开发与验证

仅开发者需要 Rust / Cargo：

```bash
cargo test
cargo build --release
```

项目复用 clap、reqwest/rustls、serde、tokio、rpassword、dirs、tempfile、uuid 和 anyhow，避免重复实现参数解析、HTTPS、JSON 和临时文件管理。

当前主要风险为接口协议不匹配、参考素材不可访问和提交结果不明确。轮询间隔、超时属于操作配置，不是模型超参数。真实付费出片及完整任务生命周期仍待验证。

官方模型文档：[Mini](https://modelhub.mimouse.com/models/seedance-2.0-mini) · [Fast](https://modelhub.mimouse.com/models/seedance-2.0-fast) · [2.5](https://modelhub.mimouse.com/models/doubao-seedance-2.5) · [媒体 API](https://modelhub.mimouse.com/help?doc=api#api-media)
