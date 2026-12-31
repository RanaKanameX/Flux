<p align="center">
  <img src="icons/icon.svg" width="112" height="112" alt="Flux">
</p>

<h1 align="center">Flux</h1>

<p align="center">Windows 本地媒体格式转换工具</p>

<p align="center">
  <img alt="version" src="https://img.shields.io/badge/version-1.3.1-0A6CFF?style=flat-square">&nbsp;
  <img alt="platform" src="https://img.shields.io/badge/platform-Windows%2010%20%2F%2011-0078D4?style=flat-square&logo=windows11&logoColor=white">&nbsp;
  <img alt="rust" src="https://img.shields.io/badge/rust-1.92%2B-000000?style=flat-square&logo=rust&logoColor=white">&nbsp;
  <img alt="gpui" src="https://img.shields.io/badge/gpui-0.3-3D7A52?style=flat-square">&nbsp;
  <img alt="formats" src="https://img.shields.io/badge/formats-97-8957E5?style=flat-square">&nbsp;
  <img alt="license" src="https://img.shields.io/badge/license-MIT-3D7A52?style=flat-square">
</p>

<p align="center"><sub>视频、音频、图片共 97 种输出容器，由内嵌 FFmpeg 在本机完成转换。</sub></p>

---

## 运行

- 系统：Windows 10 1809 及以上 / Windows 11（x64）。界面为 GPUI 0.3 纯 Rust 自绘（GPU 渲染，DirectX / DirectWrite），不依赖 WebView2 或任何系统 Web 运行时
- 解压后双击 `Flux.exe`
- FFmpeg 9.1 与 ffprobe 已嵌入可执行文件，首次启动在 **`Flux.exe` 所在文件夹下新建 `runtime\` 子文件夹**并释放到其中（`…\Flux\runtime\ffmpeg.exe`），两个工具不与 `Flux.exe` 并列，主目录保持整洁。因此把 `Flux.exe` 放在「下载」文件夹双击运行，会在「下载」文件夹里多出一个 `runtime` 文件夹；移动整个文件夹时它也会一起被搬走。若该文件夹不可写（例如安装到 `C:\Program Files\`），会自动回退到 `%LOCALAPPDATA%\com.flux.converter\runtime\`。实际路径可在应用内「设置 → 工具 → FFmpeg 路径」查看；每次启动按文件大小比对，大小未变则不重复写入
- 配置写入 `Flux.exe` 所在文件夹下**与 `runtime\` 平级的 `config\settings.json`**，两个文件夹互不嵌套，各自独立；整个文件夹搬走时配置与工具一起移动。exe 所在目录不可写时（例如 `C:\Program Files\`），两者一起回退到 `%LOCALAPPDATA%\com.flux.converter\`（分别为其中的 `runtime\` 与 `config\`）。旧版本写在 `runtime\config\settings.json` 或 `%APPDATA%\com.flux.converter\settings.json` 的设置会在首次启动时自动沿用，旧文件保留不删除

- 界面顶部是自绘标题栏（Flux 标志 + 主题切换 + 最小化 / 最大化 / 关闭），Windows 原生标题栏已移除；顶栏的空白处按住即可拖动窗口，双击顶栏在最大化与还原之间切换（Windows 上顶栏按原生标题栏区域命中，拖动、双击、按钮均由系统处理；其他平台使用客户端装饰，由程序自行处理拖动与窗口按钮）；设置入口位于侧栏底部

首次启动后的目录结构：

```
<Flux.exe 所在目录>\
├── Flux.exe
├── runtime\
│   ├── ffmpeg.exe
│   └── ffprobe.exe
└── config\
    └── settings.json
```

## 功能

| 类型 | 输出容器 |
| --- | --- |
| 视频（30 种） | MP4 · MKV · WebM · MOV · M4V · AVI · TS · FLV · WMV · OGV · 3GP · 3G2 · VOB · MPG · ASF · M2TS · M2V · M1V · H.264 · HEVC · SWF · NUT · MXF · IVF · F4V · RM · WTV · VCD · SVCD · MJPEG |
| 音频（43 种） | MP3 · FLAC · WAV · M4A · OGG · Opus · AIFF · AC-3 · WMA · MP2 · AMR · DTS · E-AC-3 · TTA · WavPack · Wave64 · AU · OGA · Speex · AAC · MKA · TrueHD · CAF · VOC · ADX · G.722 · G.726 · G.726 LE · aptX · aptX HD · SBC · AMR-WB · MMF · IRCAM · RSO · LOAS/LATM · S/PDIF · PCM(raw) · A-law · µ-law · F32(raw) · S24(raw) · MLP |
| 图片（24 种） | JPEG · PNG · WebP · BMP · TIFF · GIF · TGA · JPEG 2000 · J2K · JPEG-LS · PPM · PGM · PBM · PAM · DPX · PCX · SGI · XBM · RAS · APNG · ICO · FITS · XWD · Lossless JPEG |

共 97 种输出容器，全部经内嵌 FFmpeg 端到端实测。裸流类（H.264 / HEVC / M2V / M1V / IVF / MJPEG / raw PCM 等）不含容器元数据；部分容器有格式自身的规格限制，程序会自动适配：SWF 音轨固定 44.1 kHz、ICO 自动缩放到 256×256 并转为 rgba、G.722 / G.726 / AMR-WB 等使用固定采样率。

- **视频转音频**：视频文件的输出容器下拉里可直接选任何音频格式（带「音频 ·」前缀），选中后只提取音轨（`-vn`），参数面板自动切换为音频编码参数，任务仍留在「视频」板块
- **硬件加速**：启动时用内嵌 FFmpeg 实测 NVIDIA NVENC / Intel QSV / AMD AMF 能否真正编码（CRF 与码率两种模式各测一帧），**检测到可用方案就自动开启**，并按 NVENC > QSV > AMF 的优先级把参数面板的「自动」设为最优方案；**一个都没检测到就自动关闭**，开关置灰且不可开启。开启后随时可在「设置 → 转换 → 硬件加速」关闭（开关位于「并行任务」与「输出目录」之间），关闭状态会被记住，下次启动不再自动开启；关闭后所有转换回退到软件编码。参数面板也可单独指定某个已检测到的方案或「关闭」；全局开关关闭时，面板里的具体方案同样不生效。方案不支持 HEVC 时，HEVC 输出自动回退到软件编码。每个方案都用 CRF 与码率两种速率控制模式各实测一帧，单次探测超时 15 秒；设置页只显示一句固定说明，不展示探测报错；参数面板可手动指定未通过检测的方案（标注「未通过检测」），便于强制使用独显验证
- **默认保持原始**：分辨率、帧率、关键帧间隔、声道、像素格式、采样率、位深、图片尺寸与元数据默认都沿用源文件（下拉中显示为「保持原始」并附带源采样率）；仅当目标容器或编码器不支持原值时才自动降到最接近的合法值。例如源 192 kHz 转 MP3 会降为 48 kHz、转 AAC 降为 96 kHz，源 10 bit 转 MPEG-2 会降为 `yuv420p`；能保持的（如 96 kHz → FLAC、10 bit → H.264）则不改。也可在下拉中手动指定具体值覆盖
- 视频编码：H.264 / HEVC / AV1 / VP9 / ProRes / MPEG-1 / MPEG-2 / MPEG-4 / FLV1 / RealVideo / WMV / Theora / Motion JPEG；支持 CRF 与固定码率、最高 8K、240 fps、10 bit、80 Mbps、关键帧间隔、自动探测的硬件编码（NVENC / QSV / AMF）、反交错、HDR 色调映射、音轨编码与采样率
- 音频编码：libmp3lame / AAC / FLAC / PCM / ALAC / Opus / Vorbis / AC-3 / E-AC-3 / DTS / TrueHD / MLP / WavPack / TTA / Speex / AMR / AMR-WB / MP2 / WMA / aptX / SBC / ADPCM / G.7xx；采样率最高 192 kHz，编码器不支持时自动收敛到合法上限；支持声道与响度标准化
- 图片：质量、无损、长边或百分比缩放（最高 200%）、重采样算法、元数据保留
- 元数据编辑：标题、艺术家、专辑、年份、流派、曲目号、注释
- 侧边栏包含「文件」与「任务」两页，「文件」下新增「图片」「视频」「音频」子级用于按类型筛选：视频 / 音频 / 图片文件统一集中在「文件」页按类型分组显示，转入任务后自动从「文件」页移除；任务页显示进度条与百分比且不再显示拖放区，点击「开始转换」自动跳到任务页；设置页的「返回」按钮优先回到有文件显示的那一页（都没有则回「文件」页）；点击行编辑该文件参数，多选后批量修改
- 界面保持紧凑，默认窗口 1180×760（最小 820×560）
- 并行任务数 1/2/4/6，任务可取消、失败可重试，同名文件可重命名或覆盖
- 默认输出目录为系统「下载」文件夹本身，转换后的文件直接放在其中，不会在「下载」文件夹里新建子文件夹；可在设置里另行指定
- 深浅色主题默认「跟随系统」；顶栏的主题按钮按「跟随系统 → 浅色 → 深色」循环切换，图标与提示文字随当前状态变化，设置页同样提供三态选择；中文与英文界面

## 从源码构建

需要 Rust 1.92 及以上（GPUI 0.3 采用 edition 2024）。界面由 Rust 源码 `src/app.rs`（状态与交互）、`src/views.rs`（文件页 / 任务页 / 设置页）、`src/inspector.rs`（右侧参数面板）与 `src/widgets.rs`（控件）直接绘制，没有前端构建步骤，也没有 `ui/` 静态资源。

1. 把 Windows x64 的 `ffmpeg.exe`、`ffprobe.exe`（当前内置 FFmpeg 9.1）放进 `assets/bin/`。缺失时构建照常进行，程序改为读取 exe 同目录、`runtime\`、`bin\` 或 PATH 中的 FFmpeg。
2. 构建：

```bash
cargo build --release              # Windows 本机
cargo xwin build --release --target x86_64-pc-windows-msvc   # Linux 交叉编译（首次会自动下载 MSVC CRT）
```

产物为 `target/<target>/release/flux.exe`（Windows 本机即 `target/release/flux.exe`）。

依赖只来自 crates.io，可配置国内镜像加速（例如写入 `~/.cargo/config.toml`）：

```toml
[source.crates-io]
replace-with = "rsproxy-sparse"
[source.rsproxy-sparse]
registry = "sparse+https://rsproxy.cn/index/"
```

Linux 上本机构建运行需要 X11 开发库（libxkbcommon、libxcb、libxkbcommon-x11、libfontconfig、libx11）与 GTK3（文件选择对话框，由 `rfd` 提供），并以 `DISPLAY` 指向 X 服务器。

诊断：`flux.exe --selftest <输入文件> <报告文件>` 会释放内置运行时、实测硬件加速方案（`hw:` 一行与每个方案的 `hw probe:` 明细）、探测并转换一个文件，把结果写入报告文件。运行时同样优先释放到 exe 同目录下的 `runtime\`（不可写时回退到 `%LOCALAPPDATA%\Flux\runtime`），测试输出文件写在 `%LOCALAPPDATA%\Flux\`。

## 源码结构

```
src/main.rs       入口：命令行自检、配置与目录决策、GPUI 窗口装配（自绘标题栏 / 窗口图标 / 最小尺寸）
src/app.rs        状态层：文件列表、选择与聚焦、参数批量修改、任务调度与取消重试、设置持久化
src/views.rs      界面布局：自绘顶栏、侧边栏、文件页、任务页、设置页
src/inspector.rs  右侧参数面板：输出 / 视频 / 音频 / 图片 / 元数据分组与开始按钮
src/widgets.rs    控件库：按钮、下拉、滑块、开关、复选框、文本框、分段控件、进度条
src/theme.rs      深浅色配色与字体
src/icons.rs      内嵌 SVG 图标
src/i18n.rs       中文 / 英文文案
src/options.rs    容器与编码器选项表、字段可用性规则
src/jobs.rs       转换任务、ffmpeg 进度解析、取消
src/ffargs.rs     界面参数到 FFmpeg 参数、容器与编码器映射、保持原始与能力降级
src/hwaccel.rs    硬件加速方案探测（含失败原因诊断）、编码器与速率控制/像素格式模板
src/media.rs      ffprobe 元数据与源流属性（采样率、像素格式、声道、采样格式）探测
src/tools.rs      数据目录决策、内置 FFmpeg/ffprobe 释放（exe 同目录 runtime\，与 config\ 平级，不可写时回退）与查找
src/config.rs     设置持久化（exe 同目录 config\settings.json）
icons/            应用图标与 Windows 资源（flux.rc）
```

## 许可

应用代码 MIT。内置的 FFmpeg 9.1 与 ffprobe 为第三方 GPLv3 构建（9.1-essentials_build-www.gyan.dev，含 libx264、libx265、libvo-amrwbenc 等），按其许可分发；GPLv3 条款见 `GPL-3.0.txt`，发行包内同时附有 `FFMPEG-NOTICE.txt`。对应版本源码获取方式：

- FFmpeg 9.1 源码包：https://ffmpeg.org/releases/ffmpeg-9.1.tar.xz
- 构建对应提交：https://github.com/FFmpeg/FFmpeg/commit/74e4393595
- 构建来源：https://www.gyan.dev/ffmpeg/builds/
