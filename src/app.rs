//! 应用状态与交互逻辑（对应原 ui/index.html 中的 state 与事件处理）。

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use async_channel::{Receiver, Sender};
use gpui::{
    Bounds, Context, FocusHandle, FontWeight, KeyDownEvent, MouseDownEvent, Pixels,
    ScrollHandle, Subscription, Window, WindowAppearance, font, point, px,
};

use crate::config::Config;
use crate::ffargs::Params;
use crate::hwaccel::{self, HwInfo, Scheme};
use crate::i18n;
use crate::jobs::{self, JobEvent};
use crate::media;
use crate::options::{self, Val};
use crate::theme::{self, Palette};
use crate::tools::{self, Tools};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Queue,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    All,
    Image,
    Video,
    Audio,
    Task,
}

impl Filter {
    pub fn kind(self) -> Option<&'static str> {
        match self {
            Filter::Image => Some("image"),
            Filter::Video => Some("video"),
            Filter::Audio => Some("audio"),
            _ => None,
        }
    }
}

#[derive(Clone)]
pub struct FileItem {
    pub id: String,
    pub path: String,
    pub name: String,
    pub kind: String,
    pub ext: String,
    pub size: f64,
    pub dur: f64,
    pub dim: String,
    pub src_sr: String,
    pub src_pix_fmt: String,
    pub src_sample_fmt: String,
    pub src_channels: u32,
    pub tags: media::Tags,
    pub p: Params,
    pub status: String,
    pub progress: f64,
    pub stage: String,
    pub err: String,
    pub out: String,
    pub out_path: String,
    pub selected: bool,
}

#[derive(Clone)]
pub struct InputState {
    pub kind: String,
    pub key: String,
    pub text: String,
    /// UTF-8 字节位置
    pub cursor: usize,
    pub anchor: usize,
}

impl InputState {
    fn selection(&self) -> (usize, usize) {
        let a = self.anchor.min(self.text.len());
        let b = self.cursor.min(self.text.len());
        if a <= b { (a, b) } else { (b, a) }
    }
}

#[derive(Clone)]
pub struct Dropdown {
    pub kind: String,
    pub key: String,
}

pub struct Defs {
    pub video: Params,
    pub audio: Params,
    pub image: Params,
}

impl Defs {
    fn new() -> Self {
        Self {
            video: options::defaults("video"),
            audio: options::defaults("audio"),
            image: options::defaults("image"),
        }
    }

    pub fn get(&self, kind: &str) -> &Params {
        match kind {
            "video" => &self.video,
            "audio" => &self.audio,
            _ => &self.image,
        }
    }

    pub fn get_mut(&mut self, kind: &str) -> &mut Params {
        match kind {
            "video" => &mut self.video,
            "audio" => &mut self.audio,
            _ => &mut self.image,
        }
    }
}

pub enum UiEvent {
    Job(JobEvent),
    Hw(HwInfo),
    Tools(Result<Tools, String>),
    Picked(Vec<media::Entry>),
    PickedDir(String),
}

pub struct FluxApp {
    pub page: Page,
    pub filter: Filter,
    pub last_filter: Filter,
    pub focus: Option<String>,
    pub lang: String,
    pub theme: String,
    pub naming: String,
    pub conflict: String,
    pub parallel: u32,
    pub hw_accel: bool,
    pub hw_manual: bool,
    pub hw_info: Option<HwInfo>,
    pub open_after: bool,
    pub dir: String,
    pub files: Vec<FileItem>,
    pub defs: Defs,
    pub version: String,
    pub ffmpeg: String,
    pub ffmpeg_path: String,
    pub tools: Option<Tools>,
    pub tools_ready: bool,
    pub waiting_tools: bool,
    pub rt: tokio::runtime::Runtime,
    pub tx: Sender<UiEvent>,
    pub cancels: HashMap<String, tokio::sync::watch::Sender<bool>>,
    pub seq: u64,
    pub input: Option<InputState>,
    pub dropdown: Option<Dropdown>,
    pub slider_drag: Option<(String, String)>,
    pub bounds_map: Rc<RefCell<HashMap<String, Bounds<Pixels>>>>,
    pub scroll_queue: ScrollHandle,
    pub scroll_insp: ScrollHandle,
    pub scroll_settings: ScrollHandle,
    pub scroll_dropdown: ScrollHandle,
    pub root_focus: FocusHandle,
    pub subs: Vec<Subscription>,
    pub system_dark: bool,
    pub maximized: bool,
}

pub const STAGES_VIDEO: &[(f64, &str)] = &[
    (0.0, "stage.probe"),
    (9.0, "stage.decode"),
    (24.0, "stage.encode"),
    (90.0, "stage.mux"),
];
pub const STAGES_AUDIO: &[(f64, &str)] = &[
    (0.0, "stage.decode"),
    (16.0, "stage.encode"),
    (90.0, "stage.write"),
];
pub const STAGES_IMAGE: &[(f64, &str)] = &[
    (0.0, "stage.decode"),
    (18.0, "stage.encode"),
    (92.0, "stage.write"),
];

pub fn eff_kind(f: &FileItem) -> &str {
    if f.kind == "video" && options::is_audio_out(&f.p.format) {
        "audio"
    } else {
        &f.kind
    }
}

pub fn tc(sec: f64) -> String {
    let sec = if sec.is_finite() && sec > 0.0 { sec } else { 0.0 };
    let m = (sec / 60.0).floor() as i64;
    let s = (sec % 60.0).floor() as i64;
    format!("{:02}:{:02}", m, s)
}

pub fn size_label(mb: f64) -> String {
    if mb >= 1024.0 {
        format!("{:.2} GB", mb / 1024.0)
    } else {
        format!("{:.1} MB", mb)
    }
}

pub fn total_size(list: &[&FileItem]) -> String {
    let sum: f64 = list.iter().map(|f| f.size).sum();
    size_label(sum)
}

pub fn codec_short(code: &str) -> String {
    match code {
        "h264" => "H.264".into(),
        "hevc" => "HEVC".into(),
        "av1" => "AV1".into(),
        "vp9" => "VP9".into(),
        "prores" => "ProRes".into(),
        "vorbis" => "Vorbis".into(),
        "pcm" => "PCM".into(),
        "alac" => "ALAC".into(),
        other => other.to_uppercase(),
    }
}

impl FluxApp {
    pub fn new(
        cx: &mut Context<Self>,
        cfg: Config,
        _cfg_path: PathBuf,
        cache: PathBuf,
        tx: Sender<UiEvent>,
        rx: Receiver<UiEvent>,
    ) -> Self {
        let lang = if cfg.lang == "en" { "en" } else { "zh" }.to_string();
        let theme = match cfg.theme.as_str() {
            "light" | "dark" | "system" => cfg.theme.clone(),
            _ => "system".to_string(),
        };
        let naming = if cfg.naming == "suffix" { "suffix" } else { "keep" }.to_string();
        let conflict = match cfg.conflict.as_str() {
            "overwrite" | "skip" | "rename" => cfg.conflict.clone(),
            _ => "rename".to_string(),
        };
        let parallel = if cfg.parallel == 0 { 2 } else { cfg.parallel };
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("tokio runtime");

        let root_focus = cx.focus_handle();
        let bounds_map = Rc::new(RefCell::new(HashMap::new()));

        // 事件循环：后台线程与 tokio 任务通过 channel 回到界面线程
        let ev_rx = rx.clone();
        cx.spawn(async move |this, cx| {
            while let Ok(ev) = ev_rx.recv().await {
                let ok = this.update(cx, |app, cx| {
                    app.on_event(ev, cx);
                    cx.notify();
                });
                if ok.is_err() {
                    break;
                }
            }
        })
        .detach();

        // 首次启动解包内置 FFmpeg 并探测硬件编码能力
        {
            let tx = tx.clone();
            let cache = cache.clone();
            std::thread::spawn(move || match tools::ensure(&cache) {
                Ok(set) => {
                    let info = hwaccel::probe(&set.ffmpeg);
                    let _ = tx.try_send(UiEvent::Tools(Ok(set)));
                    let _ = tx.try_send(UiEvent::Hw(info));
                }
                Err(err) => {
                    let _ = tx.try_send(UiEvent::Tools(Err(err)));
                }
            });
        }

        Self {
            page: Page::Queue,
            filter: Filter::All,
            last_filter: Filter::All,
            focus: None,
            lang,
            theme,
            naming,
            conflict,
            parallel,
            hw_accel: cfg.hw_accel,
            hw_manual: cfg.hw_manual,
            hw_info: None,
            open_after: cfg.open_after,
            dir: cfg.output_dir.clone(),
            files: Vec::new(),
            defs: Defs::new(),
            version: "1.3.1".to_string(),
            ffmpeg: String::new(),
            ffmpeg_path: String::new(),
            tools: None,
            tools_ready: false,
            waiting_tools: false,
            rt,
            tx,
            cancels: HashMap::new(),
            seq: 0,
            input: None,
            dropdown: None,
            slider_drag: None,
            bounds_map,
            scroll_queue: ScrollHandle::new(),
            scroll_insp: ScrollHandle::new(),
            scroll_settings: ScrollHandle::new(),
            scroll_dropdown: ScrollHandle::new(),
            root_focus,
            subs: Vec::new(),
            system_dark: false,
            maximized: false,
        }
    }

    pub fn attach_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.system_dark = matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        self.maximized = window.is_maximized();
        self.subs
            .push(cx.observe_window_bounds(window, |this, window, cx| {
                let m = window.is_maximized();
                if this.maximized != m {
                    this.maximized = m;
                    cx.notify();
                }
            }));
        self.subs
            .push(cx.observe_window_appearance(window, |this, window, cx| {
                let dark = matches!(
                    window.appearance(),
                    WindowAppearance::Dark | WindowAppearance::VibrantDark
                );
                if this.system_dark != dark {
                    this.system_dark = dark;
                    cx.notify();
                }
            }));
        window.focus(&self.root_focus, cx);
    }

    pub fn dark(&self) -> bool {
        self.theme == "dark" || (self.theme == "system" && self.system_dark)
    }

    pub fn palette(&self) -> Palette {
        theme::palette(self.dark())
    }

    pub fn t(&self, key: &str) -> String {
        i18n::t(&self.lang, key)
    }

    pub fn tv(&self, key: &str, vars: &[(&str, &str)]) -> String {
        i18n::tv(&self.lang, key, vars)
    }

    pub fn loc(&self, s: &str) -> String {
        i18n::loc(&self.lang, s)
    }

    pub fn persist(&self, cfg_path: &Path) {
        let cfg = Config {
            output_dir: self.dir.clone(),
            parallel: self.parallel,
            naming: self.naming.clone(),
            conflict: self.conflict.clone(),
            open_after: self.open_after,
            hw_accel: self.hw_accel,
            hw_manual: self.hw_manual,
            lang: self.lang.clone(),
            theme: self.theme.clone(),
        };
        cfg.save(cfg_path);
    }

    // ------------------------------------------------------------ selection

    pub fn selected_files(&self) -> Vec<&FileItem> {
        self.files.iter().filter(|f| f.selected).collect()
    }

    pub fn scope(&self) -> Vec<&FileItem> {
        let sel = self.selected_files();
        if !sel.is_empty() {
            return sel;
        }
        if self.filter == Filter::Task {
            return Vec::new();
        }
        let kind = self.filter.kind();
        self.files
            .iter()
            .filter(|f| f.status == "queued" && kind.map_or(true, |k| f.kind == k))
            .collect()
    }

    pub fn focus_file(&self) -> Option<&FileItem> {
        let id = self.focus.as_ref()?;
        self.files.iter().find(|f| &f.id == id)
    }

    pub fn targets(&self) -> Vec<&FileItem> {
        if self.files.is_empty() {
            return Vec::new();
        }
        let sel = self.selected_files();
        if sel.len() > 1 {
            return sel;
        }
        if let Some(f) = self.focus_file() {
            return vec![f];
        }
        self.scope()
    }

    pub fn kinds_of(&self, list: &[&FileItem]) -> Vec<&'static str> {
        let mut order = Vec::new();
        for k in ["video", "audio", "image"] {
            if list.iter().any(|f| f.kind == k) {
                order.push(k);
            }
        }
        order
    }

    pub fn queued_count(&self) -> usize {
        self.files.iter().filter(|f| f.status == "queued").count()
    }

    pub fn task_count(&self) -> usize {
        self.files.iter().filter(|f| f.status != "queued").count()
    }

    pub fn busy_count(&self) -> usize {
        self.files.iter().filter(|f| f.status == "converting").count()
    }

    pub fn kind_count(&self, kind: &str) -> usize {
        self.files
            .iter()
            .filter(|f| f.kind == kind && f.status == "queued")
            .count()
    }

    pub fn preparing(&self) -> bool {
        !self.tools_ready || (self.tools.is_some() && self.hw_info.is_none())
    }

    pub fn pv(&self, kind: &str, key: &str) -> Val {
        let list: Vec<&FileItem> = self.targets().into_iter().filter(|f| f.kind == kind).collect();
        if let Some(f) = list.first() {
            return options::get(&f.p, key);
        }
        options::get(self.defs.get(kind), key)
    }

    pub fn write_p(&mut self, kind: &str, key: &str, val: Val) {
        options::set(self.defs.get_mut(kind), key, val.clone());
        let ids: Vec<String> = self
            .targets()
            .into_iter()
            .filter(|f| f.kind == kind)
            .map(|f| f.id.clone())
            .collect();
        for id in ids {
            if let Some(f) = self.files.iter_mut().find(|f| f.id == id) {
                options::set(&mut f.p, key, val.clone());
                let k = f.kind.clone();
                options::normalize(&k, &mut f.p);
            }
        }
    }

    // ------------------------------------------------------------ hw helpers

    pub fn hw_schemes(&self) -> &[Scheme] {
        self.hw_info
            .as_ref()
            .map(|i| i.schemes.as_slice())
            .unwrap_or(&[])
    }

    pub fn hw_scheme(&self, id: &str) -> Option<&Scheme> {
        self.hw_schemes().iter().find(|s| s.id == id)
    }

    pub fn hw_name(&self, id: &str) -> String {
        if let Some(s) = self.hw_scheme(id) {
            return s.label.clone();
        }
        if options::HW_IDS.contains(&id) {
            return self.t(&format!("hw.{}", id));
        }
        id.to_string()
    }

    pub fn hw_usable(&self) -> bool {
        self.hw_info
            .as_ref()
            .map(|i| i.available && !i.schemes.is_empty())
            .unwrap_or(false)
    }

    pub fn hw_list_text(&self) -> String {
        self.hw_schemes()
            .iter()
            .map(|s| s.label.clone())
            .collect::<Vec<_>>()
            .join(" / ")
    }

    pub fn hw_sub_text(&self) -> String {
        if self.hw_info.is_none() {
            self.t("set.hw.busy")
        } else {
            self.t("set.hw.simple")
        }
    }

    pub fn hw_hint_text(&self) -> String {
        if self.hw_info.is_none() {
            return self.t("set.hw.busy");
        }
        if !self.hw_usable() {
            return self.t("set.hw.none");
        }
        if self.hw_accel {
            let best = self.hw_name(&self.hw_info.as_ref().map(|i| i.best.clone()).unwrap_or_default());
            self.tv("hw.hint.on", &[("best", &best)])
        } else {
            self.t("hw.hint.off")
        }
    }

    pub fn resolve_hw(&self, p: &Params) -> String {
        if !self.hw_accel {
            return "off".into();
        }
        if !p.hw.is_empty()
            && p.hw != "auto"
            && p.hw != "off"
            && options::HW_IDS.contains(&p.hw.as_str())
        {
            if p.vcodec == "hevc" {
                if let Some(picked) = self.hw_scheme(&p.hw) {
                    if !picked.hevc {
                        return "off".into();
                    }
                }
            }
            return p.hw.clone();
        }
        if !self.hw_usable() {
            return "off".into();
        }
        let info = match self.hw_info.as_ref() {
            Some(i) => i,
            None => return "off".into(),
        };
        let want = if p.hw == "auto" {
            info.best.clone()
        } else {
            p.hw.clone()
        };
        if want.is_empty() || want == "off" {
            return "off".into();
        }
        let s = match self.hw_scheme(&want) {
            Some(s) => s,
            None => return "off".into(),
        };
        if p.vcodec == "hevc" && !s.hevc {
            return "off".into();
        }
        want
    }

    pub fn src_sr_label(&self) -> String {
        let found = self
            .files
            .iter()
            .find(|f| f.src_sr.parse::<i64>().map(|n| n > 0).unwrap_or(false));
        let f = match found {
            Some(f) => f,
            None => return self.t("src"),
        };
        let n: f64 = f.src_sr.parse::<i64>().unwrap_or(0) as f64;
        let khz = n / 1000.0;
        let txt = if khz.fract() != 0.0 {
            format!("{:.2}", khz)
        } else {
            options::fmt_num(khz)
        };
        format!("{} · {} kHz", self.t("src"), txt)
    }

    pub fn stage_for(&self, kind: &str, progress: f64) -> String {
        let map = match kind {
            "video" => STAGES_VIDEO,
            "audio" => STAGES_AUDIO,
            _ => STAGES_IMAGE,
        };
        let mut key = map[0].1;
        for &(threshold, k) in map {
            if progress >= threshold {
                key = k;
            }
        }
        self.t(key)
    }

    // ------------------------------------------------------------ events

    fn on_event(&mut self, ev: UiEvent, cx: &mut Context<Self>) {
        match ev {
            UiEvent::Tools(Ok(set)) => {
                self.ffmpeg = set.version.clone();
                self.ffmpeg_path = set.ffmpeg.to_string_lossy().to_string();
                self.tools = Some(set);
                self.tools_ready = true;
                if self.waiting_tools {
                    self.waiting_tools = false;
                    self.pump(cx);
                }
            }
            UiEvent::Tools(Err(_)) => {
                self.tools = None;
                self.ffmpeg.clear();
                self.ffmpeg_path.clear();
                self.tools_ready = true;
                if self.waiting_tools {
                    self.waiting_tools = false;
                    self.pump(cx);
                }
            }
            UiEvent::Hw(info) => {
                let available = info.available;
                self.hw_accel = available && (if self.hw_manual { self.hw_accel } else { true });
                self.hw_info = Some(info);
                self.persist(&self.cfg_path_for());
            }
            UiEvent::Picked(entries) => {
                self.ingest(entries);
            }
            UiEvent::PickedDir(dir) => {
                if !dir.is_empty() {
                    self.dir = dir;
                    self.persist(&self.cfg_path_for());
                }
            }
            UiEvent::Job(ev) => {
                self.handle_job(ev, cx);
            }
        }
    }

    fn cfg_path_for(&self) -> PathBuf {
        // cfg_path 在构造时由 main 保存在 data 目录，运行时不会变化；
        // 这里通过线程本地缓存避免在 FluxApp 中重复保存路径。
        cfg_path_cache::get()
    }

    pub fn ingest(&mut self, entries: Vec<media::Entry>) {
        if entries.is_empty() {
            return;
        }
        let mut added = 0usize;
        for entry in entries {
            let ext_lower = match entry.name.rsplit_once('.') {
                Some((_, e)) => e.to_ascii_lowercase(),
                None => entry.name.to_ascii_lowercase(),
            };
            if options::ext_kind(&ext_lower).is_none() {
                continue;
            }
            if self.files.iter().any(|f| f.path == entry.path) {
                continue;
            }
            self.seq += 1;
            let id = format!("f{}", self.seq);
            let ext = if entry.ext.is_empty() {
                ext_lower.to_uppercase()
            } else {
                entry.ext.clone()
            };
            let mut p = self.defs.get(&entry.kind).clone();
            options::normalize(&entry.kind, &mut p);
            let item = FileItem {
                id,
                path: entry.path,
                name: entry.name,
                kind: entry.kind,
                ext,
                size: entry.size,
                dur: entry.dur,
                dim: entry.dim,
                src_sr: entry.sample_rate,
                src_pix_fmt: entry.pix_fmt,
                src_sample_fmt: entry.sample_fmt,
                src_channels: entry.channels,
                tags: entry.tags,
                p,
                status: "queued".to_string(),
                progress: 0.0,
                stage: String::new(),
                err: String::new(),
                out: String::new(),
                out_path: String::new(),
                selected: false,
            };
            self.files.push(item);
            added += 1;
        }
        if added == 0 {
            return;
        }
        if self.focus.is_none() {
            self.focus = self.files.first().map(|f| f.id.clone());
        }
    }

    fn handle_job(&mut self, ev: JobEvent, cx: &mut Context<Self>) {
        let idx = match self.files.iter().position(|f| f.id == ev.id) {
            Some(i) => i,
            None => {
                self.cancels.remove(&ev.id);
                self.pump(cx);
                return;
            }
        };
        match ev.status.as_str() {
            "running" => {
                let eff = eff_kind(&self.files[idx]).to_string();
                let progress = ev.progress.clamp(0.0, 100.0);
                let stage = self.stage_for(&eff, progress);
                let f = &mut self.files[idx];
                f.progress = progress;
                if f.progress >= 0.0 {
                    f.stage = stage;
                }
            }
            "done" => {
                self.cancels.remove(&ev.id);
                let f = &mut self.files[idx];
                f.status = "done".into();
                f.progress = 100.0;
                f.out = ev.out;
                f.out_path = ev.path;
                self.pump(cx);
                self.after_job();
            }
            "cancelled" => {
                self.cancels.remove(&ev.id);
                let f = &mut self.files[idx];
                f.status = "cancelled".into();
                f.progress = 0.0;
                self.pump(cx);
            }
            _ => {
                self.cancels.remove(&ev.id);
                let msg = if ev.err.is_empty() {
                    self.t("err.encoder")
                } else {
                    ev.err
                };
                let f = &mut self.files[idx];
                f.status = "failed".into();
                f.progress = 0.0;
                f.err = msg;
                self.pump(cx);
                self.after_job();
            }
        }
    }

    fn launch(&mut self, idx: usize, cx: &mut Context<Self>) {
        let tools = match self.tools.clone() {
            Some(t) => t,
            None => return,
        };
        let eff = eff_kind(&self.files[idx]).to_string();
        let stage = self.stage_for(&eff, 0.0);
        let mut params = self.files[idx].p.clone();
        params.src_sr = self.files[idx].src_sr.clone();
        params.src_pix_fmt = self.files[idx].src_pix_fmt.clone();
        params.src_sample_fmt = self.files[idx].src_sample_fmt.clone();
        params.src_channels = self.files[idx].src_channels;
        if self.files[idx].kind == "video" && !options::is_audio_out(&self.files[idx].p.format) {
            params.hw = self.resolve_hw(&self.files[idx].p);
        }
        let id = self.files[idx].id.clone();
        let spec = jobs::Spec {
            id: id.clone(),
            input: self.files[idx].path.clone(),
            kind: eff,
            duration: self.files[idx].dur,
            output_dir: self.dir.clone(),
            naming: self.naming.clone(),
            conflict: self.conflict.clone(),
            params,
        };
        {
            let f = &mut self.files[idx];
            f.status = "converting".into();
            f.progress = 0.0;
            f.stage = stage;
            f.err.clear();
        }
        let (cancel_tx, cancel_rx) = tokio::sync::watch::channel(false);
        self.cancels.insert(id, cancel_tx);
        let tx = self.tx.clone();
        let emit: jobs::Emit = Arc::new(move |ev| {
            let _ = tx.try_send(UiEvent::Job(ev));
        });
        self.rt.spawn(jobs::run(tools, spec, cancel_rx, emit));
        let _ = cx;
    }

    pub fn pump(&mut self, cx: &mut Context<Self>) {
        let limit = self.parallel.max(1) as usize;
        loop {
            let busy = self.busy_count();
            if busy >= limit {
                break;
            }
            let next = match self.files.iter().position(|f| f.status == "queued") {
                Some(i) => i,
                None => break,
            };
            if self.tools.is_none() {
                if !self.tools_ready {
                    self.waiting_tools = true;
                    break;
                }
                let f = &mut self.files[next];
                f.status = "failed".into();
                f.progress = 0.0;
                f.err = "FFmpeg 不可用".into();
                continue;
            }
            self.launch(next, cx);
        }
        cx.notify();
    }

    fn after_job(&mut self) {
        let running = self
            .files
            .iter()
            .any(|f| f.status == "converting" || f.status == "queued");
        if !running && self.open_after {
            open_dir(&self.dir);
        }
    }

    // ------------------------------------------------------------ actions

    pub fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        let next = match self.theme.as_str() {
            "system" => "light",
            "light" => "dark",
            _ => "system",
        };
        self.theme = next.to_string();
        self.persist(&self.cfg_path_for());
        cx.notify();
    }

    pub fn set_theme(&mut self, theme: String, cx: &mut Context<Self>) {
        self.theme = theme;
        self.persist(&self.cfg_path_for());
        cx.notify();
    }

    pub fn set_lang(&mut self, lang: String, cx: &mut Context<Self>) {
        self.lang = lang;
        self.persist(&self.cfg_path_for());
        cx.notify();
    }

    pub fn set_parallel(&mut self, n: u32, cx: &mut Context<Self>) {
        self.parallel = n;
        self.persist(&self.cfg_path_for());
        cx.notify();
    }

    pub fn set_naming(&mut self, v: String, cx: &mut Context<Self>) {
        self.naming = v;
        self.persist(&self.cfg_path_for());
        cx.notify();
    }

    pub fn set_conflict(&mut self, v: String, cx: &mut Context<Self>) {
        self.conflict = v;
        self.persist(&self.cfg_path_for());
        cx.notify();
    }

    pub fn toggle_flag(&mut self, key: &str, cx: &mut Context<Self>) {
        match key {
            "hwAccel" => {
                self.hw_accel = !self.hw_accel;
                self.hw_manual = true;
            }
            "openAfter" => {
                self.open_after = !self.open_after;
            }
            _ => {}
        }
        self.persist(&self.cfg_path_for());
        cx.notify();
    }

    pub fn open_settings(&mut self, cx: &mut Context<Self>) {
        if self.page != Page::Settings {
            self.last_filter = self.filter;
        }
        self.page = Page::Settings;
        self.dropdown = None;
        self.input = None;
        cx.notify();
    }

    pub fn go_back(&mut self, cx: &mut Context<Self>) {
        let has_files = self.queued_count() > 0;
        let has_tasks = self.task_count() > 0;
        let prev = self.last_filter;
        let keeps = (prev == Filter::Task && has_tasks)
            || (prev == Filter::All && has_files)
            || prev.kind().is_some_and(|k| self.kind_count(k) > 0);
        let filter = if keeps {
            prev
        } else if has_tasks {
            Filter::Task
        } else {
            Filter::All
        };
        self.page = Page::Queue;
        self.filter = filter;
        self.focus = None;
        for f in &mut self.files {
            f.selected = false;
        }
        self.dropdown = None;
        self.input = None;
        cx.notify();
    }

    pub fn set_filter(&mut self, filter: Filter, cx: &mut Context<Self>) {
        self.filter = filter;
        self.page = Page::Queue;
        self.focus = None;
        for f in &mut self.files {
            f.selected = false;
        }
        self.dropdown = None;
        self.input = None;
        cx.notify();
    }

    pub fn start_run(&mut self, cx: &mut Context<Self>) {
        if self.queued_count() == 0 {
            return;
        }
        self.last_filter = Filter::Task;
        self.filter = Filter::Task;
        self.page = Page::Queue;
        self.focus = None;
        for f in &mut self.files {
            f.selected = false;
        }
        self.dropdown = None;
        self.input = None;
        self.pump(cx);
    }

    pub fn cancel_one(&mut self, id: &str, cx: &mut Context<Self>) {
        let status = match self.files.iter_mut().find(|f| f.id == id) {
            Some(f) => {
                if f.status == "queued" {
                    f.status = "cancelled".into();
                    f.progress = 0.0;
                    cx.notify();
                    return;
                }
                if f.status == "converting" {
                    f.status = "cancelled".into();
                    f.progress = 0.0;
                    f.status.clone()
                } else {
                    return;
                }
            }
            None => return,
        };
        let _ = status;
        if let Some(tx) = self.cancels.get(id) {
            let _ = tx.send(true);
        }
        self.pump(cx);
    }

    pub fn cancel_all(&mut self, cx: &mut Context<Self>) {
        let active = self.busy_count() > 0;
        for f in &mut self.files {
            if f.status == "queued" || f.status == "converting" {
                f.status = "cancelled".into();
                f.progress = 0.0;
            }
        }
        if active {
            for tx in self.cancels.values() {
                let _ = tx.send(true);
            }
        }
        cx.notify();
    }

    pub fn retry_one(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(f) = self.files.iter_mut().find(|f| f.id == id) {
            if f.status != "failed" && f.status != "cancelled" {
                return;
            }
            f.status = "queued".into();
            f.progress = 0.0;
            f.err.clear();
            f.out.clear();
            cx.notify();
        }
    }

    pub fn remove_one(&mut self, id: &str, cx: &mut Context<Self>) {
        let converting = self
            .files
            .iter()
            .find(|f| f.id == id)
            .map(|f| f.status == "converting")
            .unwrap_or(false);
        if converting {
            if let Some(tx) = self.cancels.get(id) {
                let _ = tx.send(true);
            }
        }
        self.files.retain(|f| f.id != id);
        if self.focus.as_deref() == Some(id) {
            self.focus = None;
        }
        self.dropdown = None;
        self.input = None;
        cx.notify();
    }

    pub fn clear_all(&mut self, cx: &mut Context<Self>) {
        let active = self.busy_count() > 0;
        self.files.clear();
        self.focus = None;
        self.dropdown = None;
        self.input = None;
        if active {
            for tx in self.cancels.values() {
                let _ = tx.send(true);
            }
        }
        cx.notify();
    }

    pub fn toggle_sel(&mut self, id: &str, cx: &mut Context<Self>) {
        self.focus = None;
        for f in &mut self.files {
            if f.id == id {
                f.selected = !f.selected;
            }
        }
        self.dropdown = None;
        self.input = None;
        cx.notify();
    }

    pub fn clear_sel(&mut self, cx: &mut Context<Self>) {
        self.focus = None;
        for f in &mut self.files {
            f.selected = false;
        }
        self.dropdown = None;
        self.input = None;
        cx.notify();
    }

    pub fn toggle_kind(&mut self, kind: &str, cx: &mut Context<Self>) {
        self.focus = None;
        let all = self
            .files
            .iter()
            .filter(|f| f.kind == kind)
            .all(|f| f.selected);
        let any = self.files.iter().any(|f| f.kind == kind);
        for f in &mut self.files {
            if f.kind == kind {
                f.selected = if !any { false } else { !all };
            }
        }
        cx.notify();
    }

    pub fn focus_row(&mut self, id: &str, cx: &mut Context<Self>) {
        self.focus = Some(id.to_string());
        for f in &mut self.files {
            f.selected = f.id == id;
        }
        self.scroll_insp.set_offset(point(px(0.), px(0.)));
        self.dropdown = None;
        self.input = None;
        cx.notify();
    }

    // ------------------------------------------------------------ dropdown

    pub fn toggle_dropdown(&mut self, kind: &str, key: &str, cx: &mut Context<Self>) {
        let same = self
            .dropdown
            .as_ref()
            .map(|d| d.kind == kind && d.key == key)
            .unwrap_or(false);
        if same {
            self.dropdown = None;
        } else {
            self.dropdown = Some(Dropdown {
                kind: kind.to_string(),
                key: key.to_string(),
            });
            self.scroll_dropdown.set_offset(point(px(0.), px(0.)));
        }
        self.input = None;
        cx.notify();
    }

    pub fn close_dropdown(&mut self, cx: &mut Context<Self>) {
        if self.dropdown.take().is_some() {
            cx.notify();
        }
    }

    pub fn choose_option(&mut self, kind: &str, key: &str, value: &str, cx: &mut Context<Self>) {
        self.dropdown = None;
        match kind {
            "out" => {
                if key == "naming" {
                    self.naming = value.to_string();
                } else {
                    self.conflict = value.to_string();
                }
                self.persist(&self.cfg_path_for());
            }
            _ => {
                if options::is_numeric_key(key) {
                    if let Ok(n) = value.parse::<f64>() {
                        self.write_p(kind, key, Val::Num(n));
                    }
                } else {
                    self.write_p(kind, key, Val::Str(value.to_string()));
                }
            }
        }
        cx.notify();
    }

    pub fn dropdown_options(&self, kind: &str, key: &str) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        let pair = |v: &str, l: String| (v.to_string(), l);
        match (kind, key) {
            ("out", "naming") => {
                out.push(pair("keep", self.t("naming.keep")));
                out.push(pair("suffix", self.t("naming.suffix")));
            }
            ("out", "conflict") => {
                out.push(pair("rename", self.t("conflict.rename")));
                out.push(pair("overwrite", self.t("conflict.overwrite")));
                out.push(pair("skip", self.t("conflict.skip")));
            }
            _ => match key {
                "format" => match kind {
                    "video" => {
                        for v in options::CONTAINERS_VIDEO {
                            out.push(pair(v, options::label(v)));
                        }
                        for v in options::CONTAINERS_AUDIO {
                            let l = format!("{} · {}", self.t("kind.audio"), options::label(v));
                            out.push(pair(v, l));
                        }
                    }
                    "audio" => {
                        for v in options::CONTAINERS_AUDIO {
                            out.push(pair(v, options::label(v)));
                        }
                    }
                    _ => {
                        for v in options::CONTAINERS_IMAGE {
                            out.push(pair(v, options::label(v)));
                        }
                    }
                },
                "vcodec" => {
                    let fmt = self.pv("video", "format").as_str();
                    for (v, l) in options::vcodecs(&fmt) {
                        out.push(pair(v, l.to_string()));
                    }
                }
                "acodec" => {
                    let fmt = self.pv("video", "format").as_str();
                    for (v, l) in options::acodecs_track(&fmt) {
                        out.push(pair(v, l.to_string()));
                    }
                }
                "codec" => {
                    let fmt = self.pv(kind, "format").as_str();
                    let list = match kind {
                        "video" | "audio" => options::acodecs_audio(&fmt),
                        _ => options::icodecs(&fmt),
                    };
                    for (v, l) in list {
                        out.push(pair(v, l.to_string()));
                    }
                }
                "rate" => {
                    out.push(pair("crf", self.t("rate.crf")));
                    out.push(pair("vbr", self.t("rate.vbr")));
                    out.push(pair("cbr", self.t("rate.cbr")));
                }
                "vbr" => {
                    for v in options::VBR_STEPS {
                        out.push(pair(v, format!("{} kbps", v)));
                    }
                }
                "br" | "abr" => {
                    for v in options::ABR_STEPS {
                        out.push(pair(v, format!("{} kbps", v)));
                    }
                }
                "res" => {
                    out.push(pair("src", self.t("src")));
                    for v in &options::RES[1..] {
                        out.push(pair(v, v.to_string()));
                    }
                }
                "scale" => {
                    out.push(pair("fit", self.t("scale.fit")));
                    out.push(pair("crop", self.t("scale.crop")));
                    out.push(pair("stretch", self.t("scale.stretch")));
                }
                "fps" => {
                    out.push(pair("src", self.t("src")));
                    for v in &options::FPS[1..] {
                        out.push(pair(v, format!("{} fps", v)));
                    }
                }
                "pixfmt" => {
                    out.push(pair("src", self.t("src")));
                    for v in options::PIXFMT {
                        out.push(pair(v, v.to_string()));
                    }
                }
                "preset" => {
                    for v in options::PRESETS {
                        out.push(pair(v, v.to_string()));
                    }
                }
                "gop" => {
                    out.push(pair("src", self.t("gop.auto")));
                    for v in ["30", "60", "120", "250"] {
                        out.push(pair(v, self.tv("unit.frames", &[("n", v)])));
                    }
                }
                "hw" => {
                    let mut auto = self.t("hw.auto");
                    if self.hw_usable() && self.hw_accel {
                        let best = self.hw_info.as_ref().map(|i| i.best.clone()).unwrap_or_default();
                        auto = format!("{} · {}", auto, self.hw_name(&best));
                    }
                    out.push(pair("auto", auto));
                    out.push(pair("off", self.t("hw.off")));
                    for id in options::HW_IDS {
                        let mut l = self.t(&format!("hw.{}", id));
                        if self.hw_scheme(id).is_none() {
                            l.push_str(&self.t("hw.untested"));
                        }
                        out.push(pair(id, l));
                    }
                }
                "mode" => {
                    out.push(pair("cbr", self.t("mode.cbr")));
                    out.push(pair("vbr", self.t("mode.vbr")));
                    out.push(pair("lossless", self.t("mode.lossless")));
                }
                "sr" | "asr" => {
                    out.push(pair("src", self.src_sr_label()));
                    out.push(pair("22050", "22.05 kHz".into()));
                    out.push(pair("44100", "44.1 kHz".into()));
                    out.push(pair("48000", "48 kHz".into()));
                    out.push(pair("96000", "96 kHz".into()));
                    out.push(pair("192000", "192 kHz".into()));
                }
                "depth" => {
                    out.push(pair("src", self.t("src")));
                    for v in options::ADEPTH {
                        out.push(pair(v, format!("{}-bit", v)));
                    }
                }
                "loud" => {
                    for (v, l) in options::LOUD {
                        out.push(pair(v, self.loc(l)));
                    }
                }
                "ch" => {
                    out.push(pair("src", self.t("ch.src")));
                    out.push(pair("stereo", self.t("ch.stereo")));
                    out.push(pair("mono", self.t("ch.mono")));
                }
                "resize" => {
                    out.push(pair("src", self.t("resize.src")));
                    out.push(pair("long", self.t("resize.long")));
                    out.push(pair("pct", self.t("resize.pct")));
                }
                "long" => {
                    for v in options::LONG {
                        out.push(pair(v, format!("{} px", v)));
                    }
                }
                "pct" => {
                    for v in options::PCT {
                        out.push(pair(v, format!("{}%", v)));
                    }
                }
                "resample" => {
                    for (v, l) in options::RESAMPLE {
                        out.push(pair(v, l.to_string()));
                    }
                }
                "meta" => {
                    out.push(pair("keep", self.t("meta.keep")));
                    out.push(pair("strip", self.t("meta.strip")));
                }
                _ => {}
            },
        }
        out
    }

    // ------------------------------------------------------------ sliders

    fn slider_range(&self, kind: &str, key: &str) -> (f64, f64) {
        match (kind, key) {
            ("video", "crf") => (0.0, 51.0),
            (_, "vbrq") => (0.0, 9.0),
            ("image", "q") => (1.0, 100.0),
            _ => (0.0, 100.0),
        }
    }

    pub fn slider_value_at(&self, kind: &str, key: &str, x: Pixels) -> f64 {
        let (min, max) = self.slider_range(kind, key);
        let map = self.bounds_map.borrow();
        let bounds = match map.get(&format!("slider:{}:{}", kind, key)) {
            Some(b) => *b,
            None => return min,
        };
        let left = bounds.origin.x;
        let width = bounds.size.width;
        let rel = (x - left - px(6.5)) / (width - px(13.));
        let frac = rel.clamp(0.0, 1.0) as f64;
        let v = (min + frac * (max - min)).round();
        v.clamp(min, max)
    }

    pub fn slider_down(&mut self, kind: &str, key: &str, x: Pixels, cx: &mut Context<Self>) {
        self.slider_drag = Some((kind.to_string(), key.to_string()));
        self.dropdown = None;
        self.input = None;
        let v = self.slider_value_at(kind, key, x);
        self.write_p(kind, key, Val::Num(v));
        cx.stop_propagation();
        cx.notify();
    }

    pub fn slider_move(&mut self, x: Pixels, cx: &mut Context<Self>) {
        let Some((kind, key)) = self.slider_drag.clone() else {
            return;
        };
        let v = self.slider_value_at(&kind, &key, x);
        self.write_p(&kind, &key, Val::Num(v));
        cx.notify();
    }

    pub fn slider_up(&mut self, x: Pixels, cx: &mut Context<Self>) {
        let Some((kind, key)) = self.slider_drag.take() else {
            return;
        };
        let v = self.slider_value_at(&kind, &key, x);
        self.write_p(&kind, &key, Val::Num(v));
        cx.stop_propagation();
        cx.notify();
    }

    // ------------------------------------------------------------ switch params

    pub fn toggle_flag_param(&mut self, kind: &str, key: &str, cx: &mut Context<Self>) {
        let cur = self.pv(kind, key).as_bool();
        self.write_p(kind, key, Val::Bool(!cur));
        cx.notify();
    }

    // ------------------------------------------------------------ text input

    pub fn input_down(
        &mut self,
        kind: &str,
        key: &str,
        ev: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let bounds = {
            let map = self.bounds_map.borrow();
            match map.get(&format!("txt:{}:{}", kind, key)) {
                Some(b) => *b,
                None => return,
            }
        };
        let (mut text, mut cursor, mut anchor) = match self.input.as_ref() {
            Some(i) if i.kind == kind && i.key == key => (i.text.clone(), i.cursor, i.anchor),
            _ => {
                let s = self.pv(kind, key).as_str();
                (s.clone(), s.len(), s.len())
            }
        };
        if cursor > text.len() {
            cursor = text.len();
        }
        if anchor > text.len() {
            anchor = text.len();
        }
        let pal = self.palette();
        let mut f = font(theme::ui_font());
        f.weight = FontWeight::NORMAL;
        let run = gpui::TextRun {
            len: text.len(),
            font: f.clone(),
            color: pal.text.into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let runs: Vec<gpui::TextRun> = if text.is_empty() { Vec::new() } else { vec![run] };
        let line = window.text_system().shape_line(
            gpui::SharedString::from(text.clone()),
            px(13.),
            &runs,
            None,
        );
        let caret_x = line.x_for_index(cursor.min(text.len()));
        let avail = (bounds.size.width - px(18.)).max(px(1.));
        let scroll = (caret_x - avail + px(4.))
            .max(px(0.))
            .min((line.width() - avail).max(px(0.)))
            .min(caret_x);
        let local_x = ev.position.x - bounds.origin.x - px(9.) + scroll;
        let idx = line.closest_index_for_x(local_x.clamp(px(0.), line.width()));
        let idx = idx.min(text.len());
        let idx = if text.is_char_boundary(idx) { idx } else { cursor };
        let same = self
            .input
            .as_ref()
            .map(|i| i.kind == kind && i.key == key)
            .unwrap_or(false);
        let new_anchor = if ev.modifiers.shift && same { anchor } else { idx };
        if new_anchor > text.len() {
            anchor = text.len();
        } else {
            anchor = new_anchor;
        }
        cursor = idx;
        self.input = Some(InputState {
            kind: kind.to_string(),
            key: key.to_string(),
            text: std::mem::take(&mut text),
            cursor,
            anchor,
        });
        self.dropdown = None;
        window.focus(&self.root_focus, cx);
        cx.stop_propagation();
        cx.notify();
    }

    fn prev_boundary(text: &str, idx: usize) -> usize {
        if idx == 0 {
            return 0;
        }
        let mut i = idx.min(text.len()) - 1;
        while i > 0 && !text.is_char_boundary(i) {
            i -= 1;
        }
        i
    }

    fn next_boundary(text: &str, idx: usize) -> usize {
        let len = text.len();
        if idx >= len {
            return len;
        }
        let mut i = idx + 1;
        while i < len && !text.is_char_boundary(i) {
            i += 1;
        }
        i
    }

    pub fn on_root_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        if self.input.is_some() {
            self.input_key(ev, cx);
            cx.stop_propagation();
        } else if ev.keystroke.key == "escape" && self.dropdown.is_some() {
            self.dropdown = None;
            cx.stop_propagation();
            cx.notify();
        }
    }

    fn input_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let Some(mut inp) = self.input.clone() else {
            return;
        };
        let key = ev.keystroke.key.as_str();
        let m = ev.keystroke.modifiers;
        let mut changed = false;
        let mut close = false;

        match key {
            "escape" | "enter" | "tab" => {
                close = true;
            }
            "backspace" => {
                let (a, b) = inp.selection();
                if a != b {
                    inp.text.replace_range(a..b, "");
                    inp.cursor = a;
                } else if inp.cursor > 0 {
                    let p = Self::prev_boundary(&inp.text, inp.cursor);
                    let c = inp.cursor.min(inp.text.len());
                    inp.text.replace_range(p..c, "");
                    inp.cursor = p;
                }
                inp.anchor = inp.cursor;
                changed = true;
            }
            "delete" => {
                let (a, b) = inp.selection();
                if a != b {
                    inp.text.replace_range(a..b, "");
                    inp.cursor = a;
                } else if inp.cursor < inp.text.len() {
                    let n = Self::next_boundary(&inp.text, inp.cursor);
                    let c = inp.cursor;
                    inp.text.replace_range(c..n, "");
                }
                inp.anchor = inp.cursor;
                changed = true;
            }
            "left" => {
                let (a, b) = inp.selection();
                if m.shift {
                    inp.cursor = Self::prev_boundary(&inp.text, inp.cursor);
                } else {
                    inp.cursor = if a != b { a } else { Self::prev_boundary(&inp.text, inp.cursor) };
                    inp.anchor = inp.cursor;
                }
            }
            "right" => {
                let (a, b) = inp.selection();
                if m.shift {
                    inp.cursor = Self::next_boundary(&inp.text, inp.cursor);
                } else {
                    inp.cursor = if a != b { b } else { Self::next_boundary(&inp.text, inp.cursor) };
                    inp.anchor = inp.cursor;
                }
            }
            "home" => {
                inp.cursor = 0;
                if !m.shift {
                    inp.anchor = 0;
                }
            }
            "end" => {
                inp.cursor = inp.text.len();
                if !m.shift {
                    inp.anchor = inp.cursor;
                }
            }
            "a" if m.control => {
                inp.anchor = 0;
                inp.cursor = inp.text.len();
            }
            "c" if m.control => {
                let (a, b) = inp.selection();
                if a != b {
                    if let Some(s) = inp.text.get(a..b) {
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(s.to_string()));
                    }
                }
                cx.notify();
                return;
            }
            "x" if m.control => {
                let (a, b) = inp.selection();
                if a != b {
                    if let Some(s) = inp.text.get(a..b) {
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(s.to_string()));
                    }
                    inp.text.replace_range(a..b, "");
                    inp.cursor = a;
                    inp.anchor = a;
                    changed = true;
                }
            }
            "v" if m.control => {
                if let Some(item) = cx.read_from_clipboard() {
                    if let Some(raw) = item.text() {
                        let clean: String = raw.chars().filter(|c| !c.is_control()).collect();
                        if !clean.is_empty() {
                            let (a, b) = inp.selection();
                            inp.text.replace_range(a..b, &clean);
                            inp.cursor = a + clean.len();
                            inp.anchor = inp.cursor;
                            changed = true;
                        }
                    }
                }
            }
            _ => {
                if !m.control && !m.alt && !m.platform {
                    let ch: Option<String> = match ev.keystroke.key_char.as_ref() {
                        Some(kc)
                            if !kc.is_empty() && !kc.chars().any(|c| c.is_control()) =>
                        {
                            Some(kc.clone())
                        }
                        _ => {
                            if key == "space" {
                                Some(" ".to_string())
                            } else {
                                let mut it = key.chars();
                                match (it.next(), it.next()) {
                                    (Some(c), None)
                                        if !c.is_control() && c != ' ' =>
                                    {
                                        if m.shift {
                                            Some(c.to_uppercase().collect())
                                        } else {
                                            Some(c.to_string())
                                        }
                                    }
                                    _ => None,
                                }
                            }
                        }
                    };
                    if let Some(ch) = ch {
                        let (a, b) = inp.selection();
                        inp.text.replace_range(a..b, &ch);
                        inp.cursor = a + ch.len();
                        inp.anchor = inp.cursor;
                        changed = true;
                    }
                }
            }
        }

        if close {
            self.input = None;
            cx.notify();
            return;
        }
        if inp.cursor > inp.text.len() {
            inp.cursor = inp.text.len();
        }
        if inp.anchor > inp.text.len() {
            inp.anchor = inp.text.len();
        }
        let kind = inp.kind.clone();
        let key_s = inp.key.clone();
        let text = inp.text.clone();
        self.input = Some(inp);
        if changed {
            self.write_p(&kind, &key_s, Val::Str(text));
        }
        cx.notify();
    }

    // ------------------------------------------------------------ async pickers

    pub fn pick_files(&mut self, cx: &mut Context<Self>) {
        let _ = cx;
        if self.preparing() || self.tools.is_none() {
            return;
        }
        let picked = rfd::FileDialog::new()
            .set_title("添加文件")
            .add_filter("媒体文件", MEDIA_EXT)
            .pick_files();
        if let Some(paths) = picked {
            self.collect_paths(paths);
        }
    }

    pub fn add_paths(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let _ = cx;
        if paths.is_empty() || self.preparing() || self.tools.is_none() {
            return;
        }
        self.collect_paths(paths);
    }

    fn collect_paths(&self, paths: Vec<PathBuf>) {
        let Some(tools) = self.tools.clone() else {
            return;
        };
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let mut out = Vec::new();
            for path in paths {
                if !path.is_file() || media::kind_of(&path).is_none() {
                    continue;
                }
                if let Ok(entry) = media::probe(&tools.ffprobe, &path) {
                    out.push(entry);
                }
            }
            if !out.is_empty() {
                let _ = tx.try_send(UiEvent::Picked(out));
            }
        });
    }

    pub fn pick_dir(&mut self, cx: &mut Context<Self>) {
        let _ = cx;
        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
            let text = folder.to_string_lossy().to_string();
            if !text.is_empty() {
                self.dir = text;
                self.persist(&self.cfg_path_for());
            }
        }
    }

    pub fn reveal(&self, id: &str) {
        if let Some(f) = self.files.iter().find(|f| f.id == id) {
            if !f.out_path.is_empty() {
                reveal_path(&f.out_path);
            }
        }
    }
}

fn reveal_path(path: &str) {
    let target = PathBuf::from(path);
    let folder = if target.is_dir() {
        target.clone()
    } else {
        target
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."))
    };
    let _ = open_in_explorer(&folder, Some(&target));
}

pub fn open_dir(path: &str) {
    let folder = PathBuf::from(path);
    let _ = open_in_explorer(&folder, None);
}

#[cfg(windows)]
fn open_in_explorer(folder: &PathBuf, select: Option<&PathBuf>) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new("explorer");
    match select {
        Some(file) => {
            cmd.arg(format!("/select,\"{}\"", file.display()));
        }
        None => {
            cmd.arg(folder);
        }
    }
    cmd.creation_flags(0x0800_0000);
    cmd.spawn().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(not(windows))]
fn open_in_explorer(folder: &PathBuf, _select: Option<&PathBuf>) -> Result<(), String> {
    std::process::Command::new("xdg-open")
        .arg(folder)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// 媒体文件过滤扩展名（与原版 Tauri 文件选择器保持一致）。
pub const MEDIA_EXT: &[&str] = &[
    "mp4", "mkv", "mov", "webm", "avi", "m4v", "ts", "wmv", "flv", "mpg", "mpeg", "ogv",
    "mts", "m2ts", "3gp", "3g2", "vob", "asf", "mp3", "flac", "wav", "m4a", "aac", "ogg",
    "opus", "aif", "aiff", "wma", "mka", "ac3", "dts", "mp2", "amr", "ape", "caf", "wv",
    "thd", "eac3", "tta", "w64", "au", "oga", "spx", "jpg", "jpeg", "png", "webp", "bmp",
    "tif", "tiff", "gif", "tga", "jp2", "j2k", "jls", "ppm", "pgm", "pbm", "pam", "dpx",
    "pcx", "sgi", "xbm", "ras", "apng", "m2ts", "m2v", "m1v", "264", "265", "swf", "nut",
    "mxf", "ivf", "f4v", "rm", "rmvb", "wtv", "vcd", "svcd", "mjpg", "mjpeg", "caf", "voc",
    "adx", "g722", "g726", "g726le", "aptx", "aptxhd", "sbc", "awb", "mmf", "sf", "rso",
    "latm", "spdif", "pcm", "alaw", "ulaw", "f32", "s24", "mlp", "ico", "fits", "xwd",
    "ljpg",
];

/// main() 在创建应用前写入配置路径，供状态层的 persist 使用。
pub mod cfg_path_cache {
    use std::cell::RefCell;
    use std::path::PathBuf;

    thread_local! {
        static PATH: RefCell<PathBuf> = RefCell::new(PathBuf::from("settings.json"));
    }

    pub fn set(path: PathBuf) {
        PATH.with(|p| *p.borrow_mut() = path);
    }

    pub fn get() -> PathBuf {
        PATH.with(|p| p.borrow().clone())
    }
}
