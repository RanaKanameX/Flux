use crate::hwaccel;
use serde::Deserialize;

#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Params {
    // shared
    pub format: String,
    pub keepmeta: bool,
    // video
    pub vcodec: String,
    pub rate: String,
    pub crf: f64,
    pub vbr: String,
    pub res: String,
    pub scale: String,
    pub fps: String,
    pub preset: String,
    pub gop: String,
    pub pixfmt: String,
    pub hw: String,
    pub acodec: String,
    pub abr: String,
    pub asr: String,
    pub ch: String,
    pub deint: bool,
    pub tonemap: bool,
    // audio
    pub codec: String,
    pub mode: String,
    pub br: String,
    pub vbrq: f64,
    pub sr: String,
    pub depth: String,
    pub loud: String,
    // image
    pub q: f64,
    pub lossless: bool,
    pub resize: String,
    pub long: String,
    pub pct: String,
    pub resample: String,
    pub meta: String,
    // 源文件属性（前端由 ffprobe 结果注入，供「保持原始」模式做能力降级）
    pub src_sr: String,
    pub src_pix_fmt: String,
    pub src_channels: u32,
    pub src_sample_fmt: String,
    // metadata overrides (empty = untouched)
    pub meta_title: String,
    pub meta_artist: String,
    pub meta_album: String,
    pub meta_year: String,
    pub meta_genre: String,
    pub meta_track: String,
    pub meta_comment: String,
}

fn kv(args: &mut Vec<String>, key: &str, value: impl Into<String>) {
    args.push(key.to_string());
    args.push(value.into());
}

pub fn ext_for(format: &str) -> &'static str {
    match format {
        "mkv" => "mkv",
        "mov" => "mov",
        "webm" => "webm",
        "avi" => "avi",
        "m4v" => "m4v",
        "ts" => "ts",
        "flv" => "flv",
        "wmv" => "wmv",
        "ogv" => "ogv",
        "mp3" => "mp3",
        "flac" => "flac",
        "wav" => "wav",
        "m4a" => "m4a",
        "ogg" => "ogg",
        "opus" => "opus",
        "aiff" => "aiff",
        "ac3" => "ac3",
        "wma" => "wma",
        "mp2" => "mp2",
        "amr" => "amr",
        "jpeg" => "jpg",
        "png" => "png",
        "webp" => "webp",
        "bmp" => "bmp",
        "tiff" => "tif",
        "gif" => "gif",
        "tga" => "tga",
        "3gp" => "3gp",
        "3g2" => "3g2",
        "vob" => "vob",
        "mpg" => "mpg",
        "asf" => "asf",
        "h264" => "264",
        "hevc" => "265",
        "dts" => "dts",
        "eac3" => "eac3",
        "tta" => "tta",
        "wv" => "wv",
        "w64" => "w64",
        "au" => "au",
        "oga" => "oga",
        "spx" => "spx",
        "aac" => "aac",
        "mka" => "mka",
        "thd" => "thd",
        "jp2" => "jp2",
        "j2k" => "j2k",
        "jls" => "jls",
        "ppm" => "ppm",
        "pgm" => "pgm",
        "pbm" => "pbm",
        "pam" => "pam",
        "dpx" => "dpx",
        "pcx" => "pcx",
        "sgi" => "sgi",
        "xbm" => "xbm",
        "ras" => "ras",
        "apng" => "png",
        "m2ts" => "m2ts", "m2v" => "m2v", "m1v" => "m1v", "swf" => "swf", "nut" => "nut",
        "mxf" => "mxf", "ivf" => "ivf", "f4v" => "f4v", "rm" => "rm", "wtv" => "wtv",
        "vcd" => "vcd", "svcd" => "svcd", "mjpg" => "mjpg",
        "caf" => "caf", "voc" => "voc", "adx" => "adx", "g722" => "g722", "g726" => "g726",
        "g726le" => "g726le", "aptx" => "aptx", "aptxhd" => "aptxhd", "sbc" => "sbc",
        "awb" => "awb", "mmf" => "mmf", "ircam" => "sf", "rso" => "rso", "latm" => "latm",
        "spdif" => "spdif", "pcm" => "pcm", "alaw" => "alaw", "ulaw" => "ulaw",
        "f32" => "f32", "s24" => "s24", "mlp" => "mlp",
        "ico" => "ico", "fits" => "fits", "xwd" => "xwd", "ljpeg" => "ljpg",
        _ => "mp4",
    }
}

/// 部分容器无法由扩展名可靠推断 muxer，需显式 -f 指定。
fn muxer_for(format: &str) -> Option<&'static str> {
    match format {
        "3gp" => Some("3gp"),
        "3g2" => Some("3g2"),
        "vob" => Some("dvd"),
        "mpg" => Some("mpeg"),
        "asf" => Some("asf"),
        "h264" => Some("h264"),
        "hevc" => Some("hevc"),
        "dts" => Some("dts"),
        "eac3" => Some("eac3"),
        "w64" => Some("w64"),
        "au" => Some("au"),
        "oga" => Some("oga"),
        "spx" => Some("spx"),
        "aac" => Some("adts"),
        "mka" => Some("matroska"),
        "thd" => Some("truehd"),
        "apng" => Some("apng"),
        "m2ts" => Some("mpegts"), "m2v" => Some("mpeg2video"), "m1v" => Some("mpeg1video"),
        "swf" => Some("swf"), "nut" => Some("nut"), "mxf" => Some("mxf"), "ivf" => Some("ivf"),
        "f4v" => Some("f4v"), "rm" => Some("rm"), "wtv" => Some("wtv"), "vcd" => Some("vcd"),
        "svcd" => Some("svcd"), "mjpg" => Some("mpjpeg"),
        "caf" => Some("caf"), "voc" => Some("voc"), "adx" => Some("adx"), "g722" => Some("g722"),
        "g726" => Some("g726"), "g726le" => Some("g726le"), "aptx" => Some("aptx"),
        "aptxhd" => Some("aptx_hd"), "sbc" => Some("sbc"), "awb" => Some("amr"),
        "mmf" => Some("mmf"), "ircam" => Some("ircam"), "rso" => Some("rso"),
        "latm" => Some("latm"), "spdif" => Some("spdif"), "pcm" => Some("s16le"),
        "alaw" => Some("alaw"), "ulaw" => Some("mulaw"), "f32" => Some("f32le"),
        "s24" => Some("s24le"), "mlp" => Some("mlp"),
        "ico" => Some("ico"), "fits" => Some("fits"), "xwd" => Some("image2"),
        "ljpeg" => Some("image2"),
        _ => None,
    }
}

pub fn build(kind: &str, p: &Params) -> Vec<String> {
    let mut args = match kind {
        "audio" => audio(p),
        "image" => image(p),
        _ => video(p),
    };
    // 实验性编码器需放宽严格等级（DTS / TrueHD）
    if p.format == "dts" || p.format == "thd" || p.format == "mlp" {
        kv(&mut args, "-strict", "-2");
    }
    if let Some(mux) = muxer_for(&p.format) {
        kv(&mut args, "-f", mux);
    }
    args
}

fn num(v: &str, fallback: f64) -> f64 {
    v.trim().parse::<f64>().unwrap_or(fallback)
}

// 各编码器可接受的采样率上限（Hz）。无损/PCM 支持 192 kHz，有损编码器不支持，
// 超出时收敛到其上限，避免 ffmpeg 因 "Specified sample rate ... is not supported" 直接失败。
fn sr_cap(codec: &str) -> u32 {
    match codec {
        "libmp3lame" | "ac3" | "mp2" | "wmav2" | "libopus" | "libspeex" | "dca" | "eac3"
        | "truehd" | "libvorbis" => 48000,
        "aac" | "alac" | "wavpack" | "tta" => 96000,
        "libopencore_amrnb" => 8000,
        _ => 192000,
    }
}

/// 规格固定的编码器：无论用户选什么采样率，都必须写死该值。
fn fixed_sr(codec: &str) -> Option<u32> {
    match codec {
        "g722" | "libvo_amrwbenc" => Some(16000),
        "g726" | "g726le" => Some(8000),
        "adpcm_adx" => Some(44100),
        _ => None,
    }
}

fn eff_sr(codec: &str, sr: &str) -> String {
    let cap = sr_cap(codec);
    let want = sr.trim().parse::<u32>().unwrap_or(cap).min(cap);
    // 部分编码器只接受离散采样率档位，需吸附到最近合法值
    let allowed: &[u32] = match codec {
        "libspeex" => &[8000, 16000, 32000],
        "libopencore_amrnb" => &[8000],
        "ac3" | "ac3_fixed" | "eac3" | "dca" | "mp2" | "wmav2" => &[32000, 44100, 48000],
        _ => return want.to_string(),
    };
    allowed
        .iter()
        .copied()
        .min_by_key(|v| v.abs_diff(want))
        .unwrap_or(cap)
        .to_string()
}

/// 采样率决策：Some(v) = 需要显式写 -ar（目标编码器不支持原值时降级），
/// None = 不写 -ar，让 ffmpeg 沿用源采样率（真正保持原始）。
fn resolve_sr(codec: &str, want: &str, src: &str) -> Option<String> {
    let want = want.trim();
    if want.is_empty() {
        return None;
    }
    if let Some(v) = fixed_sr(codec) {
        return Some(v.to_string());
    }
    if want != "src" {
        // 显式档位：沿用既有的上限收敛 + 离散档位吸附
        return Some(eff_sr(codec, want));
    }
    // 编码器规格固定，无法沿用源采样率
    if codec == "libopus" {
        return Some("48000".to_string());
    }
    if codec == "libopencore_amrnb" {
        return Some("8000".to_string());
    }
    let src = src.trim().parse::<u32>().unwrap_or(0);
    if src == 0 {
        // 源信息缺失，交给 ffmpeg 自行沿用
        return None;
    }
    let cap = sr_cap(codec);
    let allowed: &[u32] = match codec {
        "libspeex" => &[8000, 16000, 32000],
        "ac3" | "ac3_fixed" | "eac3" | "dca" | "mp2" | "wmav2" => &[32000, 44100, 48000],
        _ => &[],
    };
    if !allowed.is_empty() {
        if allowed.contains(&src) {
            return None;
        }
        let pick = allowed
            .iter()
            .copied()
            .filter(|v| *v <= cap)
            .min_by_key(|v| v.abs_diff(src))
            .unwrap_or(8000);
        return Some(pick.to_string());
    }
    if src <= cap {
        None
    } else {
        Some(eff_sr(codec, &src.to_string()))
    }
}

/// 目标视频编码器是否能接受该像素格式；不能接受时需降到 yuv420p。
fn pix_fmt_supported(encoder: &str, fmt: &str) -> bool {
    let common = matches!(
        fmt,
        "yuv420p" | "yuvj420p" | "yuv420p10le" | "yuv422p" | "yuv422p10le"
            | "yuv444p" | "yuv444p10le" | "p010le" | "nv12" | "gray"
    );
    if !common {
        return false;
    }
    match encoder {
        // 老式编码器与硬件编码器只接受 8-bit 4:2:0
        "mpeg2video" | "mpeg1video" | "mpeg4" | "flv" | "wmv1" | "wmv2"
        | "libtheora" | "rv10" | "mjpeg" | "h264_nvenc" | "hevc_nvenc" => {
            matches!(fmt, "yuv420p" | "yuvj420p" | "nv12")
        }
        _ => true,
    }
}

fn video_encoder(codec: &str) -> &'static str {
    match codec {
        "hevc" => "libx265",
        "vp9" => "libvpx-vp9",
        "av1" => "libaom-av1",
        "prores" => "prores_ks",
        "mpeg2" => "mpeg2video",
        "mpeg1" => "mpeg1video",
        "mpeg4" => "mpeg4",
        "flv" => "flv",
        "wmv2" => "wmv2",
        "wmv1" => "wmv1",
        "theora" => "libtheora",
        "rv10" => "rv10",
        "mjpeg" => "mjpeg",
        _ => "libx264",
    }
}

/// PCM 编码器：保持原始时按源采样格式推断位深，无法判断则降到 16-bit。
fn pcm_codec(want: &str, src: &str) -> &'static str {
    if want == "src" {
        return match src {
            "s24" | "s24p" | "s32" | "s32p" | "flt" | "fltp" | "dbl" | "dblp" => "pcm_s24le",
            _ => "pcm_s16le",
        };
    }
    match want {
        "24" => "pcm_s24le",
        "32" => "pcm_f32le",
        _ => "pcm_s16le",
    }
}

fn resolution(token: &str) -> Option<(u32, u32)> {
    let cleaned = token.replace('\u{00d7}', "x").replace(' ', "");
    let mut parts = cleaned.split('x');
    let w = parts.next()?.parse::<f64>().ok()?;
    let h = parts.next()?.parse::<f64>().ok()?;
    if w < 2.0 || h < 2.0 {
        return None;
    }
    Some((w as u32 & !1, h as u32 & !1))
}

fn video(p: &Params) -> Vec<String> {
    let mut args = Vec::new();
    let codec = if p.vcodec.is_empty() { "h264" } else { p.vcodec.as_str() };
    let crf = if p.crf > 0.0 { p.crf } else { 22.0 };
    let bitrate = if p.vbr.is_empty() { "6000" } else { p.vbr.as_str() };
    let bitrate_mode = p.rate == "vbr" || p.rate == "cbr";
    let strict_cbr = p.rate == "cbr";
    let hw_id = p.hw.as_str();
    let hw_enc = if matches!(codec, "h264" | "hevc") {
        hwaccel::encoder(hw_id, codec == "hevc")
    } else {
        None
    };
    // 裸视频流容器不含音轨，需显式 -an 并跳过音轨编码
    let no_audio = matches!(
        p.format.as_str(),
        "m2v" | "m1v" | "h264" | "hevc" | "ivf" | "mjpg"
    );

    if let Some(enc) = hw_enc {
        kv(&mut args, "-c:v", enc);
        kv(&mut args, "-pix_fmt", hwaccel::pix_fmt(hw_id));
        args.extend(hwaccel::rate_args(hw_id, crf.round() as i32, bitrate, bitrate_mode));
    } else {
        let encoder = match codec {
            "hevc" => "libx265",
            "vp9" => "libvpx-vp9",
            "av1" => "libaom-av1",
            "prores" => "prores_ks",
            "mpeg2" => "mpeg2video",
            "mpeg1" => "mpeg1video",
            "mpeg4" => "mpeg4",
            "flv" => "flv",
            "wmv2" => "wmv2",
            "wmv1" => "wmv1",
            "theora" => "libtheora",
            "rv10" => "rv10",
            "mjpeg" => "mjpeg",
            _ => "libx264",
        };
        kv(&mut args, "-c:v", encoder);
        match encoder {
            "libx264" | "libx265" => {
                kv(&mut args, "-preset", if p.preset.is_empty() { "medium" } else { p.preset.as_str() });
                if bitrate_mode {
                    kv(&mut args, "-b:v", format!("{}k", bitrate));
                    if strict_cbr {
                        kv(&mut args, "-maxrate", format!("{}k", bitrate));
                        kv(&mut args, "-bufsize", format!("{}k", bitrate.parse::<i64>().unwrap_or(6000) * 2));
                    }
                } else {
                    kv(&mut args, "-crf", format!("{}", crf.round() as i32));
                }
            }
            "libvpx-vp9" => {
                kv(&mut args, "-deadline", "good");
                kv(&mut args, "-cpu-used", vp9_speed(&p.preset).to_string());
                kv(&mut args, "-row-mt", "1");
                if bitrate_mode {
                    kv(&mut args, "-b:v", format!("{}k", bitrate));
                } else {
                    kv(&mut args, "-crf", format!("{}", crf.round() as i32));
                    kv(&mut args, "-b:v", "0");
                }
            }
            "libaom-av1" => {
                kv(&mut args, "-cpu-used", "6");
                kv(&mut args, "-row-mt", "1");
                if bitrate_mode {
                    kv(&mut args, "-b:v", format!("{}k", bitrate));
                } else {
                    kv(&mut args, "-crf", format!("{}", crf.round() as i32));
                    kv(&mut args, "-b:v", "0");
                }
            }
            "mpeg2video" | "mpeg1video" | "mpeg4" | "flv" | "wmv2" | "wmv1" | "libtheora"
            | "rv10" | "mjpeg" => {
                if bitrate_mode {
                    kv(&mut args, "-b:v", format!("{}k", bitrate));
                    if strict_cbr {
                        kv(&mut args, "-maxrate", format!("{}k", bitrate));
                        kv(&mut args, "-bufsize", format!("{}k", bitrate.parse::<i64>().unwrap_or(6000) * 2));
                    }
                } else {
                    let level = match encoder {
                        "libtheora" => 32,
                        "mpeg2video" | "mpeg1video" | "rv10" | "mjpeg" => 8,
                        _ => 10,
                    };
                    kv(&mut args, "-q:v", level.to_string());
                    kv(&mut args, "-b:v", format!("{}k", bitrate));
                }
            }
            _ => {
                kv(&mut args, "-profile:v", "3");
                kv(&mut args, "-vendor", "apl0");
                kv(&mut args, "-b:v", format!("{}k", bitrate));
            }
        }
    }

    let mut filters: Vec<String> = Vec::new();
    if p.deint {
        filters.push("yadif=0:-1:0".to_string());
    }
    if p.tonemap {
        filters.push(
            "zscale=t=linear:npl=100,format=gbrpf32le,zscale=p=bt709,tonemap=hable,zscale=t=bt709:m=bt709:r=tv,format=yuv420p"
                .to_string(),
        );
    }
    if let Some((w, h)) = resolution(&p.res) {
        if p.scale == "stretch" {
            filters.push(format!("scale={}:{}", w, h));
        } else {
            filters.push(format!("scale={}:{}:force_original_aspect_ratio=decrease", w, h));
            filters.push("scale=trunc(iw/2)*2:trunc(ih/2)*2".to_string());
        }
    }
    if !filters.is_empty() {
        kv(&mut args, "-vf", filters.join(","));
    }

    if !p.fps.is_empty() && p.fps != "src" {
        kv(&mut args, "-r", p.fps.clone());
    }
    if !p.gop.is_empty() && p.gop != "src" {
        kv(&mut args, "-g", p.gop.clone());
    }
    if codec == "prores" {
        kv(&mut args, "-pix_fmt", "yuv422p10le");
    } else if hw_enc.is_none() {
        if p.pixfmt == "src" {
            // 尽可能沿用源像素格式；仅当目标编码器不支持时降到 yuv420p
            let src = p.src_pix_fmt.trim();
            if !src.is_empty() && !pix_fmt_supported(video_encoder(codec), src) {
                kv(&mut args, "-pix_fmt", "yuv420p");
            }
        } else if !p.pixfmt.is_empty() {
            kv(&mut args, "-pix_fmt", p.pixfmt.clone());
        }
    }

    match p.format.as_str() {
        "mp4" | "m4v" | "mov" => kv(&mut args, "-movflags", "+faststart"),
        _ => {}
    }

    if no_audio {
        args.push("-an".to_string());
    } else {
        audio_track(p, &mut args);
    }
    metadata(p.keepmeta, p, &mut args);
    args
}

fn vp9_speed(preset: &str) -> i32 {
    match preset {
        "ultrafast" | "superfast" => 5,
        "veryfast" | "faster" => 4,
        "fast" => 3,
        "slow" | "slower" | "veryslow" => 1,
        _ => 2,
    }
}

fn audio_track(p: &Params, args: &mut Vec<String>) {
    let codec = match p.acodec.as_str() {
        "opus" => "libopus",
        "vorbis" => "libvorbis",
        "flac" => "flac",
        "alac" => "alac",
        "mp3" => "libmp3lame",
        "ac3" => "ac3",
        "mp2" => "mp2",
        "wmav2" => "wmav2",
        "amr" => "libopencore_amrnb",
        "pcm" => "pcm_s24le",
        "pcm16" => "pcm_s16le",
        "copy" => "copy",
        _ => "aac",
    };
    kv(args, "-c:a", codec);
    if codec != "copy" {
        if codec == "flac" {
            kv(args, "-compression_level", "5");
        } else if codec == "libopencore_amrnb" {
            kv(args, "-ac", "1");
            kv(args, "-b:a", "12.2k");
        } else {
            let br = if p.abr.is_empty() { "192" } else { p.abr.as_str() };
            kv(args, "-b:a", format!("{}k", br));
        }
        if p.format == "swf" {
            kv(args, "-ar", "44100");
        } else if let Some(sr) = resolve_sr(codec, &p.asr, &p.src_sr) {
            kv(args, "-ar", sr);
        }
        match p.ch.as_str() {
            "mono" => kv(args, "-ac", "1"),
            "stereo" => kv(args, "-ac", "2"),
            _ => {}
        }
    }
}

fn metadata(keep: bool, p: &Params, args: &mut Vec<String>) {
    kv(args, "-map_metadata", if keep { "0" } else { "-1" });
    let tags: [(&str, &str); 7] = [
        ("title", &p.meta_title),
        ("artist", &p.meta_artist),
        ("album", &p.meta_album),
        ("date", &p.meta_year),
        ("genre", &p.meta_genre),
        ("track", &p.meta_track),
        ("comment", &p.meta_comment),
    ];
    for (key, value) in tags {
        let value = value.trim();
        if !value.is_empty() {
            kv(args, "-metadata", format!("{}={}", key, value));
        }
    }
}

fn image(p: &Params) -> Vec<String> {
    let mut args = Vec::new();
    let q = if p.q > 0.0 { p.q } else { 86.0 };
    match p.format.as_str() {
        "png" => {
            kv(&mut args, "-c:v", "png");
            kv(&mut args, "-compression_level", "9");
            kv(&mut args, "-pred", "mixed");
        }
        "webp" => {
            kv(&mut args, "-c:v", "libwebp");
            kv(&mut args, "-quality", format!("{}", q.round() as i32));
            kv(&mut args, "-compression_level", "6");
            if p.lossless {
                kv(&mut args, "-lossless", "1");
            }
        }
        "bmp" => kv(&mut args, "-c:v", "bmp"),
        "tiff" => {
            kv(&mut args, "-c:v", "tiff");
            kv(&mut args, "-compression_algo", "deflate");
        }
        "gif" => {
            kv(&mut args, "-c:v", "gif");
            kv(&mut args, "-loop", "0");
        }
        "tga" => kv(&mut args, "-c:v", "targa"),
        "jp2" => kv(&mut args, "-c:v", "libopenjpeg"),
        "j2k" => kv(&mut args, "-c:v", "jpeg2000"),
        "jls" => kv(&mut args, "-c:v", "jpegls"),
        "ppm" => kv(&mut args, "-c:v", "ppm"),
        "pgm" => kv(&mut args, "-c:v", "pgm"),
        "pbm" => kv(&mut args, "-c:v", "pbm"),
        "pam" => kv(&mut args, "-c:v", "pam"),
        "dpx" => kv(&mut args, "-c:v", "dpx"),
        "pcx" => kv(&mut args, "-c:v", "pcx"),
        "sgi" => kv(&mut args, "-c:v", "sgi"),
        "xbm" => kv(&mut args, "-c:v", "xbm"),
        "ras" => kv(&mut args, "-c:v", "sunrast"),
        "apng" => kv(&mut args, "-c:v", "apng"),
        "ico" => kv(&mut args, "-c:v", "png"),
        "fits" => kv(&mut args, "-c:v", "fits"),
        "xwd" => kv(&mut args, "-c:v", "xwd"),
        "ljpeg" => kv(&mut args, "-c:v", "ljpeg"),
        _ => {
            kv(&mut args, "-c:v", "mjpeg");
            let level = (1.0 + (100.0 - q) * 0.3).round().clamp(1.0, 31.0) as i32;
            kv(&mut args, "-q:v", level.to_string());
        }
    }

    let mut filters: Vec<String> = Vec::new();
    match p.resize.as_str() {
        "long" => {
            let long = num(&p.long, 2560.0).round().max(16.0) as i64;
            filters.push(format!("scale={}:{}:force_original_aspect_ratio=decrease", long, long));
        }
        "pct" => {
            let pct = num(&p.pct, 50.0).clamp(5.0, 400.0);
            filters.push(format!(
                "scale=trunc(iw*{:.4}):trunc(ih*{:.4})",
                pct / 100.0,
                pct / 100.0
            ));
        }
        _ => {}
    }
    if let Some((w, h)) = resolution(&p.res) {
        filters.push(format!("scale={}:{}", w, h));
    }
    if p.format == "ico" {
        kv(
            &mut args,
            "-vf",
            "scale=256:256:force_original_aspect_ratio=decrease,format=rgba",
        );
        kv(&mut args, "-frames:v", "1");
    } else if !filters.is_empty() {
        kv(&mut args, "-vf", filters.join(","));
    }
    let flags = match p.resample.as_str() {
        "bicubic" => "bicubic",
        "nearest" => "neighbor",
        "area" => "area",
        _ => "lanczos",
    };
    kv(&mut args, "-sws_flags", flags);
    metadata(p.meta != "strip", p, &mut args);
    args
}

fn audio(p: &Params) -> Vec<String> {
    let mut args = vec!["-vn".to_string()];
    let codec = match p.codec.as_str() {
        "flac" => "flac",
        "pcm" => pcm_codec(p.depth.as_str(), p.src_sample_fmt.as_str()),
        "aac" => "aac",
        "alac" => "alac",
        "opus" => "libopus",
        "vorbis" => "libvorbis",
        "ac3" => "ac3",
        "mp2" => "mp2",
        "wmav2" => "wmav2",
        "amr" => "libopencore_amrnb",
        "dca" => "dca",
        "eac3" => "eac3",
        "tta" => "tta",
        "wavpack" => "wavpack",
        "pcm_be" => "pcm_s16be",
        "speex" => "libspeex",
        "truehd" => "truehd",
        "pcm16" => "pcm_s16le",
        "pcm_u8" => "pcm_u8",
        "adx" => "adpcm_adx",
        "g722" => "g722",
        "g726" => "g726",
        "g726le" => "g726le",
        "aptx" => "aptx",
        "aptxhd" => "aptx_hd",
        "sbc" => "sbc",
        "awb" => "libvo_amrwbenc",
        "mmf" => "adpcm_yamaha",
        "pcm_alaw" => "pcm_alaw",
        "pcm_mulaw" => "pcm_mulaw",
        "pcm_f32le" => "pcm_f32le",
        "pcm_s24le" => "pcm_s24le",
        "mlp" => "mlp",
        _ => "libmp3lame",
    };
    kv(&mut args, "-c:a", codec);
    match codec {
        "flac" => kv(&mut args, "-compression_level", "8"),
        "libmp3lame" => {
            if p.mode == "vbr" {
                let q = num(&format!("{}", p.vbrq), 2.0).clamp(0.0, 9.0) as i32;
                kv(&mut args, "-q:a", q.to_string());
            } else {
                let br = if p.br.is_empty() { "320" } else { p.br.as_str() };
                kv(&mut args, "-b:a", format!("{}k", br));
            }
        }
        "libvorbis" => {
            let br = if p.br.is_empty() { "192" } else { p.br.as_str() };
            kv(&mut args, "-b:a", format!("{}k", br));
        }
        "libopus" => {
            let br = if p.br.is_empty() { "160" } else { p.br.as_str() };
            kv(&mut args, "-b:a", format!("{}k", br));
            kv(&mut args, "-vbr", "on");
        }
        "aac" | "alac" => {
            if codec == "aac" {
                let br = if p.br.is_empty() { "256" } else { p.br.as_str() };
                kv(&mut args, "-b:a", format!("{}k", br));
            }
        }
        "ac3" => {
            let br = if p.br.is_empty() { "384" } else { p.br.as_str() };
            kv(&mut args, "-b:a", format!("{}k", br));
        }
        "mp2" => {
            let br = if p.br.is_empty() { "256" } else { p.br.as_str() };
            kv(&mut args, "-b:a", format!("{}k", br));
        }
        "wmav2" => {
            let br = if p.br.is_empty() { "128" } else { p.br.as_str() };
            kv(&mut args, "-b:a", format!("{}k", br));
        }
        "eac3" => {
            let br = if p.br.is_empty() { "256" } else { p.br.as_str() };
            kv(&mut args, "-b:a", format!("{}k", br));
        }
        "dca" => kv(&mut args, "-b:a", "1411k"),
        "libspeex" => kv(&mut args, "-b:a", "32k"),
        "libopencore_amrnb" => {
            kv(&mut args, "-ac", "1");
            kv(&mut args, "-b:a", "12.2k");
        }
        _ => {}
    }
    if let Some(sr) = resolve_sr(codec, &p.sr, &p.src_sr) {
        kv(&mut args, "-ar", sr);
    }
    match p.ch.as_str() {
        "mono" => kv(&mut args, "-ac", "1"),
        "stereo" => kv(&mut args, "-ac", "2"),
        _ => {}
    }
    // 仅支持单声道的编码器/容器：G.726、G.726 LE、AMR-WB、RSO
    if matches!(codec, "g726" | "g726le" | "libvo_amrwbenc") || p.format == "rso" {
        kv(&mut args, "-ac", "1");
    }
    if p.loud != "off" && !p.loud.is_empty() {
        let target = num(&p.loud, -16.0);
        kv(
            &mut args,
            "-af",
            format!("loudnorm=I={}:TP=-1.5:LRA=11", target),
        );
    }
    metadata(p.keepmeta, p, &mut args);
    args
}
