//! 容器 / 编码器选项表、默认参数与归一化逻辑（迁移自原 index.html 中的 options 与 normalize）。

use crate::ffargs::Params;

pub const CONTAINERS_VIDEO: &[&str] = &[
    "mp4", "mkv", "webm", "mov", "m4v", "avi", "ts", "flv", "wmv", "ogv", "3gp", "3g2", "vob", "mpg",
    "asf", "m2ts", "m2v", "m1v", "h264", "hevc", "swf", "nut", "mxf", "ivf", "f4v", "rm", "wtv",
    "vcd", "svcd", "mjpg",
];
pub const CONTAINERS_AUDIO: &[&str] = &[
    "mp3", "flac", "wav", "m4a", "ogg", "opus", "aiff", "ac3", "wma", "mp2", "amr", "dts", "eac3",
    "tta", "wv", "w64", "au", "oga", "spx", "aac", "mka", "thd", "caf", "voc", "adx", "g722",
    "g726", "g726le", "aptx", "aptxhd", "sbc", "awb", "mmf", "ircam", "rso", "latm", "spdif", "pcm",
    "alaw", "ulaw", "f32", "s24", "mlp",
];
pub const CONTAINERS_IMAGE: &[&str] = &[
    "jpeg", "png", "webp", "bmp", "tiff", "gif", "tga", "jp2", "j2k", "jls", "ppm", "pgm", "pbm",
    "pam", "dpx", "pcx", "sgi", "xbm", "ras", "apng", "ico", "fits", "xwd", "ljpeg",
];

pub const RES: &[&str] = &[
    "src",
    "7680 × 4320",
    "3840 × 2160",
    "2560 × 1440",
    "1920 × 1080",
    "1280 × 720",
    "854 × 480",
];
pub const FPS: &[&str] = &[
    "src", "23.976", "24", "25", "29.97", "30", "50", "59.94", "60", "120", "240",
];
pub const PRESETS: &[&str] = &[
    "ultrafast", "superfast", "veryfast", "faster", "fast", "medium", "slow", "slower", "veryslow",
];
pub const PIXFMT: &[&str] = &[
    "yuv420p",
    "yuv420p10le",
    "yuv422p10le",
    "yuv444p10le",
    "p010le",
];
pub const VBR_STEPS: &[&str] = &[
    "1000", "2500", "4000", "6000", "8000", "12000", "20000", "35000", "50000", "80000",
];
pub const ABR_STEPS: &[&str] = &["96", "128", "192", "256", "320", "448", "640"];
pub const SR: &[&str] = &["22050", "44100", "48000", "96000", "192000"];
pub const ADEPTH: &[&str] = &["16", "24", "32"];
pub const LOUD: &[(&str, &str)] = &[
    ("off", "loud.off"),
    ("-14", "-14 LUFS"),
    ("-16", "-16 LUFS"),
    ("-23", "-23 LUFS"),
];
pub const RESAMPLE: &[(&str, &str)] = &[
    ("lanczos", "Lanczos"),
    ("bicubic", "Bicubic"),
    ("nearest", "Nearest"),
    ("area", "Area"),
];
pub const LONG: &[&str] = &["1280", "1920", "2560", "3840", "5120", "7680"];
pub const PCT: &[&str] = &["25", "50", "75", "150", "200"];
pub const HW_IDS: &[&str] = &["nvenc", "qsv", "amf"];

pub fn kind_label(kind: &str) -> &'static str {
    match kind {
        "video" => "kind.video",
        "audio" => "kind.audio",
        "image" => "kind.image",
        _ => "kind.task",
    }
}

pub fn kind_icon(kind: &str) -> &'static str {
    match kind {
        "video" => "film",
        "audio" => "wave",
        "image" => "image",
        _ => "target",
    }
}

pub fn label(fmt: &str) -> String {
    let s = match fmt {
        "mp4" => "MP4", "mkv" => "MKV", "webm" => "WebM", "mov" => "MOV", "avi" => "AVI",
        "m4v" => "M4V", "ts" => "TS", "flv" => "FLV", "wmv" => "WMV", "ogv" => "OGV",
        "3gp" => "3GP", "3g2" => "3G2", "vob" => "VOB", "mpg" => "MPG", "asf" => "ASF",
        "mp3" => "MP3", "flac" => "FLAC", "wav" => "WAV", "m4a" => "M4A", "ogg" => "OGG",
        "opus" => "Opus", "aiff" => "AIFF", "ac3" => "AC-3", "wma" => "WMA", "mp2" => "MP2",
        "amr" => "AMR", "dts" => "DTS", "eac3" => "E-AC-3", "tta" => "TTA", "wv" => "WavPack",
        "w64" => "Wave64", "au" => "AU", "oga" => "OGA", "spx" => "Speex", "aac" => "AAC",
        "mka" => "MKA", "thd" => "TrueHD", "jpeg" => "JPEG", "png" => "PNG", "webp" => "WebP",
        "bmp" => "BMP", "tiff" => "TIFF", "gif" => "GIF", "tga" => "TGA", "jp2" => "JPEG 2000",
        "j2k" => "J2K", "jls" => "JPEG-LS", "ppm" => "PPM", "pgm" => "PGM", "pbm" => "PBM",
        "pam" => "PAM", "dpx" => "DPX", "pcx" => "PCX", "sgi" => "SGI", "xbm" => "XBM",
        "ras" => "RAS", "apng" => "APNG", "m2ts" => "M2TS", "m2v" => "M2V", "m1v" => "M1V",
        "h264" => "H.264", "hevc" => "HEVC", "swf" => "SWF", "nut" => "NUT", "mxf" => "MXF",
        "ivf" => "IVF", "f4v" => "F4V", "rm" => "RM", "wtv" => "WTV", "vcd" => "VCD",
        "svcd" => "SVCD", "mjpg" => "MJPEG", "caf" => "CAF", "voc" => "VOC", "adx" => "ADX",
        "g722" => "G.722", "g726" => "G.726", "g726le" => "G.726 LE", "aptx" => "aptX",
        "aptxhd" => "aptX HD", "sbc" => "SBC", "awb" => "AMR-WB", "mmf" => "MMF",
        "ircam" => "IRCAM", "rso" => "RSO", "latm" => "LOAS/LATM", "spdif" => "S/PDIF",
        "pcm" => "PCM (raw)", "alaw" => "A-law", "ulaw" => "µ-law", "f32" => "F32 (raw)",
        "s24" => "S24 (raw)", "mlp" => "MLP", "ico" => "ICO", "fits" => "FITS", "xwd" => "XWD",
        "ljpeg" => "Lossless JPEG",
        _ => return fmt.to_uppercase(),
    };
    s.to_string()
}

pub fn containers(kind: &str) -> &'static [&'static str] {
    match kind {
        "video" => CONTAINERS_VIDEO,
        "audio" => CONTAINERS_AUDIO,
        _ => CONTAINERS_IMAGE,
    }
}

pub fn is_audio_out(fmt: &str) -> bool {
    CONTAINERS_AUDIO.contains(&fmt)
}

type Codec = (&'static str, &'static str);

pub fn vcodecs(format: &str) -> &'static [Codec] {
    match format {
        "mp4" => &[("h264", "H.264 · libx264"), ("hevc", "HEVC · libx265"), ("av1", "AV1 · libaom-av1")],
        "mkv" => &[("h264", "H.264 · libx264"), ("hevc", "HEVC · libx265"), ("av1", "AV1 · libaom-av1"), ("vp9", "VP9 · libvpx-vp9"), ("prores", "ProRes · prores_ks")],
        "webm" => &[("vp9", "VP9 · libvpx-vp9"), ("av1", "AV1 · libaom-av1")],
        "mov" => &[("h264", "H.264 · libx264"), ("hevc", "HEVC · libx265"), ("prores", "ProRes · prores_ks")],
        "m4v" => &[("h264", "H.264 · libx264"), ("hevc", "HEVC · libx265")],
        "avi" => &[("h264", "H.264 · libx264"), ("hevc", "HEVC · libx265")],
        "ts" => &[("h264", "H.264 · libx264"), ("hevc", "HEVC · libx265"), ("mpeg2", "MPEG-2 · mpeg2video")],
        "flv" => &[("h264", "H.264 · libx264"), ("flv", "FLV1 · Sorenson Spark")],
        "wmv" | "asf" => &[("wmv2", "WMV2 · wmv2"), ("wmv1", "WMV1 · wmv1")],
        "ogv" => &[("theora", "Theora · libtheora")],
        "3gp" | "3g2" => &[("mpeg4", "MPEG-4 · mpeg4")],
        "vob" | "m2ts" | "m2v" | "mxf" | "wtv" | "svcd" => &[("mpeg2", "MPEG-2 · mpeg2video")],
        "mpg" => &[("mpeg2", "MPEG-2 · mpeg2video"), ("mpeg1", "MPEG-1 · mpeg1video")],
        "m1v" | "vcd" => &[("mpeg1", "MPEG-1 · mpeg1video")],
        "h264" | "f4v" => &[("h264", "H.264 · libx264")],
        "hevc" => &[("hevc", "HEVC · libx265")],
        "swf" => &[("flv", "FLV1 · Sorenson Spark")],
        "nut" => &[("h264", "H.264 · libx264"), ("hevc", "HEVC · libx265"), ("vp9", "VP9 · libvpx-vp9"), ("av1", "AV1 · libaom-av1")],
        "ivf" => &[("vp9", "VP9 · libvpx-vp9"), ("av1", "AV1 · libaom-av1")],
        "rm" => &[("rv10", "RealVideo 1.0 · rv10")],
        "mjpg" => &[("mjpeg", "Motion JPEG · mjpeg")],
        _ => &[("h264", "H.264 · libx264")],
    }
}

pub fn acodecs_track(format: &str) -> &'static [Codec] {
    match format {
        "mp4" | "m4v" => &[("aac", "AAC"), ("alac", "ALAC")],
        "mkv" | "nut" => &[("aac", "AAC"), ("flac", "FLAC"), ("opus", "Opus")],
        "webm" => &[("opus", "Opus"), ("vorbis", "Vorbis")],
        "mov" => &[("aac", "AAC"), ("pcm", "PCM 24-bit")],
        "avi" => &[("mp3", "MP3"), ("pcm", "PCM 24-bit")],
        "ts" | "m2ts" => &[("aac", "AAC"), ("ac3", "AC-3"), ("mp2", "MP2")],
        "flv" => &[("aac", "AAC"), ("mp3", "MP3")],
        "wmv" | "asf" => &[("wmav2", "WMA2 · wmav2")],
        "ogv" => &[("vorbis", "Vorbis · libvorbis")],
        "3gp" => &[("aac", "AAC"), ("amr", "AMR-NB")],
        "3g2" => &[("aac", "AAC")],
        "vob" | "mpg" => &[("mp2", "MP2"), ("ac3", "AC-3")],
        "m2v" | "m1v" | "h264" | "hevc" | "ivf" | "mjpg" | "f4v" => &[("aac", "AAC")],
        "swf" => &[("mp3", "MP3")],
        "mxf" => &[("pcm16", "PCM 16-bit")],
        "rm" | "wtv" => &[("ac3", "AC-3")],
        "vcd" => &[("mp2", "MP2")],
        "svcd" => &[("mp2", "MP2"), ("ac3", "AC-3")],
        _ => &[("aac", "AAC")],
    }
}

pub fn acodecs_audio(format: &str) -> &'static [Codec] {
    match format {
        "mp3" => &[("mp3", "MP3 · libmp3lame")],
        "flac" => &[("flac", "FLAC")],
        "wav" => &[("pcm", "PCM")],
        "m4a" => &[("aac", "AAC"), ("alac", "ALAC")],
        "ogg" | "oga" => &[("vorbis", "Vorbis · libvorbis")],
        "opus" => &[("opus", "Opus · libopus")],
        "aiff" => &[("pcm", "PCM")],
        "ac3" => &[("ac3", "AC-3")],
        "wma" => &[("wmav2", "WMA2 · wmav2")],
        "mp2" => &[("mp2", "MP2")],
        "amr" => &[("amr", "AMR-NB · libopencore-amrnb")],
        "dts" => &[("dca", "DTS · dca")],
        "eac3" => &[("eac3", "E-AC-3")],
        "tta" => &[("tta", "TTA (无损)")],
        "wv" => &[("wavpack", "WavPack")],
        "w64" => &[("pcm", "PCM 24-bit")],
        "au" => &[("pcm_be", "PCM 16-bit BE")],
        "spx" => &[("speex", "Speex · libspeex")],
        "aac" => &[("aac", "AAC · ADTS")],
        "mka" => &[("flac", "FLAC"), ("opus", "Opus"), ("vorbis", "Vorbis"), ("aac", "AAC")],
        "thd" => &[("truehd", "TrueHD")],
        "caf" | "ircam" => &[("pcm16", "PCM 16-bit")],
        "voc" | "rso" => &[("pcm_u8", "PCM U8")],
        "adx" => &[("adx", "ADPCM ADX")],
        "g722" => &[("g722", "G.722")],
        "g726" => &[("g726", "G.726")],
        "g726le" => &[("g726le", "G.726 LE")],
        "aptx" => &[("aptx", "aptX")],
        "aptxhd" => &[("aptxhd", "aptX HD")],
        "sbc" => &[("sbc", "SBC")],
        "awb" => &[("awb", "AMR-WB · libvo-amrwbenc")],
        "mmf" => &[("mmf", "ADPCM Yamaha")],
        "latm" => &[("aac", "AAC · LOAS/LATM")],
        "spdif" => &[("ac3", "AC-3 · IEC 61937")],
        "pcm" => &[("pcm16", "PCM 16-bit LE")],
        "alaw" => &[("pcm_alaw", "PCM A-law")],
        "ulaw" => &[("pcm_mulaw", "PCM µ-law")],
        "f32" => &[("pcm_f32le", "PCM 32-bit float")],
        "s24" => &[("pcm_s24le", "PCM 24-bit")],
        "mlp" => &[("mlp", "MLP / TrueHD")],
        _ => &[("mp3", "MP3 · libmp3lame")],
    }
}

pub fn icodecs(format: &str) -> &'static [Codec] {
    match format {
        "jpeg" => &[("mjpeg", "mjpeg")],
        "png" => &[("png", "png")],
        "webp" => &[("libwebp", "libwebp")],
        "bmp" => &[("bmp", "bmp")],
        "tiff" => &[("tiff", "tiff")],
        "gif" => &[("gif", "GIF")],
        "tga" => &[("tga", "TGA")],
        "jp2" => &[("libopenjpeg", "JPEG 2000 · libopenjpeg")],
        "j2k" => &[("jpeg2000", "JPEG 2000 · jpeg2000")],
        "jls" => &[("jpegls", "JPEG-LS · jpegls")],
        "ppm" => &[("ppm", "PPM")],
        "pgm" => &[("pgm", "PGM")],
        "pbm" => &[("pbm", "PBM")],
        "pam" => &[("pam", "PAM")],
        "dpx" => &[("dpx", "DPX")],
        "pcx" => &[("pcx", "PCX")],
        "sgi" => &[("sgi", "SGI")],
        "xbm" => &[("xbm", "XBM")],
        "ras" => &[("sunrast", "Sun Raster")],
        "apng" => &[("apng", "APNG")],
        "ico" => &[("ico", "PNG (ICO)")],
        "fits" => &[("fits", "FITS")],
        "xwd" => &[("xwd", "XWD")],
        "ljpeg" => &[("ljpeg", "Lossless JPEG")],
        _ => &[("mjpeg", "mjpeg")],
    }
}

pub fn ext_kind(ext: &str) -> Option<&'static str> {
    let kind = match ext {
        "mp4" | "mkv" | "mov" | "webm" | "avi" | "m4v" | "ts" | "wmv" | "flv" | "mpg" | "mpeg"
        | "ogv" | "mts" | "m2ts" | "3gp" | "3g2" | "vob" | "asf" | "264" | "265" | "m2v" | "m1v"
        | "swf" | "nut" | "mxf" | "ivf" | "f4v" | "rm" | "rmvb" | "wtv" | "vcd" | "svcd"
        | "mjpg" | "mjpeg" => "video",
        "mp3" | "flac" | "wav" | "aac" | "ogg" | "m4a" | "aiff" | "aif" | "opus" | "wma"
        | "mka" | "ac3" | "dts" | "mp2" | "amr" | "ape" | "caf" | "wv" | "thd" | "eac3" | "tta"
        | "w64" | "au" | "oga" | "spx" | "mlp" | "voc" | "adx" | "g722" | "g726" | "g726le"
        | "aptx" | "aptxhd" | "sbc" | "awb" | "mmf" | "sf" | "rso" | "latm" | "spdif" | "pcm"
        | "alaw" | "ulaw" | "f32" | "s24" => "audio",
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "tif" | "tiff" | "gif" | "tga" | "j2k" | "jp2"
        | "jls" | "j2c" | "ppm" | "pgm" | "pbm" | "pam" | "pnm" | "dpx" | "pcx" | "sgi" | "xbm"
        | "ras" | "apng" | "ico" | "fits" | "xwd" | "ljpg" | "ljpeg" => "image",
        _ => return None,
    };
    Some(kind)
}

// ---------------------------------------------------------------- params

#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    Str(String),
    Num(f64),
    Bool(bool),
}

impl Val {
    pub fn as_str(&self) -> String {
        match self {
            Val::Str(s) => s.clone(),
            Val::Num(n) => fmt_num(*n),
            Val::Bool(b) => b.to_string(),
        }
    }
    pub fn as_f64(&self) -> f64 {
        match self {
            Val::Num(n) => *n,
            Val::Str(s) => s.trim().parse().unwrap_or(0.0),
            Val::Bool(_) => 0.0,
        }
    }
    pub fn as_bool(&self) -> bool {
        matches!(self, Val::Bool(true))
    }
    pub fn is_true(&self) -> bool {
        self.as_bool()
    }
}

/// 同 JS 的数字字符串形式：整数不带小数点。
pub fn fmt_num(n: f64) -> String {
    if n.fract() == 0.0 {
        format!("{}", n as i64)
    } else {
        let s = format!("{:.2}", n);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

pub fn defaults(kind: &str) -> Params {
    let mut p = Params::default();
    match kind {
        "video" => {
            p.format = "mp4".into();
            p.vcodec = "h264".into();
            p.rate = "crf".into();
            p.crf = 22.0;
            p.vbr = "6000".into();
            p.res = "src".into();
            p.scale = "fit".into();
            p.fps = "src".into();
            p.preset = "medium".into();
            p.gop = "src".into();
            p.pixfmt = "src".into();
            p.hw = "auto".into();
            p.acodec = "aac".into();
            p.abr = "192".into();
            p.asr = "src".into();
            p.ch = "src".into();
            p.keepmeta = true;
            p.deint = false;
            p.tonemap = false;
            p.codec = "mp3".into();
            p.mode = "cbr".into();
            p.br = "320".into();
            p.vbrq = 2.0;
            p.sr = "src".into();
            p.depth = "src".into();
            p.loud = "off".into();
        }
        "audio" => {
            p.format = "mp3".into();
            p.codec = "mp3".into();
            p.mode = "cbr".into();
            p.br = "320".into();
            p.vbrq = 2.0;
            p.sr = "src".into();
            p.depth = "src".into();
            p.ch = "src".into();
            p.loud = "off".into();
            p.keepmeta = true;
        }
        _ => {
            p.format = "jpeg".into();
            p.codec = "mjpeg".into();
            p.q = 82.0;
            p.lossless = false;
            p.resize = "src".into();
            p.long = "2560".into();
            p.pct = "50".into();
            p.resample = "lanczos".into();
            p.meta = "keep".into();
        }
    }
    p
}

fn first_codec(list: &[Codec]) -> String {
    list.first().map(|c| c.0.to_string()).unwrap_or_default()
}

fn fits(list: &[Codec], value: &str) -> bool {
    list.iter().any(|c| c.0 == value)
}

pub fn normalize(kind: &str, p: &mut Params) {
    match kind {
        "video" => {
            if is_audio_out(&p.format) {
                let list = acodecs_audio(&p.format);
                if !fits(list, &p.codec) {
                    p.codec = first_codec(list);
                }
                if matches!(p.format.as_str(), "flac" | "wav" | "aiff") {
                    p.mode = "lossless".into();
                } else if p.mode == "lossless" {
                    p.mode = "cbr".into();
                }
            } else {
                let vc = vcodecs(&p.format);
                if !fits(vc, &p.vcodec) {
                    p.vcodec = first_codec(vc);
                }
                let ac = acodecs_track(&p.format);
                if !fits(ac, &p.acodec) {
                    p.acodec = first_codec(ac);
                }
            }
        }
        "audio" => {
            let list = acodecs_audio(&p.format);
            if !fits(list, &p.codec) {
                p.codec = first_codec(list);
            }
            if matches!(p.format.as_str(), "flac" | "wav" | "aiff") {
                p.mode = "lossless".into();
            } else if p.mode == "lossless" {
                p.mode = "cbr".into();
            }
        }
        _ => {
            let list = icodecs(&p.format);
            if !fits(list, &p.codec) {
                p.codec = first_codec(list);
            }
            if matches!(p.format.as_str(), "png" | "tiff" | "bmp" | "gif" | "tga") {
                p.lossless = true;
            }
        }
    }
}

pub fn get(p: &Params, key: &str) -> Val {
    match key {
        "format" => Val::Str(p.format.clone()),
        "keepmeta" => Val::Bool(p.keepmeta),
        "vcodec" => Val::Str(p.vcodec.clone()),
        "rate" => Val::Str(p.rate.clone()),
        "crf" => Val::Num(p.crf),
        "vbr" => Val::Str(p.vbr.clone()),
        "res" => Val::Str(p.res.clone()),
        "scale" => Val::Str(p.scale.clone()),
        "fps" => Val::Str(p.fps.clone()),
        "preset" => Val::Str(p.preset.clone()),
        "gop" => Val::Str(p.gop.clone()),
        "pixfmt" => Val::Str(p.pixfmt.clone()),
        "hw" => Val::Str(p.hw.clone()),
        "acodec" => Val::Str(p.acodec.clone()),
        "abr" => Val::Str(p.abr.clone()),
        "asr" => Val::Str(p.asr.clone()),
        "ch" => Val::Str(p.ch.clone()),
        "deint" => Val::Bool(p.deint),
        "tonemap" => Val::Bool(p.tonemap),
        "codec" => Val::Str(p.codec.clone()),
        "mode" => Val::Str(p.mode.clone()),
        "br" => Val::Str(p.br.clone()),
        "vbrq" => Val::Num(p.vbrq),
        "sr" => Val::Str(p.sr.clone()),
        "depth" => Val::Str(p.depth.clone()),
        "loud" => Val::Str(p.loud.clone()),
        "q" => Val::Num(p.q),
        "lossless" => Val::Bool(p.lossless),
        "resize" => Val::Str(p.resize.clone()),
        "long" => Val::Str(p.long.clone()),
        "pct" => Val::Str(p.pct.clone()),
        "resample" => Val::Str(p.resample.clone()),
        "meta" => Val::Str(p.meta.clone()),
        "srcSr" => Val::Str(p.src_sr.clone()),
        "srcPixFmt" => Val::Str(p.src_pix_fmt.clone()),
        "srcSampleFmt" => Val::Str(p.src_sample_fmt.clone()),
        "srcChannels" => Val::Num(p.src_channels as f64),
        "metaTitle" => Val::Str(p.meta_title.clone()),
        "metaArtist" => Val::Str(p.meta_artist.clone()),
        "metaAlbum" => Val::Str(p.meta_album.clone()),
        "metaYear" => Val::Str(p.meta_year.clone()),
        "metaGenre" => Val::Str(p.meta_genre.clone()),
        "metaTrack" => Val::Str(p.meta_track.clone()),
        "metaComment" => Val::Str(p.meta_comment.clone()),
        _ => Val::Str(String::new()),
    }
}

pub fn set(p: &mut Params, key: &str, val: Val) {
    match key {
        "format" => p.format = val.as_str(),
        "keepmeta" => p.keepmeta = val.as_bool(),
        "vcodec" => p.vcodec = val.as_str(),
        "rate" => p.rate = val.as_str(),
        "crf" => p.crf = val.as_f64(),
        "vbr" => p.vbr = val.as_str(),
        "res" => p.res = val.as_str(),
        "scale" => p.scale = val.as_str(),
        "fps" => p.fps = val.as_str(),
        "preset" => p.preset = val.as_str(),
        "gop" => p.gop = val.as_str(),
        "pixfmt" => p.pixfmt = val.as_str(),
        "hw" => p.hw = val.as_str(),
        "acodec" => p.acodec = val.as_str(),
        "abr" => p.abr = val.as_str(),
        "asr" => p.asr = val.as_str(),
        "ch" => p.ch = val.as_str(),
        "deint" => p.deint = val.as_bool(),
        "tonemap" => p.tonemap = val.as_bool(),
        "codec" => p.codec = val.as_str(),
        "mode" => p.mode = val.as_str(),
        "br" => p.br = val.as_str(),
        "vbrq" => p.vbrq = val.as_f64(),
        "sr" => p.sr = val.as_str(),
        "depth" => p.depth = val.as_str(),
        "loud" => p.loud = val.as_str(),
        "q" => p.q = val.as_f64(),
        "lossless" => p.lossless = val.as_bool(),
        "resize" => p.resize = val.as_str(),
        "long" => p.long = val.as_str(),
        "pct" => p.pct = val.as_str(),
        "resample" => p.resample = val.as_str(),
        "meta" => p.meta = val.as_str(),
        "metaTitle" => p.meta_title = val.as_str(),
        "metaArtist" => p.meta_artist = val.as_str(),
        "metaAlbum" => p.meta_album = val.as_str(),
        "metaYear" => p.meta_year = val.as_str(),
        "metaGenre" => p.meta_genre = val.as_str(),
        "metaTrack" => p.meta_track = val.as_str(),
        "metaComment" => p.meta_comment = val.as_str(),
        _ => {}
    }
}

/// 数值型参数的键集合（对应原 JS 的 NUMERIC）。
pub fn is_numeric_key(key: &str) -> bool {
    matches!(key, "crf" | "vbrq" | "q")
}
