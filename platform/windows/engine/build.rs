use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=../protocol/pipe.h");
    println!("cargo:rerun-if-changed=server.cpp");
    if env::var_os("CARGO_FEATURE_TSF_PIPE").is_none() { return; }
    assert_eq!(env::var("TARGET").unwrap(), "x86_64-pc-windows-msvc");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut cl = Command::new("cl.exe");
    let features = env::var("CARGO_CFG_TARGET_FEATURE").unwrap_or_default();
    let crt = if features.split(',').any(|f| f == "crt-static") { "/MT" } else { "/MD" };
    cl.args(["/nologo", "/std:c++17", "/EHsc", "/W4", crt, "/c", "server.cpp"]);
    if env::var_os("CARGO_FEATURE_CI_PIPE").is_some() { cl.arg("/DFUSION_PIPE_TEST"); }
    assert!(cl.arg(format!("/Fo{}", out.join("server.obj").display())).status().unwrap().success());
    println!("cargo:rustc-link-arg={}", out.join("server.obj").display());
    println!("cargo:rustc-link-lib=advapi32");
}
