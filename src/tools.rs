use std::path::{Path, PathBuf};
use std::process::Command;

mod embed {
    include!(concat!(env!("OUT_DIR"), "/runtime_embed.rs"));
}

#[derive(Clone)]
pub struct Tools {
    pub ffmpeg: PathBuf,
    pub ffprobe: PathBuf,
    pub version: String,
}

fn bin_name(name: &str) -> String {
    if cfg!(windows) {
        format!("{}.exe", name)
    } else {
        name.to_string()
    }
}

/// Returns the folder that contains the running `flux` executable.
fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()
        .map(|p| p.to_path_buf())
}

/// A folder is usable only when we can actually create a file inside it.
/// The folder itself is created first so a fresh `runtime` subdirectory works.
fn dir_writable(dir: &Path) -> bool {
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(format!(".flux_writable_{}", std::process::id()));
    match std::fs::write(&probe, b"") {
        Ok(()) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

/// The app data base folder: the folder containing `Flux.exe` when it is
/// writable, otherwise the application cache directory. `runtime` and `config`
/// are created as two sibling folders directly inside it.
pub fn data_dir(fallback: &Path) -> PathBuf {
    if let Some(dir) = exe_dir() {
        if dir_writable(&dir) {
            return dir;
        }
    }
    fallback.to_path_buf()
}

/// The runtime folder that holds ffmpeg/ffprobe. It sits beside the `config`
/// folder (not inside it) and travels with the executable.
pub fn runtime_dir(fallback: &Path) -> PathBuf {
    let target = data_dir(fallback).join("runtime");
    let _ = std::fs::create_dir_all(&target);
    target
}

/// Resolves the bundled ffmpeg/ffprobe pair, unpacking the embedded copies on
/// first launch into the shared `runtime` folder next to the executable.
pub fn ensure(fallback: &Path) -> Result<Tools, String> {
    let primary = runtime_dir(fallback);
    match unpack(&primary) {
        Ok(set) => Ok(set),
        Err(err) => {
            let alt = fallback.join("runtime");
            if alt != primary {
                if let Ok(set) = unpack(&alt) {
                    return Ok(set);
                }
            }
            Err(err)
        }
    }
}

fn unpack(dir: &Path) -> Result<Tools, String> {
    let ffmpeg = resolve("ffmpeg", embed::FFMPEG, dir)?;
    let ffprobe = resolve("ffprobe", embed::FFPROBE, dir)?;
    let version = version_of(&ffmpeg);
    Ok(Tools {
        ffmpeg,
        ffprobe,
        version,
    })
}

fn resolve(name: &str, data: &[u8], dir: &Path) -> Result<PathBuf, String> {
    if !data.is_empty() {
        let _ = std::fs::create_dir_all(dir);
        let target = dir.join(bin_name(name));
        let stale = std::fs::metadata(&target)
            .map(|m| m.len() != data.len() as u64)
            .unwrap_or(true);
        if stale {
            let tmp = dir.join(format!("{}.tmp", name));
            std::fs::write(&tmp, data).map_err(|e| format!("runtime write failed: {}", e))?;
            let _ = std::fs::remove_file(&target);
            std::fs::rename(&tmp, &target).map_err(|e| format!("runtime rename failed: {}", e))?;
        }
        return Ok(target);
    }

    if let Some(p) = beside_exe(name) {
        return Ok(p);
    }
    if let Some(p) = on_path(name) {
        return Ok(p);
    }
    Err(format!("{} is missing", bin_name(name)))
}

fn beside_exe(name: &str) -> Option<PathBuf> {
    let dir = exe_dir()?;
    for candidate in [
        dir.join(bin_name(name)),
        dir.join("runtime").join(bin_name(name)),
        dir.join("bin").join(bin_name(name)),
    ] {
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn on_path(name: &str) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH")?;
    for part in std::env::split_paths(&paths) {
        let candidate = part.join(bin_name(name));
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn version_of(ffmpeg: &Path) -> String {
    let mut cmd = Command::new(ffmpeg);
    cmd.arg("-version");
    hide_window(&mut cmd);
    match cmd.output() {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout);
            let first = text.lines().next().unwrap_or("").trim().to_string();
            first
                .strip_prefix("ffmpeg version ")
                .map(|rest| rest.split_whitespace().next().unwrap_or(rest).to_string())
                .unwrap_or(first)
        }
        Err(_) => String::new(),
    }
}

#[cfg(windows)]
pub fn hide_window(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
pub fn hide_window(_cmd: &mut Command) {}
