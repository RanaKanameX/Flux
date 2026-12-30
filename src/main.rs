#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod ffargs;
mod hwaccel;
mod i18n;
mod icons;
mod inspector;
mod jobs;
mod media;
mod options;
mod theme;
mod tools;
mod views;
mod widgets;

use std::path::PathBuf;
use std::sync::Arc;

use gpui::{
    px, size, App, AppContext, Bounds, TaskExt, TitlebarOptions, WindowBackgroundAppearance,
    WindowBounds, WindowDecorations, WindowOptions,
};

fn selftest() {
    use std::path::Path;

    let args: Vec<String> = std::env::args().collect();
    let input = args.get(2).cloned().unwrap_or_default();
    let report = args.get(3).cloned().unwrap_or_else(|| "flux-selftest.txt".into());
    let cache = std::env::var("LOCALAPPDATA")
        .map(|p| PathBuf::from(p).join("Flux"))
        .unwrap_or_else(|_| PathBuf::from("."));

    let mut out = String::new();
    match tools::ensure(&cache) {
        Ok(set) => {
            out.push_str(&format!("ffmpeg: {}\nversion: {}\n", set.ffmpeg.display(), set.version));
            let hw = hwaccel::probe(&set.ffmpeg);
            out.push_str(&format!(
                "hw: available={} best={} schemes=[{}]\n",
                hw.available,
                hw.best,
                hw.schemes
                    .iter()
                    .map(|s| format!("{}:h264={},hevc={}", s.id, s.h264, s.hevc))
                    .collect::<Vec<_>>()
                    .join(" ")
            ));
            for d in &hw.details {
                out.push_str(&format!(
                    "hw probe: {} ok={} crf={} bitrate={} hevc={} reason={}\n",
                    d.id,
                    d.ok,
                    d.crf,
                    d.bitrate,
                    d.hevc,
                    if d.reason.is_empty() { "-" } else { d.reason.as_str() }
                ));
            }
            match media::probe(&set.ffprobe, Path::new(&input)) {
                Ok(entry) => {
                    out.push_str(&format!(
                        "probe: {} kind={} size={}mb dur={} dim={}\n",
                        entry.name, entry.kind, entry.size, entry.dur, entry.dim
                    ));
                    out.push_str(&format!(
                        "input tags: title={:?} artist={:?} album={:?} year={:?} genre={:?}\n",
                        entry.tags.title, entry.tags.artist, entry.tags.album, entry.tags.year, entry.tags.genre
                    ));
                }
                Err(err) => out.push_str(&format!("probe error: {}\n", err)),
            }
            let kind = media::kind_of(Path::new(&input)).unwrap_or("video");
            let mut params = ffargs::Params::default();
            match kind {
                "audio" => {
                    params.format = "mp3".into();
                    params.codec = "mp3".into();
                    params.mode = "cbr".into();
                    params.br = "192".into();
                    params.sr = "44100".into();
                    params.ch = "src".into();
                }
                "image" => {
                    params.format = "jpeg".into();
                    params.codec = "mjpeg".into();
                    params.q = 82.0;
                    params.resize = "src".into();
                    params.resample = "lanczos".into();
                    params.meta = "keep".into();
                }
                _ => {
                    params.format = "mp4".into();
                    params.vcodec = "h264".into();
                    params.rate = "crf".into();
                    params.crf = 26.0;
                    params.preset = "veryfast".into();
                    params.res = "src".into();
                    params.fps = "src".into();
                    params.gop = "src".into();
                    params.pixfmt = "yuv420p".into();
                    params.hw = "off".into();
                    params.acodec = "aac".into();
                    params.abr = "128".into();
                    params.asr = "48000".into();
                    params.ch = "src".into();
                    params.keepmeta = true;
                }
            }
            let target = cache.join(format!("selftest.{}", ffargs::ext_for(&params.format)));
            params.meta_title = "Flux Selftest Title".into();
            params.meta_artist = "Flux".into();
            let mut cmd = std::process::Command::new(&set.ffmpeg);
            cmd.arg("-hide_banner")
                .arg("-loglevel")
                .arg("error")
                .arg("-y")
                .arg("-i")
                .arg(&input)
                .args(ffargs::build(kind, &params))
                .arg(&target);
            tools::hide_window(&mut cmd);
            match cmd.output() {
                Ok(o) if o.status.success() => {
                    out.push_str(&format!(
                        "convert: ok {} bytes={}\n",
                        target.display(),
                        std::fs::metadata(&target).map(|m| m.len()).unwrap_or(0)
                    ));
                    if let Ok(entry) = media::probe(&set.ffprobe, &target) {
                        out.push_str(&format!(
                            "tags: title={:?} artist={:?}\n",
                            entry.tags.title, entry.tags.artist
                        ));
                    }
                }
                Ok(o) => out.push_str(&format!("convert: fail {}\n", String::from_utf8_lossy(&o.stderr))),
                Err(err) => out.push_str(&format!("convert: spawn error {}\n", err)),
            }
        }
        Err(err) => out.push_str(&format!("tools error: {}\n", err)),
    }
    let _ = std::fs::write(&report, out);
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--selftest") {
        selftest();
        return;
    }

    // 内置 FFmpeg 与配置都在 Flux.exe 所在文件夹，各自独立成文件夹且平级
    let cache = dirs::cache_dir()
        .map(|d| d.join("Flux"))
        .unwrap_or_else(|| PathBuf::from("."));
    let data = tools::data_dir(&cache);
    let runtime = data.join("runtime");
    let cfg_path = config::config_path(&data);
    // 升级沿用：先找旧版 runtime\config\settings.json，再找更早的用户配置目录
    let legacy_cfg = dirs::config_dir().map(|d| d.join("Flux").join("settings.json"));
    let prev_cfg = runtime.join("config").join("settings.json");
    let mut cfg = if cfg_path.is_file() {
        config::Config::load(&cfg_path)
    } else if prev_cfg.is_file() {
        config::Config::load(&prev_cfg)
    } else if let Some(old) = legacy_cfg.as_ref().filter(|p| p.is_file()) {
        config::Config::load(old)
    } else {
        config::Config::default()
    };
    // 默认输出目录就是系统的「下载」文件夹本身：不拼接任何子文件夹，
    // 也不在启动时为它新建文件夹（下载位置被重定向时也能正确解析）。
    // 旧版本默认值会在系统文件夹下再套一层 Flux 子文件夹，一并归一掉。
    let home = std::env::var("USERPROFILE").unwrap_or_default();
    let downloads = dirs::download_dir()
        .map(|p| p.to_string_lossy().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if home.is_empty() {
                data.to_string_lossy().to_string()
            } else {
                format!("{}\\Downloads", home)
            }
        });
    let mut legacy = vec![format!("{}\\Flux", downloads.trim_end_matches('\\'))];
    if !home.is_empty() {
        legacy.push(format!("{}\\Videos\\Flux", home));
    }
    let is_legacy = legacy
        .iter()
        .any(|p| p.eq_ignore_ascii_case(cfg.output_dir.trim_end_matches('\\')));
    if cfg.output_dir.is_empty() || is_legacy {
        cfg.output_dir = downloads;
    }
    cfg.save(&cfg_path);
    app::cfg_path_cache::set(cfg_path.clone());

    let (tx, rx) = async_channel::unbounded::<app::UiEvent>();

    gpui_platform::application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1180.), px(760.)), cx);
        let icon = image::load_from_memory(include_bytes!("../icons/icon.png"))
            .ok()
            .map(|img| Arc::new(img.into_rgba8()));
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some("Flux".into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(820.), px(560.))),
            window_decorations: Some(WindowDecorations::Client),
            window_background: WindowBackgroundAppearance::Opaque,
            app_id: Some("flux".to_string()),
            icon,
            ..Default::default()
        };
        let init_cfg = cfg.clone();
        let init_path = cfg_path.clone();
        let init_cache = cache.clone();
        let init_tx = tx.clone();
        let init_rx = rx.clone();
        cx.open_window(options, move |window, cx| {
            let view = cx.new(|cx| {
                app::FluxApp::new(cx, init_cfg, init_path, init_cache, init_tx, init_rx)
            });
            view.update(cx, |app, cx| app.attach_window(window, cx));
            view
        })
        .detach_and_log_err(cx);
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        cx.activate(true);
    });
}
