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
    assert_eq!(s.matches("= 明 日月 (AB)").count(), 3); // 首頁、翻回及切換轉換後重新顯示
    for expected in [
        "[總排名 6]",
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
        .write_all(b":keys anmk 2 gi Space\n:keys functoin Enter\n:keys functoin Tab\n:q\n")
        .unwrap();
    let out = p.wait_with_output().unwrap();
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    for text in ["明天", "去", "functoin", "function "] {
        assert!(s.contains(&format!("commit: {text:?}")), "{s}")
    }
}
#[test]
fn help_and_invalid_query() {
    let run = |q: &str| {
        Command::new(env!("CARGO_BIN_EXE_keyboard"))
            .args(["query", q])
            .output()
            .unwrap()
    };
    let help = run("--help");
    assert!(help.status.success());
    assert!(
        String::from_utf8(help.stdout)
            .unwrap()
            .contains("--english-first")
    );
    assert!(!run("zb3").status.success())
}
#[test]
#[ignore]
fn beginner() {
    let d = std::env::var("D").unwrap();
    let mut p = Command::new(env!("CARGO_BIN_EXE_keyboard"))
        .args([
            "interactive",
            "--english-first",
            "--config",
            "policy.conf",
            "--data",
            &d,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin
        .take()
        .unwrap()
        .write_all(b"my\n:n\n:shift\n1\nwirm\n:ban\n2\n:keys Esc ab Tab 6\n:help\n:q\n")
        .unwrap();
    let out = p.wait_with_output().unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    let turns: Vec<_> = text.split("輸入> ").collect();
    assert!(turns[1].contains("1. my\n"));
    for i in [2, 3] {
        assert!(turns[i].contains("1. myers  [總排名 6]"))
    }
    assert!(turns[4].contains("commit: \"myers \""));
    assert!(turns[6].contains("2. 㽣"));
    assert!(turns[7].contains("commit: \"㽣\""));
    assert!(!turns[8].contains("commit:"));
    assert!(turns[9].contains("小寫 z"));
}
