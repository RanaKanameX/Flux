use serde::Serialize;
use std::path::Path;
use std::process::Command;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub path: String,
    pub name: String,
    pub ext: String,
    pub kind: String,
    pub size: f64,
    pub dur: f64,
    pub dim: String,
    /// 音轨采样率（Hz），无音轨时为空
    pub sample_rate: String,
    /// 首个视频流的像素格式
    pub pix_fmt: String,
    /// 音轨声道数
    pub channels: u32,
    /// 音轨采样格式（用于推断位深）
    pub sample_fmt: String,
    pub tags: Tags,
}

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tags {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub year: String,
    pub genre: String,
    pub track: String,
    pub comment: String,
}

const IMAGE_EXT: &[&str] = &[
    "jpg", "jpeg", "png", "webp", "bmp", "tif", "tiff", "gif", "tga", "j2k", "jp2", "jls",
    "j2c", "ppm", "pgm", "pbm", "pam", "pnm", "dpx", "pcx", "sgi", "xbm", "ras", "apng",
    "ico", "fits", "xwd", "ljpg", "ljpeg",
];
const AUDIO_EXT: &[&str] = &[
    "mp3", "flac", "wav", "m4a", "aac", "ogg", "opus", "aif", "aiff", "wma",
    "mka", "ac3", "dts", "mp2", "amr", "ape", "caf", "wv", "thd", "eac3",
    "tta", "w64", "au", "oga", "spx", "mlp", "adts", "caf", "voc", "adx", "g722", "g726",
    "g726le", "aptx", "aptxhd", "sbc", "awb", "mmf", "sf", "rso", "latm", "spdif", "pcm",
    "alaw", "ulaw", "f32", "s24",
];

pub fn kind_of(path: &Path) -> Option<&'static str> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if IMAGE_EXT.contains(&ext.as_str()) {
        return Some("image");
    }
    if AUDIO_EXT.contains(&ext.as_str()) {
        return Some("audio");
    }
    if ext.is_empty() {
        return None;
    }
    Some("video")
}

pub fn probe(ffprobe: &Path, path: &Path) -> Result<Entry, String> {
    let kind = kind_of(path).ok_or_else(|| "unsupported file".to_string())?;
    let mut cmd = Command::new(ffprobe);
    cmd.args(["-v", "error", "-print_format", "json", "-show_format", "-show_streams"])
        .arg(path);
    crate::tools::hide_window(&mut cmd);
    let out = cmd.output().map_err(|e| format!("ffprobe failed: {}", e))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    let json: serde_json::Value =
        serde_json::from_slice(&out.stdout).map_err(|e| format!("ffprobe json: {}", e))?;

    let fmt = json.get("format");
    let mut dur = fmt
        .and_then(|f| f.get("duration"))
        .and_then(|d| d.as_str())
        .and_then(|d| d.parse::<f64>().ok())
        .unwrap_or(0.0);
    let mut bytes = fmt
        .and_then(|f| f.get("size"))
        .and_then(|d| d.as_str())
        .and_then(|d| d.parse::<f64>().ok())
        .unwrap_or(0.0);
    if bytes <= 0.0 {
        bytes = std::fs::metadata(path).map(|m| m.len() as f64).unwrap_or(0.0);
    }

    let mut width = 0u64;
    let mut height = 0u64;
    let mut stream_kind = "";
    let mut sample_rate = String::new();
    let mut pix_fmt = String::new();
    let mut sample_fmt = String::new();
    let mut channels = 0u32;
    if let Some(streams) = json.get("streams").and_then(|s| s.as_array()) {
        for stream in streams {
            let ty = stream.get("codec_type").and_then(|v| v.as_str()).unwrap_or("");
            if ty == "video" && width == 0 {
                width = stream.get("width").and_then(|v| v.as_u64()).unwrap_or(0);
                height = stream.get("height").and_then(|v| v.as_u64()).unwrap_or(0);
                stream_kind = "video";
                if pix_fmt.is_empty() {
                    pix_fmt = json_str(stream.get("pix_fmt"));
                }
                if dur <= 0.0 {
                    dur = stream
                        .get("duration")
                        .and_then(|d| d.as_str())
                        .and_then(|d| d.parse::<f64>().ok())
                        .unwrap_or(0.0);
                }
            } else if ty == "audio" && stream_kind.is_empty() {
                stream_kind = "audio";
                if dur <= 0.0 {
                    dur = stream
                        .get("duration")
                        .and_then(|d| d.as_str())
                        .and_then(|d| d.parse::<f64>().ok())
                        .unwrap_or(0.0);
                }
            }
            // 源音频属性独立于 stream_kind 读取，供「保持原始」模式做能力降级
            if ty == "audio" && sample_rate.is_empty() {
                sample_rate = json_str(stream.get("sample_rate"));
                sample_fmt = json_str(stream.get("sample_fmt"));
                channels = stream.get("channels").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
            }
        }
    }

    let kind = match kind {
        "video" if stream_kind == "audio" => "audio",
        other => other,
    };

    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_uppercase())
        .unwrap_or_default();

    Ok(Entry {
        path: path.to_string_lossy().to_string(),
        name,
        ext,
        kind: kind.to_string(),
        size: (bytes / 1_048_576.0 * 10.0).round() / 10.0,
        dur: (dur * 10.0).round() / 10.0,
        dim: if width > 0 && height > 0 {
            format!("{} × {}", width, height)
        } else {
            String::new()
        },
        sample_rate,
        pix_fmt,
        channels,
        sample_fmt,
        tags: read_tags(&json),
    })
}

/// ffprobe 中部分数值字段可能是字符串或数字，统一读成字符串。
fn json_str(v: Option<&serde_json::Value>) -> String {
    match v {
        Some(x) if x.is_string() => x.as_str().unwrap_or("").to_string(),
        Some(x) => x.as_u64().map(|n| n.to_string()).unwrap_or_default(),
        None => String::new(),
    }
}

fn tag_str<'a>(tags: &'a serde_json::Value, keys: &[&str]) -> String {
    for key in keys {
        if let Some(v) = tags.get(*key).and_then(|v| v.as_str()) {
            let v = v.trim();
            if !v.is_empty() {
                return v.to_string();
            }
        }
    }
    String::new()
}

fn read_tags(json: &serde_json::Value) -> Tags {
    let empty = serde_json::Value::Null;
    let tags = json
        .pointer("/format/tags")
        .unwrap_or(&empty);
    Tags {
        title: tag_str(tags, &["title"]),
        artist: tag_str(tags, &["artist", "album_artist"]),
        album: tag_str(tags, &["album"]),
        year: tag_str(tags, &["date", "year"]),
        genre: tag_str(tags, &["genre"]),
        track: tag_str(tags, &["track", "disc"]),
        comment: tag_str(tags, &["comment", "description"]),
    }
}
