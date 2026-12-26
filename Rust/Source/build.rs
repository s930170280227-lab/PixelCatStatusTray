use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=PixelCatStatus.ico");
    println!("cargo:rerun-if-changed=icon.rc");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let (tool, file) = if env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc" {
        let file = out.join("icon.res");
        let mut cmd = Command::new("rc.exe");
        cmd.arg("/fo").arg(&file).arg("icon.rc");
        (cmd, file)
    } else {
        let file = out.join("icon.o");
        let mut cmd = Command::new("windres.exe");
        cmd.args(["-i", "icon.rc", "-O", "coff", "-o"]).arg(&file);
        (cmd, file)
    };
    let mut cmd = tool;
    if cmd.status().is_ok_and(|s| s.success()) {
        println!("cargo:rustc-link-arg={}", file.display());
    } else {
        println!("cargo:warning=No Windows resource compiler available, skipping EXE icon");
    }
}
