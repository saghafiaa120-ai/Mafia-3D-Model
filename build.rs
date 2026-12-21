use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=assets/frequency.ico");
    println!("cargo:rerun-if-changed=assets/windows.rc");
    if env::var("TARGET").unwrap() == "x86_64-pc-windows-gnu" {
        let object = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("frequency-res.o");
        let status = Command::new("windres")
            .args([
                "-I",
                "assets",
                "-i",
                "assets/windows.rc",
                "-O",
                "coff",
                "-o",
            ])
            .arg(&object)
            .status()
            .expect("Windows GNU build requires MinGW windres on PATH");
        assert!(
            status.success(),
            "Failed to compile Windows application resources"
        );
        println!("cargo:rustc-link-arg={}", object.display());
    }
}
