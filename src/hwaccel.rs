//! 硬件加速能力探测与编码器参数模板。
//!
//! 探测与实际转换共用同一套编码器 / 速率控制 / 像素格式参数，
//! 保证「探测通过」与「真实转码可用」是同一件事。
//! 每个候选方案都会留下实测明细（含 ffmpeg 报错），界面据此解释
//! 「自动」为什么选中了某个方案。

use serde::Serialize;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// 一个可用的硬件编码方案。
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Scheme {
    pub id: String,
    pub label: String,
    pub h264: bool,
    pub hevc: bool,
}

/// 单个候选方案的实测明细，用于向用户解释探测结果。
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProbeDetail {
    pub id: String,
    pub label: String,
    /// 是否通过全部必需测试（CRF 与码率两种速率控制模式）
    pub ok: bool,
    pub crf: bool,
    pub bitrate: bool,
    pub hevc: bool,
    /// 失败原因（ffmpeg stderr 摘要或超时说明），成功时为空
    pub reason: String,
}

/// 探测结果。available=false 时 best 为空、schemes 为空，但 details 仍保留全部实测信息。
#[derive(Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HwInfo {
    pub available: bool,
    pub best: String,
    pub schemes: Vec<Scheme>,
    pub details: Vec<ProbeDetail>,
}

/// 候选顺序即「自动」的优先级：NVENC > Intel QSV > AMD AMF。
const CANDIDATES: &[(&str, &str)] = &[
    ("nvenc", "NVIDIA NVENC"),
    ("qsv", "Intel QSV"),
    ("amf", "AMD AMF"),
];

pub fn encoder(id: &str, hevc: bool) -> Option<&'static str> {
    match (id, hevc) {
        ("nvenc", false) => Some("h264_nvenc"),
        ("nvenc", true) => Some("hevc_nvenc"),
        ("qsv", false) => Some("h264_qsv"),
        ("qsv", true) => Some("hevc_qsv"),
        ("amf", false) => Some("h264_amf"),
        ("amf", true) => Some("hevc_amf"),
        _ => None,
    }
}

/// 硬件编码器必须转换到的像素格式。
pub fn pix_fmt(id: &str) -> &'static str {
    match id {
        "qsv" => "nv12",
        _ => "yuv420p",
    }
}

/// 速率控制参数（探测与实际转换共用）。
/// 返回 [key, value, key, value, ...] 形式，便于直接追加到 ffmpeg 参数。
pub fn rate_args(id: &str, crf: i32, bitrate_k: &str, bitrate_mode: bool) -> Vec<String> {
    let mut a: Vec<String> = Vec::new();
    match id {
        "nvenc" => {
            if bitrate_mode {
                a.push("-b:v".into());
                a.push(format!("{}k", bitrate_k));
            } else {
                a.extend([
                    "-rc".into(),
                    "vbr".into(),
                    "-cq".into(),
                    crf.to_string(),
                    "-b:v".into(),
                    "0".into(),
                ]);
            }
        }
        "qsv" => {
            if bitrate_mode {
                a.push("-b:v".into());
                a.push(format!("{}k", bitrate_k));
            } else {
                a.push("-qscale:v".into());
                a.push(crf.to_string());
            }
        }
        "amf" => {
            if bitrate_mode {
                a.push("-b:v".into());
                a.push(format!("{}k", bitrate_k));
            } else {
                a.extend([
                    "-rc".into(),
                    "cqp".into(),
                    "-qp_i".into(),
                    crf.to_string(),
                    "-qp_p".into(),
                    crf.to_string(),
                    "-qp_b".into(),
                    crf.to_string(),
                ]);
            }
        }
        _ => {}
    }
    a
}

/// 取 ffmpeg stderr 的最后一行作为失败摘要。
fn err_digest(text: &str) -> String {
    let line = text
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("encoder init failed")
        .trim();
    let mut s: String = line.chars().take(160).collect();
    if line.chars().count() > 160 {
        s.push('…');
    }
    if s.is_empty() {
        s = "encoder init failed".to_string();
    }
    s
}

/// 用一帧 128×128 的黑场实测该编码器能否初始化并编码成功。
/// 返回 (是否成功, 失败原因)。首次初始化 NVENC/CUDA 可能较慢，超时放宽到 15 秒；
/// 所有输出丢弃，避免驱动异常时把启动流程卡住。
fn can_encode(
    ffmpeg: &Path,
    id: &str,
    hevc: bool,
    crf: i32,
    bitrate_k: &str,
    bitrate_mode: bool,
) -> (bool, String) {
    let enc = match encoder(id, hevc) {
        Some(v) => v,
        None => return (false, "unsupported encoder".to_string()),
    };
    let mut cmd = Command::new(ffmpeg);
    cmd.arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-f")
        .arg("lavfi")
        .arg("-i")
        .arg("color=c=black:s=128x128:r=1")
        .arg("-frames:v")
        .arg("1")
        .arg("-c:v")
        .arg(enc)
        .arg("-pix_fmt")
        .arg(pix_fmt(id))
        .args(rate_args(id, crf, bitrate_k, bitrate_mode))
        .arg("-f")
        .arg("null")
        .arg("-")
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    crate::tools::hide_window(&mut cmd);

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return (false, format!("spawn failed: {}", e)),
    };
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return (false, "probe timed out (15 s), encoder init too slow".to_string());
                }
                std::thread::sleep(Duration::from_millis(40));
            }
            Err(e) => return (false, format!("wait failed: {}", e)),
        }
    }
    match child.wait_with_output() {
        Ok(out) => {
            if out.status.success() {
                (true, String::new())
            } else {
                (false, err_digest(&String::from_utf8_lossy(&out.stderr)))
            }
        }
        Err(e) => (false, format!("read output failed: {}", e)),
    }
}

/// 逐个实测候选方案。CRF 与码率两种模式都能编码的方案才算可用。
pub fn probe(ffmpeg: &Path) -> HwInfo {
    let mut info = HwInfo::default();
    for &(id, label) in CANDIDATES {
        let (crf_ok, crf_err) = can_encode(ffmpeg, id, false, 23, "6000", false);
        let (br_ok, br_err) = can_encode(ffmpeg, id, false, 23, "6000", true);
        let ok = crf_ok && br_ok;
        // 只有方案本身可用才额外测 HEVC，避免失败方案多等一轮超时
        let hevc = if ok {
            can_encode(ffmpeg, id, true, 23, "6000", false).0
        } else {
            false
        };
        let reason = if ok {
            String::new()
        } else if !crf_ok {
            crf_err
        } else {
            br_err
        };
        info.details.push(ProbeDetail {
            id: id.to_string(),
            label: label.to_string(),
            ok,
            crf: crf_ok,
            bitrate: br_ok,
            hevc,
            reason,
        });
        if ok {
            info.schemes.push(Scheme {
                id: id.to_string(),
                label: label.to_string(),
                h264: true,
                hevc,
            });
        }
    }
    info.available = !info.schemes.is_empty();
    if info.available {
        info.best = info.schemes[0].id.clone();
    }
    info
}
