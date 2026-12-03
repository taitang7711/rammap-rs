use std::path::PathBuf;
use std::process::Command;

fn windres() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("WINDRES") {
        let p = PathBuf::from(p);
        if p.exists() {
            return Some(p);
        }
    }
    for name in ["windres.exe", "x86_64-w64-mingw32-windres.exe", "windres"] {
        if Command::new(name).arg("--version").output().map(|o| o.status.success()).unwrap_or(false) {
            return Some(PathBuf::from(name));
        }
    }
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for rel in [
        "../toolchain/mingw/mingw64/bin/windres.exe",
        "toolchain/mingw/mingw64/bin/windres.exe",
    ] {
        let p = here.join(rel);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/rammap.rc");
    println!("cargo:rerun-if-changed=assets/rammap.ico");
    println!("cargo:rerun-if-env-changed=RAMMAP_NO_ICON");
    println!("cargo:rerun-if-env-changed=WINDRES");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    if std::env::var("RAMMAP_NO_ICON").is_ok() {
        return;
    }
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("rammap_res.o");
    let Some(wr) = windres() else {
        println!("cargo:warning=windres not found, icon resource skipped");
        return;
    };
    let status = Command::new(&wr)
        .arg("--codepage=1258")
        .args(["--input", "assets/rammap.rc", "--output"])
        .arg(&out)
        .args(["--output-format=coff"])
        .status();
    match status {
        Ok(s) if s.success() => println!("cargo:rustc-link-arg={}", out.display()),
        _ => println!("cargo:warning=windres failed, icon resource skipped"),
    }
}
