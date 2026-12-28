use std::{
    io::Write,
    process::{Command, Stdio},
};
#[test]
#[ignore]
fn session() {
    let dir = std::env::var("D").unwrap();
    let mut p = Command::new(env!("CARGO_BIN_EXE_keyboard"))
        .args([
            "interactive",
            "--exact",
            "--data",
            &dir,
            "--config",
            "policy.conf",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin
        .take()
        .unwrap()
        .write_all(b"zb\n:n\n:p\n:convert\nwirm\n:ban\nwmgi\n:e\nbkzzf\n:q\n")
        .unwrap();
    let out = p.wait_with_output().unwrap();
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    assert_eq!(s.matches("= 明 日月 (AB)").count(), 2);
    for expected in [
        "6. ",
        "1. 國",
        "沒有候選",
        "= 鷄 月大竹日火 (BKHAF)",
        "Wildcard",
    ] {
        assert!(s.contains(expected), "{s}")
    }
    let out = Command::new(env!("CARGO_BIN_EXE_keyboard"))
        .args(["query", "wirm", "--exact", "--explain", "--data", &dir])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    assert!(s.contains("衍生自=Some('國')") && s.contains("generation: 5"));
}
#[test]
#[ignore]
fn keys() {
    let dir = std::env::var("D").unwrap();
    let mut p = Command::new(env!("CARGO_BIN_EXE_keyboard"))
        .args(["interactive", "--data", &dir, "--config", "policy.conf"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin
        .take()
        .unwrap()
        .write_all(b":keys anmk Tab gi Space\n:keys functoin Enter\n:keys functoin Tab\n:q\n")
        .unwrap();
    let out = p.wait_with_output().unwrap();
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    for text in ["明天", "去", "functoin", "function "] {
        assert!(s.contains(&format!("commit: {text:?}")), "{s}")
    }
}
