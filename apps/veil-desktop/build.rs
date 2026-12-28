use std::{env, path::PathBuf, process::Command};
fn main() {
    println!(
        "cargo:rustc-env=VEIL_TARGET={}",
        env::var("TARGET").unwrap()
    );
    if env::var_os("CARGO_CFG_WINDOWS").is_none() {
        return;
    }
    for file in ["app.manifest", "../../assets/veil.ico", "veil.rc"] {
        println!("cargo:rerun-if-changed={file}")
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let res = out.join("veil.res");
    let obj = out.join("veil.obj");
    let native = cfg!(windows);
    assert!(
        Command::new(if native { "rc.exe" } else { "llvm-rc" })
            .arg("/fo")
            .arg(&res)
            .arg("veil.rc")
            .status()
            .unwrap()
            .success()
    );
    assert!(
        Command::new(if native { "cvtres.exe" } else { "llvm-cvtres" })
            .arg("/machine:x64")
            .arg(format!("/out:{}", obj.display()))
            .arg(res)
            .status()
            .unwrap()
            .success()
    );
    println!("cargo:rustc-link-arg-bin=veil-desktop={}", obj.display());
}
