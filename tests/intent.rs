use keyboard::{Key::*, *};
fn fixture() -> Session {
    let mut s = Session::new(Forms::parse("", None).unwrap(), Config::default()).unwrap();
    s.add(
        "english",
        "en",
        English::parse("hello 3000000\nworld 2000000\nmy 5000000\nusb 10000000").unwrap(),
    );
    s.add(
        "cangjie",
        "zh",
        Dictionary::parse(
            "[DATA]\nmy 下\nmy 甲\nmy 乙\nmy 丙\nmy 丁\nmy 戊\nmy 己",
            "漢字\t倉頡碼\t標註",
            "",
        )
        .unwrap(),
    );
    s
}
#[test]
fn raw() {
    let mut s = fixture();
    for k in [Space, Tab, Enter, Number(3)] {
        s.replace("USB");
        assert!(s.results().items.is_empty());
        let e = s.key(k);
        assert!(e.pass && !e.learn);
        assert_eq!(e.commit, "USB");
        assert!(s.overlay().is_none())
    }
    s.replace("H");
    assert!(s.results().items.is_empty());
    s.key(Letter('e'));
    assert!(!s.results().items.is_empty());
    s.key(Backspace);
    assert!(s.results().items.is_empty());
}
#[test]
fn clicks() {
    let mut s = fixture();
    s.replace("my");
    let old = s.revision();
    for _ in 0..5 {
        s.key(Down);
    }
    assert_eq!(s.click_key(old, 1), None);
    let t = s.results().items[6].primary.text.clone();
    let k = s.click_key(s.revision(), 1).unwrap();
    assert_eq!(s.key(k).commit, t);
    s.mock_predictions(&["one", "two"]);
    let r = s.revision();
    let k = s.click_key(r, 1).unwrap();
    assert_eq!(s.key(k).commit, "two");
    assert!(s.click_key(r, 1).is_none())
}
#[test]
fn deferred() {
    let mut s = fixture();
    s.configure("deferred_space=true".parse().unwrap()).unwrap();
    let mut a = Spacing::default();
    for k in [Tab, Space, Number(1)] {
        s.replace("hello");
        assert_eq!(a.key(&mut s, k, None).commit, "hello");
        for ch in ['?', '!'] {
            let (e, d) = a.punctuation(&mut s, ch, None);
            assert!(!d && !e.pass);
            assert_eq!(e.commit, ch.to_string())
        }
        assert_eq!(a.key(&mut s, Letter('w'), None).commit, " ");
        s.replace("world");
        assert_eq!(a.key(&mut s, Tab, None).commit, "world");
        assert_eq!(a.key(&mut s, Backspace, None), Event::default());
        assert!(a.key(&mut s, Backspace, None).pass)
    }
    s.replace("hello");
    a.key(&mut s, Tab, None);
    assert!(a.punctuation(&mut s, '，', None).0.pass);
    assert_eq!(a.key(&mut s, Letter('m'), None).commit, "");
    s.replace("hello");
    a.key(&mut s, Tab, None);
    a.key(&mut s, Blur, None);
    assert_eq!(a.key(&mut s, Letter('w'), None).commit, "");
}
#[test]
#[ignore]
fn rc1() {
    let mut s = Session::load(std::env::var("D").unwrap().as_ref(), Config::default()).unwrap();
    for (q, a, b) in [
        ("my", "下", "my"),
        ("mks", "功", "功"),
        ("thsi", "𦳰", "this"),
        ("wirm", "國", "國"),
        ("funcition", "function", "function"),
        ("phqm", "性", "性"),
        ("abmk", "明天", "明天"),
        ("anmk", "𨳨", "𨳨"),
    ] {
        s.replace(q);
        let list = |s: &Session| {
            s.results()
                .items
                .iter()
                .map(|c| c.primary.text.clone())
                .collect::<Vec<_>>()
        };
        let zh = list(&s);
        assert_eq!(zh[0], a, "{q}");
        s.key(Shift);
        let en = list(&s);
        assert_eq!(en[0], b, "{q}");
        assert_eq!(zh[2..], en[2..]);
        s.key(Blur);
        assert!(s.config().english_first);
        s.key(Shift);
    }
}
#[test]
fn phrase_and_correction() {
    let mut s = Session::new(Forms::parse("", None).unwrap(), Config::default()).unwrap();
    let d = Dictionary::parse("[DATA]\nfunc 功\nition 能", "漢字\t倉頡碼\t標註", "").unwrap();
    s.add(
        "cangjie",
        "zh",
        Chinese::new(d, "功能\t100", "...").unwrap(),
    );
    s.add(
        "english",
        "en",
        English::parse("function 93878887").unwrap(),
    );
    s.replace("funcition");
    assert_eq!(s.results().items[0].primary.text, "功能");
    s.key(Shift);
    assert_eq!(s.results().items[0].primary.text, "function");
    assert_eq!(s.results().items[1].primary.text, "功能")
}
#[test]
fn context_tail() {
    let root = std::env::temp_dir().join(format!("rc3-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let p = root.join("recent.tsv");
    let mut s = fixture();
    s.enable_recent(p.clone(), "");
    s.replace("my");
    let pos = |s: &Session| {
        s.results()
            .items
            .iter()
            .position(|c| c.primary.text == "乙")
            .unwrap()
    };
    let n = pos(&s);
    s.focus_item(n);
    s.key(Tab);
    s.replace("my");
    s.key(Tab);
    s.replace("my");
    let n = pos(&s);
    s.focus_item(n);
    s.key(Tab);
    s.replace("my");
    s.key(Tab);
    s.replace("my");
    assert_eq!(s.results().items[0].primary.text, "下");
    assert_eq!(s.results().items[1].primary.text, "my");
    assert_eq!(s.results().items[pos(&s)].primary.adjustment, 14);
    s.key(Shift);
    assert_eq!(s.results().items[0].primary.text, "my");
    s.key(Blur);
    s.replace("my");
    assert_eq!(s.results().items[pos(&s)].primary.adjustment, 8);
    std::fs::remove_file(root.join("recent.tsv.v2")).unwrap();
    std::fs::remove_dir(root).unwrap()
}
#[test]
fn pending_prediction() {
    let mut s = fixture();
    s.configure("deferred_space=true".parse().unwrap()).unwrap();
    let mut a = Spacing::default();
    s.replace("hello");
    a.key(&mut s, Tab, None);
    s.mock_predictions(&["world "]);
    assert_eq!(a.key(&mut s, Tab, None).commit, " world");
    let e = a.key(&mut s, Space, None);
    assert!(!e.pass);
    assert_eq!(e.commit, " ");
    assert!(a.key(&mut s, Space, None).pass);
    let mut s = fixture();
    s.replace("my");
    s.key(Shift);
    let first = s.results().items[0].primary.text.clone();
    s.key(Esc);
    s.replace("my");
    assert_eq!(s.results().items[0].primary.text, first)
}
#[test]
fn preview() {
    let mut s = fixture();
    s.configure("deferred_space=true".parse().unwrap()).unwrap();
    let mut a = Spacing::default();
    s.replace("hello");
    a.key(&mut s, Space, None);
    assert!(a.preview());
    let e = a.key(&mut s, Letter('B'), None);
    assert_eq!(e.commit, " ");
    assert_eq!(s.input(), "B");
    assert!(!a.preview());
    let e = a.key(&mut s, Space, None);
    assert!(e.pass);
    assert_eq!(e.commit, "B");
    s.replace("hello");
    let c = Context {
        text: "a keyboard",
        cursor: 1,
        anchor: 1,
        focus: 1,
    };
    let e = a.key(&mut s, Tab, Some(c));
    assert_eq!(e.commit, "hello");
    assert!(!a.preview());
    assert_eq!(a.key(&mut s, Space, None), Event::default());
}
#[test]
fn explicit_first_is_not_default() {
    let mut s = fixture();
    for (keys, expected) in [
        (vec![Down, Shift, Shift], "my "),
        (vec![Down, Up, Shift], "下"),
        (vec![Shift], "my "),
    ] {
        s.configure(Config::default()).unwrap();
        s.replace("my");
        for k in keys {
            s.key(k);
        }
        assert_eq!(s.key(Space).commit, expected)
    }
}
#[test]
fn identifiers_are_not_replaced() {
    let mut s = fixture();
    for input in ["heLLoX", "myID", "OpenAI", "iOS"] {
        s.replace(input);
        let e = s.key(Space);
        assert_eq!(e.commit, input);
        assert!(e.pass && !e.learn)
    }
    s.replace("heLLo");
    assert_eq!(s.key(Tab).commit, "heLLo ")
}

#[test]
fn deferred_ram_ack_only() {
    let mut s = fixture();
    s.enable_session_recent("");
    s.replace("hello");
    assert_eq!(s.prepare_edit(1, |s| s.key(Space)).unwrap().commit, "hello ");
    assert!(s.overlay().is_none());
    assert!(!s.confirm_edit(2));
    assert!(s.prepare_edit(2, |s| s.key(Tab)).is_none());
    s.abort_edit();
    assert!(!s.confirm_edit(1));
    assert!(s.key(Recent).pass);
    s.replace("hello");
    s.prepare_edit(3, |s| s.key(Space)).unwrap();
    assert!(s.confirm_edit(3));
    assert!(!s.confirm_edit(3));
    assert_eq!(s.overlay().unwrap().0[0], "world");
    assert_eq!(s.prepare_edit(4, |s| s.key(Tab)).unwrap().commit, "world ");
    s.set_private(true);
    assert!(!s.confirm_edit(4));
    s.set_private(false);
    s.key(Recent);
    assert_eq!(s.overlay().unwrap().0, ["hello"]);
    s.enable_session_recent("");
    assert!(s.key(Recent).pass);
}

#[test]
fn deferred_provider_callback_once() {
    use std::{cell::Cell, rc::Rc};
    struct Counter(Dictionary, Rc<Cell<usize>>);
    impl Provider for Counter {
        fn can_handle(&self, input: &str) -> bool {
            self.0.can_handle(input)
        }
        fn query(&mut self, input: &str) -> Vec<Path> {
            let mut paths = self.0.query(input);
            for path in &mut paths {
                path.callback_id = Some(42);
            }
            paths
        }
        fn on_select(&mut self, id: u64) {
            assert_eq!(id, 42);
            self.1.set(self.1.get() + 1);
        }
    }
    let calls = Rc::new(Cell::new(0));
    let mut s = Session::new(Forms::parse("", None).unwrap(), Config::default()).unwrap();
    let dict = Dictionary::parse("[DATA]\nab 明", "漢字\t倉頡碼\t標註", "").unwrap();
    s.add("cangjie", "zh", Counter(dict, calls.clone()));
    for id in 1..=2 {
        s.replace("ab");
        assert_eq!(s.prepare_edit(id, |s| s.key(Tab)).unwrap().commit, "明");
        assert_eq!(calls.get(), 0);
        if id == 1 {
            s.abort_edit();
        }
    }
    assert!(s.confirm_edit(2));
    assert!(!s.confirm_edit(2));
    assert_eq!(calls.get(), 1);
}

#[test]
fn prediction_permission_matrix() {
    let mut s = fixture();
    s.enable_session_recent("下雨\t8000\n下次\t5000");
    for scope in ["chinese_only", "all_languages"] {
        for modifier in ["shift", "none"] {
            for tab in [true, false] {
                s.configure_prediction(&format!("prediction.shortcut_scope={scope}\nprediction.shortcut={modifier}\nprediction.tab={tab}")).unwrap();
                for (code, lang) in [("my", "zh"), ("hello", "en")] {
                    s.replace(code);
                    s.prepare_edit(1, |s| s.key(Tab)).unwrap();
                    assert!(s.prediction_snapshot().is_none());
                    assert!(s.confirm_edit(1));
                    let view = s.prediction_snapshot().unwrap();
                    assert_eq!(view.source_language,Some(lang));
                    assert_eq!(view.tab,tab);
                    for n in 1..=5 {
                        assert_eq!(view.permits_number(n), n<=view.slots && modifier=="shift" && (lang=="zh" || scope=="all_languages"));
                    }
                    let rev=view.revision;
                    assert_eq!(s.key(Tab).pass,!tab);
                    s.key(Blur);
                    assert!(s.prediction_key(rev,1).is_none());
                }
            }
        }
    }
    assert!(s.configure_prediction("prediction.shortcut=alt").is_err());
}
