use keyboard::{Key::*, *};
fn fixture(config: &str) -> Session {
    let mut s = Session::new(Forms::parse("", None).unwrap(), config.parse().unwrap()).unwrap();
    let d = Dictionary::parse("[DATA]\nab 明\nx 更\ny 新\na 日", "漢字\t倉頡碼\t標註", "").unwrap();
    s.add(
        "cangjie",
        "zh",
        Chinese::new(d, "更新\t8000", "...").unwrap(),
    );
    s.add(
        "english",
        "en",
        English::parse("hello 4000000\nfirmware 3000000\nq 2000000").unwrap(),
    );
    s.enable_session_recent("明天\t4000\n明日\t3000\n更新q明\t1500");
    s
}
#[test]
fn matrix() {
    for scope in ["chinese_only", "all_languages"] {
        for shortcut in ["shift", "none"] {
            for tab in [true, false] {
                let cfg = format!(
                    "prediction.shortcut_scope={scope}\nprediction.shortcut={shortcut}\nprediction.tab={tab}"
                );
                for (q, lang, word) in [
                    ("ab", "zh", "天"),
                    ("xy", "zh", "firmware "),
                    ("hello", "en", "world "),
                    ("firmware", "en", "版本"),
                ] {
                    let mut s = fixture(&cfg);
                    s.replace(q);
                    assert!(s.key(Tab).learn);
                    s.key(Shift);
                    let snap = s.prediction_snapshot().unwrap();
                    assert_eq!(snap.source_language, Some(lang));
                    assert_eq!(snap.tab, tab);
                    assert_eq!(
                        snap.permits_number(1),
                        shortcut == "shift" && (lang == "zh" || scope == "all_languages")
                    );
                    assert!(!snap.permits_number(5));
                    let rev = snap.revision;
                    assert!(s.select_prediction(rev, 5).is_none());
                    let k = s.click_key(rev, 0).unwrap();
                    assert_eq!(s.key(k).commit, word);
                    assert!(s.select_prediction(rev, 1).is_none());
                    s.replace(q);
                    s.key(Space);
                    let e = s.key(Tab);
                    assert_eq!(e.pass, !tab);
                    assert_eq!(e.commit, if tab { word } else { "" });
                }
            }
        }
    }
}
#[test]
fn ack_abort_and_stale() {
    let mut s = fixture("");
    s.replace("ab");
    s.prepare_edit(1, |s| s.key(Number(1))).unwrap();
    assert!(s.prediction_snapshot().is_none());
    assert!(s.key(Tab).pass);
    assert!(!s.confirm_edit(2));
    assert!(s.confirm_edit(1));
    assert!(!s.confirm_edit(1));
    let rev = s.prediction_snapshot().unwrap().revision;
    s.prepare_edit(2, |s| s.select_prediction(rev, 2).unwrap())
        .unwrap();
    s.abort_edit();
    assert!(!s.confirm_edit(2));
    assert!(s.select_prediction(rev, 2).is_none());
    s.key(Recent);
    assert_eq!(s.overlay().unwrap().0, ["明"]);
    assert!(s.prediction_snapshot().is_none());
    assert_eq!(s.key(Enter).commit, "明");
    for k in [Space, Number(1), Left, Up, Down, Right, Enter, Esc, Blur] {
        s.replace("hello");
        s.key(Tab);
        let rev = s.revision();
        let e = s.key(k);
        assert_eq!(e.pass, !matches!(k, Esc | Blur));
        assert!(!e.learn);
        assert!(s.select_prediction(rev, 1).is_none())
    }
    s.replace("ab");
    s.key(Enter);
    assert!(s.prediction_snapshot().is_none());
    s.mock_predictions(&["天"]);
    assert!(!s.prediction_snapshot().unwrap().permits_number(1));
    assert!(s.key(Tab).pass);
    s.replace("ab");
    s.key(Tab);
    s.set_private(true);
    assert!(s.prediction_snapshot().is_none());
    assert!(s.key(Tab).pass)
}
#[test]
fn composite() {
    let mut s = fixture("");
    s.replace("xyq");
    let idx = s
        .results()
        .items
        .iter()
        .position(|c| c.primary.text == "更新")
        .unwrap();
    s.select(s.revision(), idx);
    assert!(s.prediction_snapshot().is_none());
    s.key(Tab);
    let p = s.prediction_snapshot().unwrap();
    assert_eq!(p.source_language, Some("en"));
    assert!(!p.permits_number(1));
}
#[test]
fn strict_config() {
    assert_eq!(
        Config::default().prediction,
        "".parse::<Config>().unwrap().prediction
    );
    for line in [
        "prediction.tab=off",
        "prediction.shortcut=alt",
        "prediction.shortcut_scope=all",
        "prediction.tab=true\nprediction.tab=false",
    ] {
        assert!(line.parse::<Config>().is_err())
    }
}
#[test]
fn delayed_prediction_ack_and_rejection() {
    let mut s = fixture("");
    s.replace("ab");
    s.key(Tab);
    let old = s.revision();
    s.key(Shift);
    assert!(s.select_prediction(old, 1).is_none());
    let rev = s.revision();
    assert_eq!(
        s.prepare_edit(10, |s| s.select_prediction(rev, 1).unwrap())
            .unwrap()
            .commit,
        "天"
    );
    assert!(s.prediction_snapshot().is_none());
    assert!(s.confirm_edit(10));
    assert!(!s.confirm_edit(10));
    s.key(Recent);
    assert_eq!(s.overlay().unwrap().0, ["天", "明"]);
    s.key(Esc);
    s.replace("hello");
    s.prepare_edit(11, |s| s.key(Tab));
    s.key(Blur);
    assert!(!s.confirm_edit(11));
    assert!(s.overlay().is_none());
    s.replace("hello");
    s.prepare_edit(12, |s| s.key(Tab));
    s.key(Esc);
    assert!(!s.confirm_edit(12));
    s.key(Recent);
    assert_eq!(s.overlay().unwrap().0, ["天", "明"]);
}
