use keyboard::{Key::*, *};
fn ctx(t: &str) -> Context<'_> {
    let n = t.chars().count();
    Context {
        text: t,
        cursor: n,
        anchor: n,
        focus: 1,
    }
}
fn fixture() -> Session {
    let mut s = Session::new(Forms::parse("", None).unwrap(), Config::default()).unwrap();
    s.add("english","en",English::parse("quickly 9000\nworking 10000\nworked 9000\naction 1000\nfunction 4000\nion 5000\nin 8000\nupdated 5000\nupdate 4000\nworkers 3000\nwords 2000").unwrap());
    s.add(
        "cangjie",
        "zh",
        Dictionary::parse(
            "[DATA]\nly 补\ned 沐\ns 尸\nd 木\nab 明",
            "漢字\t倉頡碼\t標註",
            "",
        )
        .unwrap(),
    );
    s
}
fn type_in(s: &mut Session, a: &mut Spacing, c: Option<Context<'_>>, part: &str) {
    for ch in part.chars() {
        let e = if ch == '\'' {
            a.punctuation(s, ch, c).0
        } else {
            a.key(s, Letter(ch), c)
        };
        assert_eq!(e, Event::default())
    }
}
#[test]
fn collisions() {
    let mut s = fixture();
    let mut a = Spacing::default();
    let mut errors = vec![];
    for (prefix, part) in [
        ("quick", "ly"),
        ("work", "ing"),
        ("work", "ed"),
        ("act", "ion"),
        ("func", "tion"),
    ] {
        let c = Some(ctx(prefix));
        type_in(&mut s, &mut a, c, part);
        let got = s.results().items.first().map(|x| x.primary.text.clone());
        let e = a.key(&mut s, Tab, c);
        if e.commit != format!("{part} ") || got != Some(format!("{prefix}{part}")) {
            errors.push((prefix, part, got, e))
        }
    }
    assert!(errors.is_empty(), "{errors:?}")
}
const CASES: &str = include_str!("../research/r7.tsv");
fn replay(s: &mut Session, full: bool) {
    let mut hits = 0;
    let mut missing = std::collections::BTreeSet::new();
    for deferred in [false, true] {
        let mut cfg = s.config().clone();
        cfg.deferred = deferred;
        s.configure(cfg).unwrap();
        for line in CASES.lines() {
            let mut fields = line.split('\t');
            let id = fields.next().unwrap();
            let l = fields.next().unwrap();
            let part = fields.next().unwrap();
            let word = fields.next().unwrap();
            for key in [Tab, Space] {
                let mut a = Spacing::default();
                let c = Some(ctx(l));
                s.key(Blur);
                type_in(s, &mut a, c, part);
                let p = s.results().items.first().map(|c| &c.primary);
                if full && (id == "R7m" || word == "microcontroller") {
                    assert!(p.is_none_or(|p| p.match_type != Match::Continuation));
                    missing.insert(word);
                    let e = a.key(s, key, c);
                    println!("missing {line} {deferred} {key:?} {:?}", e.commit);
                    continue;
                }
                let p = p.unwrap_or_else(|| panic!("{line}"));
                assert_eq!(
                    (&*p.text, p.match_type, p.consumed_length),
                    (word, Match::Continuation, part.len()),
                    "{line}"
                );
                let rev = s.revision();
                let e = a.key(s, key, c);
                assert!(e.learn && !e.pass);
                assert_eq!(
                    format!("{l}{}", e.commit),
                    format!("{word}{}", if deferred { "" } else { " " })
                );
                assert_eq!(a.preview(), deferred);
                assert_eq!(s.input(), "");
                assert_eq!(s.select(rev, 0), Event::default());
                hits += 1;
            }
        }
    }
    println!("hits={hits} missing={missing:?}");
    assert_eq!(hits, if full { 164 } else { 184 })
}
#[test]
fn all_rows() {
    let dict = CASES
        .lines()
        .map(|l| format!("{} 100", l.split('\t').next_back().unwrap().to_lowercase()))
        .collect::<Vec<_>>()
        .join("\n");
    let mut s = Session::new(Forms::parse("", None).unwrap(), Config::default()).unwrap();
    s.add("english", "en", English::parse(&dict).unwrap());
    replay(&mut s, false)
}
#[test]
#[ignore]
fn pinned() {
    let mut s = Session::load(std::env::var("D").unwrap().as_ref(), Config::default()).unwrap();
    replay(&mut s, true);
    for (prefix, part) in [
        ("update", "ed"),
        ("run", "ing"),
        ("make", "ing"),
        ("happy", "ly"),
        ("study", "ed"),
        ("study", "s"),
        ("USB", "ab"),
    ] {
        for key in [Tab, Space] {
            s.key(Blur);
            let mut a = Spacing::default();
            let c = Some(ctx(prefix));
            type_in(&mut s, &mut a, c, part);
            assert!(
                !s.results()
                    .items
                    .iter()
                    .any(|x| x.primary.match_type == Match::Continuation)
            );
            if prefix == "USB" {
                assert!(s.results().items.iter().any(|x| x.primary.text == "明"))
            }
            let e = a.key(&mut s, key, c);
            println!("ordinary {prefix}+{part} {key:?} {:?}", e.commit);
        }
    }
}
#[test]
fn boundaries() {
    for key in [Tab, Space] {
        for deferred in [false, true] {
            for (prefix, suffix, part) in [("work", "s", "er"), ("update", " ", "d")] {
                let mut s = fixture();
                let mut a = Spacing::default();
                s.configure(format!("deferred_space={deferred}").parse().unwrap())
                    .unwrap();
                let t = format!("{prefix}{suffix}");
                let c = Some(Context {
                    text: &t,
                    ..ctx(prefix)
                });
                type_in(&mut s, &mut a, c, part);
                assert_eq!(
                    s.results().items[0].primary.text,
                    format!("{prefix}{part}{}", suffix.trim())
                );
                let e = a.key(&mut s, key, c);
                assert_eq!(e.commit, part);
                assert!(!a.preview())
            }
        }
    }
}
#[test]
fn fallback() {
    for key in [Tab, Space] {
        let mut s = fixture();
        s.configure("deferred_space=true".parse().unwrap()).unwrap();
        let mut a = Spacing::default();
        s.replace("update");
        assert_eq!(a.key(&mut s, Tab, None).commit, "update");
        assert!(a.preview());
        a.key(&mut s, Backspace, None);
        type_in(&mut s, &mut a, None, "d");
        assert_eq!(s.results().items[0].primary.text, "updated");
        let e = a.key(&mut s, key, None);
        assert_eq!(e.commit, if key == Tab { "d" } else { "d " });
        assert!(!a.preview());
    }
}
#[test]
fn negative() {
    for (l, q) in [
        ("", "d"),
        ("", "s"),
        ("詞", "s"),
        ("word ", "s"),
        ("USB", "ab"),
        ("update", "ed"),
        ("run", "ing"),
        ("make", "ing"),
        ("happy", "ly"),
        ("study", "ed"),
        ("study", "s"),
    ] {
        for key in [Tab, Space] {
            let mut s = fixture();
            let mut a = Spacing::default();
            let c = Some(ctx(l));
            type_in(&mut s, &mut a, c, q);
            assert!(
                s.results()
                    .items
                    .iter()
                    .all(|c| c.primary.match_type != Match::Continuation)
            );
            if q == "ab" {
                assert_eq!(s.results().items[0].primary.text, "明")
            }
            a.key(&mut s, key, c);
        }
    }
    for after in [
        None,
        Some(ctx("move")),
        Some(Context {
            focus: 2,
            ..ctx("update")
        }),
        Some(Context {
            anchor: 2,
            ..ctx("update")
        }),
    ] {
        let mut s = fixture();
        let mut a = Spacing::default();
        type_in(&mut s, &mut a, Some(ctx("update")), "d");
        let old = s.revision();
        assert_eq!(a.key(&mut s, Tab, after), Event::default());
        assert_eq!(s.select(old, 0), Event::default());
        assert_eq!(s.input(), "d");
        assert_eq!(s.results().items[0].primary.text, "木")
    }
}
#[test]
fn controls() {
    let c = Some(ctx("update"));
    for (key, text) in [(Enter, "d"), (Esc, ""), (Number(1), "d "), (Blur, "")] {
        let mut s = fixture();
        let mut a = Spacing::default();
        type_in(&mut s, &mut a, c, "d");
        assert_eq!(s.results().items[1].primary.text, "木");
        let e = a.key(&mut s, key, c);
        assert_eq!(e.commit, text);
        assert_eq!(e.learn, key == Number(1))
    }
    for config in [
        "language.en=false",
        "provider.english=false",
        "pin.d.木=1",
        "hide.d.updated=true",
    ] {
        let mut s = fixture();
        s.configure(config.parse().unwrap()).unwrap();
        let mut a = Spacing::default();
        type_in(&mut s, &mut a, c, "d");
        assert_eq!(s.results().items[0].primary.text, "木")
    }
}
#[test]
fn navigation_and_preview() {
    let mut s = fixture();
    let mut a = Spacing::default();
    let c = Some(ctx("update"));
    type_in(&mut s, &mut a, c, "d");
    a.key(&mut s, Down, c);
    a.key(&mut s, Shift, c);
    assert_eq!(a.key(&mut s, Space, c).commit, "木");
    type_in(&mut s, &mut a, c, "d");
    let click = s.click_key(s.revision(), 0).unwrap();
    assert_eq!(a.key(&mut s, click, c).commit, "d ");
    let (e, del) = a.punctuation(&mut s, ',', Some(ctx("updated ")));
    assert!(del);
    assert_eq!(e.commit, ", ");
    s.configure("deferred_space=true".parse().unwrap()).unwrap();
    s.replace("update");
    a.key(&mut s, Tab, Some(ctx("")));
    assert!(a.preview());
    let e = a.key(&mut s, Letter('d'), c);
    assert_eq!(e.commit, " ");
    assert_eq!(s.results().items[0].primary.text, "木");
    a.key(&mut s, Esc, c);
    s.set_private(true);
    assert!(a.key(&mut s, Letter('d'), c).pass);
    assert!(s.results().items.is_empty());
}
#[test]
fn ack_full_word() {
    use std::{cell::Cell, fs, rc::Rc};
    struct Tracked(English, Rc<Cell<usize>>);
    impl Provider for Tracked {
        fn can_handle(&self, _: &str) -> bool {
            true
        }
        fn query(&mut self, _: &str) -> Vec<Path> {
            vec![]
        }
        fn continuation(&self, l: &str, q: &str, r: &str) -> Option<Path> {
            let mut hit = self.0.continuation(l, q, r)?;
            hit.callback_id = Some(9);
            Some(hit)
        }
        fn on_select(&mut self, n: u64) {
            assert_eq!(n, 9);
            self.1.set(self.1.get() + 1)
        }
    }
    let root = std::env::temp_dir().join(format!("r7-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let calls = Rc::new(Cell::new(0));
    let mut s = Session::new(Forms::parse("", None).unwrap(), Config::default()).unwrap();
    s.add(
        "english",
        "en",
        Tracked(English::parse("updated 77").unwrap(), calls.clone()),
    );
    s.enable_recent(root.join("recent"), "");
    let mut a = Spacing::default();
    let c = Some(ctx("notstored update"));
    for id in [1, 2] {
        type_in(&mut s, &mut a, c, "d");
        let e = s.prepare_edit(id, |s| a.key(s, Tab, c)).unwrap();
        assert_eq!(e.commit, "d ");
        assert_eq!(calls.get(), 0);
        assert!(!root.join("recent.v2").exists());
        if id == 1 {
            s.abort_edit()
        } else {
            assert!(s.confirm_edit(id));
            assert!(!s.confirm_edit(id))
        }
    }
    assert_eq!(calls.get(), 1);
    let data = fs::read_to_string(root.join("recent.v2")).unwrap();
    assert_eq!(data.lines().count(), 2);
    assert!(data.contains("W\tupdated\ten:english"));
    fs::remove_file(root.join("recent.v2")).unwrap();
    fs::remove_dir(root).unwrap()
}
#[test]
fn evidence_lifetime() {
    let mut s = fixture();
    let mut a = Spacing::default();
    let c = Some(ctx("update"));
    type_in(&mut s, &mut a, c, "D");
    assert!(s.results().items.is_empty());
    a.key(&mut s, Esc, c);
    type_in(&mut s, &mut a, c, "d");
    a.observe(ctx("changed"));
    a.observe(ctx("update"));
    assert_eq!(a.key(&mut s, Space, c), Event::default());
    a.key(&mut s, Esc, None);
    s.configure("deferred_space=true".parse().unwrap()).unwrap();
    s.replace("update");
    a.key(&mut s, Tab, None);
    a.key(&mut s, Backspace, None);
    a.key(&mut s, Blur, None);
    type_in(&mut s, &mut a, None, "d");
    assert_eq!(s.results().items[0].primary.text, "木");
}
