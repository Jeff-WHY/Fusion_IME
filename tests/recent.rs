use keyboard::{Key::*, *};
fn sample(path: &std::path::Path) -> Session {
    let mut s = Session::new(
        Forms::parse("國\t国", Some("国\t國")).unwrap(),
        Config::default(),
    )
    .unwrap();
    s.add(
        "cangjie",
        "zh",
        Dictionary::parse("[DATA]\na 明\nb 国\nc 天\nd 日", "漢字\t倉頡碼\t標註", "").unwrap(),
    );
    s.enable_recent(path.into(), "明天\t1200\n明日\t1100\n明国\t1050");
    s
}
#[test]
fn stored_and_filtered() {
    let dir = std::env::temp_dir().join(format!("recent-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("recent.tsv");
    let mut s = sample(&path);
    assert!(!path.exists());
    s.key(Letter('a'));
    assert_eq!(s.key(Space).commit, "明");
    assert_eq!(s.overlay().unwrap().0, ["天", "日", "国"]);
    assert_eq!(s.key(Alt(2)).commit, "日");
    s.key(Letter('a'));
    s.key(Space);
    assert_eq!(s.key(Tab).commit, "日");
    s.key(Letter('b'));
    s.key(Tab);
    s.key(Blur);
    let raw = std::fs::read_to_string(dir.join("recent.tsv.v2")).unwrap();
    assert!(raw.contains("明\t日"));
    let mut s = sample(&path);
    s.configure("ban=true".parse().unwrap()).unwrap();
    s.key(Recent);
    assert!(!s.overlay().unwrap().0.contains(&"国".to_string()));
    s.key(Esc);
    s.configure("hide.b.国=true".parse().unwrap()).unwrap();
    s.key(Recent);
    assert_eq!(s.overlay().unwrap().0[0], "国");
    s.configure("language.zh=false".parse().unwrap()).unwrap();
    assert!(s.key(Enter).pass);
    assert_eq!(
        raw,
        std::fs::read_to_string(dir.join("recent.tsv.v2")).unwrap()
    );
    s.configure(Config::default()).unwrap();
    s.key(Recent);
    assert_eq!(s.key(Enter).commit, "国");
    s.key(Letter('a'));
    s.key(Tab);
    assert!(s.key(Number(2)).pass);
    assert!(s.overlay().is_none());
    s.key(Letter('a'));
    s.key(Tab);
    assert!(s.key(Space).pass);
    assert!(s.overlay().is_none());
    std::fs::remove_file(dir.join("recent.tsv.v2")).unwrap();
    std::fs::remove_dir(dir).unwrap()
}

#[test]
fn ram_chinese_predictions_filter_and_reset() {
    let mut s = sample(std::path::Path::new("unused"));
    s.enable_session_recent("明天\t1200\n明日\t1100");
    s.replace("a");
    s.prepare_edit(1, |s| s.key(Space)).unwrap();
    assert!(s.overlay().is_none());
    assert!(s.confirm_edit(1));
    assert_eq!(s.overlay().unwrap().0, ["天", "日"]);
    s.prepare_edit(2, |s| s.key(Alt(2))).unwrap();
    assert!(s.confirm_edit(2));
    s.replace("a");
    s.key(Space);
    assert_eq!(s.overlay().unwrap().0[0], "日");
    s.key(Blur);
    assert!(s.key(Tab).pass);
    s.replace("a");
    s.prepare_edit(3, |s| s.key(Space)).unwrap();
    s.configure("language.zh=false".parse().unwrap()).unwrap();
    assert!(!s.confirm_edit(3));
    assert!(s.overlay().is_none());
    s.disable_recent();
    assert!(s.key(Recent).pass);
}

#[test]
fn session_memory_reweights_only_confirmed_pairs() {
    let mut s = sample(std::path::Path::new("unused"));
    s.enable_session_recent("明天\t1200\n明日\t1100");
    for id in 1..=3 {
        s.replace("a");
        s.key(Space);
        s.prepare_edit(id, |s| s.key(Alt(2))).unwrap();
        s.abort_edit();
    }
    s.replace("a");
    s.key(Space);
    assert_eq!(s.overlay().unwrap().0[0], "天");
    s.prepare_edit(4, |s| s.key(Alt(2))).unwrap();
    assert!(s.confirm_edit(4));
    s.replace("a");
    s.key(Space);
    assert_eq!(s.overlay().unwrap().0[0], "日");
    s.enable_session_recent("");
    s.replace("a");
    s.key(Enter);
    assert!(s.overlay().is_none());
    assert!(s.key(Recent).pass);
}
