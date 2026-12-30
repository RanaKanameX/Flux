use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::sync::watch;

use crate::ffargs;
use crate::tools::Tools;

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Spec {
    pub id: String,
    pub input: String,
    pub kind: String,
    pub duration: f64,
    pub output_dir: String,
    pub naming: String,
    pub conflict: String,
    pub params: ffargs::Params,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobEvent {
    pub id: String,
    pub status: String,
    pub progress: f64,
    pub out: String,
    pub path: String,
    pub err: String,
}

pub type Emit = Arc<dyn Fn(JobEvent) + Send + Sync>;

fn event(spec: &Spec, status: &str, progress: f64, out: &str, path: &str, err: &str) -> JobEvent {
    JobEvent {
        id: spec.id.clone(),
        status: status.to_string(),
        progress,
        out: out.to_string(),
        path: path.to_string(),
        err: err.to_string(),
    }
}

fn output_path(spec: &Spec) -> Result<PathBuf, String> {
    let input = Path::new(&spec.input);
    let fallback = input.parent().map(|p| p.to_path_buf());
    let dir = if spec.output_dir.trim().is_empty() {
        fallback.unwrap_or_else(|| PathBuf::from("."))
    } else {
        PathBuf::from(&spec.output_dir)
    };
    std::fs::create_dir_all(&dir).map_err(|e| format!("无法创建输出目录：{}", e))?;
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "output".to_string());
    let base = if spec.naming == "suffix" {
        format!("{}_flux", stem)
    } else {
        stem
    };
    let ext = ffargs::ext_for(&spec.params.format);
    let mut candidate = dir.join(format!("{}.{}", base, ext));
    if spec.conflict != "overwrite" {
        let mut n = 2;
        while candidate.exists() {
            candidate = dir.join(format!("{} ({}).{}", base, n, ext));
            n += 1;
            if n > 999 {
                break;
            }
        }
    }
    Ok(candidate)
}

fn parse_time(value: &str) -> f64 {
    let mut secs = 0.0;
    let mut parts = value.trim().split(':');
    if let (Some(h), Some(m), Some(s)) = (parts.next(), parts.next(), parts.next()) {
        let h: f64 = h.parse().unwrap_or(0.0);
        let m: f64 = m.parse().unwrap_or(0.0);
        let s: f64 = s.parse().unwrap_or(0.0);
        secs = h * 3600.0 + m * 60.0 + s;
    }
    secs
}

fn last_error(raw: &str) -> String {
    let line = raw
        .lines()
        .rev()
        .map(|l| l.trim())
        .find(|l| !l.is_empty() && !l.starts_with("frame="))
        .unwrap_or("转换失败");
    let mut text = line.to_string();
    if let Some(idx) = text.find(": ") {
        if text.starts_with('[') || text.to_ascii_lowercase().contains("error") {
            text = text[idx + 2..].to_string();
        }
    }
    if text.chars().count() > 160 {
        text = text.chars().take(160).collect::<String>() + "…";
    }
    text
}

pub async fn run(tools: Tools, spec: Spec, mut cancel: watch::Receiver<bool>, emit: Emit) {
    let target = match output_path(&spec) {
        Ok(p) => p,
        Err(err) => {
            emit(event(&spec, "failed", 0.0, "", "", &err));
            return;
        }
    };

    let args = ffargs::build(&spec.kind, &spec.params);
    let mut cmd = tokio::process::Command::new(&tools.ffmpeg);
    cmd.arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-nostats")
        .arg("-progress")
        .arg("pipe:1")
        .arg("-y")
        .arg("-i")
        .arg(&spec.input)
        .args(&args)
        .arg(&target)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    #[cfg(windows)]
    {
        cmd.creation_flags(0x0800_0000);
    }

    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(err) => {
            emit(event(
                &spec,
                "failed",
                0.0,
                "",
                "",
                &format!("无法启动 FFmpeg：{}", err),
            ));
            return;
        }
    };

    let stderr = child.stderr.take();
    let err_task = tokio::spawn(async move {
        let mut buf = String::new();
        if let Some(stderr) = stderr {
            let mut reader = BufReader::new(stderr);
            let _ = reader.read_to_string(&mut buf).await;
        }
        buf
    });

    let mut cancelled = false;
    let mut last_sent = -100.0_f64;

    if let Some(stdout) = child.stdout.take() {
        let mut lines = BufReader::new(stdout).lines();
        loop {
            tokio::select! {
                line = lines.next_line() => {
                    match line {
                        Ok(Some(text)) => {
                            if let Some(value) = text.strip_prefix("out_time=") {
                                if spec.duration > 0.0 {
                                    let progress =
                                        (parse_time(value) / spec.duration * 100.0).clamp(0.0, 99.0);
                                    if progress - last_sent >= 0.8 {
                                        last_sent = progress;
                                        emit(event(&spec, "running", progress, "", "", ""));
                                    }
                                }
                            }
                        }
                        _ => break,
                    }
                }
                changed = cancel.changed() => {
                    if changed.is_ok() && *cancel.borrow() {
                        cancelled = true;
                        let _ = child.kill().await;
                        break;
                    }
                }
            }
        }
    }

    let status = child.wait().await;
    let stderr_text = err_task.await.unwrap_or_default();

    if cancelled {
        let _ = std::fs::remove_file(&target);
        emit(event(&spec, "cancelled", 0.0, "", "", ""));
        return;
    }

    let ok = status.map(|s| s.success()).unwrap_or(false);
    if ok {
        let name = target
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        emit(event(
            &spec,
            "done",
            100.0,
            &name,
            &target.to_string_lossy(),
            "",
        ));
    } else {
        let _ = std::fs::remove_file(&target);
        emit(event(&spec, "failed", 0.0, "", "", &last_error(&stderr_text)));
    }
}
