use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/logo.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let assets = manifest.join("assets");
    let rc_file = assets.join("app.rc");
    if !rc_file.is_file() {
        return;
    }
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let out_res = out_dir.join("app_icon.res");
        let rc_exe = std::env::var_os("RC")
            .map(PathBuf::from)
            .filter(|path| path.is_file())
            .or_else(find_rc_exe);
        let Some(rc) = rc_exe else {
            println!("cargo:warning=rc.exe not found; executable icon resource skipped");
            return;
        };
        let status = Command::new(&rc)
            .arg("/nologo")
            .arg("/fo")
            .arg(&out_res)
            .arg("app.rc")
            .current_dir(&assets)
            .status();
        match status {
            Ok(status) if status.success() && out_res.is_file() => {
                println!("cargo:rustc-link-arg-bins={}", out_res.display());
            }
            _ => println!("cargo:warning=rc.exe failed; executable icon resource skipped"),
        }
    } else {
        let out_obj = out_dir.join("app_icon.o");
        if let Ok(status) = Command::new("windres")
            .arg("-i")
            .arg("app.rc")
            .arg("-o")
            .arg(&out_obj)
            .current_dir(&assets)
            .status()
        {
            if status.success() && out_obj.is_file() {
                println!("cargo:rustc-link-arg-bins={}", out_obj.display());
            }
        }
    }
}

/// Locates rc.exe in the Windows SDK (newest installed kit and SDK version first).
fn find_rc_exe() -> Option<PathBuf> {
    let kits = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut versions: Vec<PathBuf> = std::fs::read_dir(&kits)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    versions.sort();
    for version in versions.into_iter().rev() {
        for arch in ["x64", "x86", "arm64"] {
            let candidate = version.join(arch).join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}
