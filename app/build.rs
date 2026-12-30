use std::{env, path::PathBuf, process::Command};
fn main() {
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("app.res");
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=Dadbazip.ico");
    assert!(Command::new("rc.exe")
        .args(["/nologo", "/fo"])
        .arg(&output)
        .arg("app.rc")
        .status()
        .expect("Use x64 Native Tools Command Prompt")
        .success());
    println!("cargo:rustc-link-arg-bins={}", output.display());
}
