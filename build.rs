use std::path::{Path, PathBuf};

fn main() {
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let windows = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    let mut code = String::new();
    for (name, file) in [("FFMPEG", "ffmpeg.exe"), ("FFPROBE", "ffprobe.exe")] {
        let path = Path::new("assets/bin").join(file);
        if path.exists() && windows {
            let abs = path.canonicalize().expect("canonicalize runtime asset");
            code.push_str(&format!(
                "pub static {}: &[u8] = include_bytes!({:?});\n",
                name, abs
            ));
        } else {
            code.push_str(&format!("pub static {}: &[u8] = &[];\n", name));
        }
    }
    std::fs::write(out_dir.join("runtime_embed.rs"), code).expect("write runtime_embed.rs");
    println!("cargo:rerun-if-changed=assets/bin/ffmpeg.exe");
    println!("cargo:rerun-if-changed=assets/bin/ffprobe.exe");

    if windows {
        let res = embed_resource::compile("icons/flux.rc", embed_resource::NONE);
        res.manifest_optional().expect("compile Windows resources");
        println!("cargo:rerun-if-changed=icons/flux.rc");
        println!("cargo:rerun-if-changed=icons/icon.ico");
    }
}
