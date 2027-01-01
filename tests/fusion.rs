use keyboard::*;
use std::sync::Arc;
#[test]
fn lexicon_does_not_assign_codes() {
    let shared = Arc::new(
        ZhLexicon::parse(
            "明天\t90\n未知\t80\n很長的測試詞\t42",
            "...\n明天\tm\n明天\tn",
        )
        .unwrap(),
    );
    assert_eq!(shared.lookup("明天").count(), 2);
    assert_eq!(shared.lookup("未知").next().unwrap().frequency, 80);
    assert_eq!(shared.lookup("很長的測試詞").count(), 1);
    let d = Dictionary::parse("[DATA]\nab 明\nmk 天", "漢字\t倉頡碼\t標註", "").unwrap();
    let mut cj = Chinese::from_lexicon(d, shared.clone());
    let paths = cj.query("abmk");
    assert_eq!(
        paths
            .iter()
            .filter(|p| p.text == "明天" && p.consumed_length == 4)
            .count(),
        2
    );
    assert!(!paths.iter().any(|p| p.text == "未知"));
    assert_eq!(Arc::strong_count(&shared), 2)
}
use keyboard::Key::*;
use std::{cell::Cell, fs, rc::Rc};
// 人工碼與獨立分段，沒有真實讀音或倉頡轉碼。
struct Independent {
    lex: Arc<ZhLexicon>,
    calls: Rc<Cell<usize>>,
}
impl Provider for Independent {
    fn family(&self) -> MethodFamily {
        MethodFamily::Phonetic
    }
    fn can_handle(&self, q: &str) -> bool {
        matches!(q, "anmk" | "xy" | "wirm" | "abc")
    }
    fn query(&mut self, q: &str) -> Vec<Path> {
        let (word, n) = match q {
            "anmk" => ("明天", 4),
            "xy" => ("未知", 2),
            "wirm" => ("国", 4),
            "abc" => ("明天", 2),
            _ => unreachable!(),
        };
        self.lex
            .lookup(word)
            .map(|t| Path {
                text: t.text.into(),
                language: "zh",
                provider_id: "other",
                script: "Hani",
                code: q[..n].into(),
                match_type: Match::Phrase,
                consumed_length: n,
                origin: Some(t.source.into()),
                score: t.frequency,
                callback_id: Some(7),
                source_slot: None,
                evidence: vec![],
                simplified_from: None,
                traditional_from: None,
                comment: String::new(),
                adjustment: 0,
                calibrated: 0,
            })
            .collect()
    }
    fn on_select(&mut self, id: u64) {
        assert_eq!(id, 7);
        self.calls.set(self.calls.get() + 1)
    }
}
fn fixture() -> (Session, Rc<Cell<usize>>) {
    let resources = ZhResources {
        lexicon: Arc::new(ZhLexicon::parse("明天\t58948\n未知\t91\n国\t8", "...").unwrap()),
        forms: Forms::parse("國\t国", Some("国\t國")).unwrap(),
    };
    let d = Dictionary::parse(
        "[DATA]\nab 明\nmk 天\nanmk 𨳨\nwirm 國",
        "漢字\t倉頡碼\t標註",
        "",
    )
    .unwrap();
    assert_eq!(resources.forms.reverse_targets('国'), Some(&['國'][..]));
    let mut s = Session::new(resources.forms.clone(), Config::default()).unwrap();
    s.add(
        "cangjie",
        "zh",
        Chinese::from_lexicon(d, resources.lexicon.clone()),
    );
    let calls = Rc::new(Cell::new(0));
    s.add(
        "other",
        "zh",
        Independent {
            lex: resources.lexicon,
            calls: calls.clone(),
        },
    );
    (s, calls)
}
fn path<'a>(s: &'a Session, id: &str) -> &'a Path {
    s.results()
        .items
        .iter()
        .flat_map(|c| std::iter::once(&c.primary).chain(&c.others))
        .find(|p| p.text == "明天" && p.provider_id == id)
        .unwrap()
}
#[test]
fn f1_f3_independent() {
    let (mut s, _) = fixture();
    s.replace("xy");
    assert_eq!(s.results().items[0].primary.text, "未知");
    s.configure("provider.other=false".parse().unwrap())
        .unwrap();
    assert!(s.results().items.is_empty());
    s.replace("abc");
    assert!(!s.results().items.iter().any(|c| c.primary.text == "明天"));
    s.configure(Config::default()).unwrap();
    assert_eq!(path(&s, "other").consumed_length, 2);
    assert_eq!(path(&s, "other").code, "ab");
    assert_eq!(path(&s, "other").origin.as_deref(), Some(FREQ));
}
#[test]
fn f2_f5_scoped() {
    let (mut s, _) = fixture();
    s.replace("anmk");
    let before = path(&s, "other").clone();
    assert_eq!(before.match_type, Match::Phrase);
    assert_eq!(path(&s, "cangjie").match_type, Match::Typo);
    assert_eq!(path(&s, "cangjie").code, "abmk");
    s.configure(
        "boost.cangjie.anmk.明天=500\npin.other.anmk.明天=1"
            .parse()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(&before, path(&s, "other"));
    assert_eq!(path(&s, "cangjie").adjustment, 500);
    assert_eq!(s.results().items[0].primary.text, "𨳨");
    s.configure(
        "boost.anmk.明天=10\nboost.cangjie.anmk.明天=20\npin.other.anmk.明天=1\npin.anmk.𨳨=1"
            .parse()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(path(&s, "other").adjustment, 10);
    assert_eq!(path(&s, "cangjie").adjustment, 30);
    assert_eq!(s.results().items[0].primary.provider_id, "other");
}
#[test]
fn f4_paths() {
    let (mut s, calls) = fixture();
    s.replace("wirm");
    for (cfg, expected) in [
        ("hide.other.wirm.国=true", Some("cangjie")),
        ("hide.cangjie.wirm.国=true", Some("other")),
        ("provider.cangjie=false", Some("other")),
        ("hide.wirm.国=true", None),
        ("ban=true\npin.other.wirm.国=1", None),
    ] {
        s.configure(cfg.parse().unwrap()).unwrap();
        assert_eq!(
            s.results()
                .items
                .iter()
                .find(|c| c.primary.text == "国")
                .map(|c| c.primary.provider_id),
            expected
        )
    }
    s.configure(
        "pin.other.wirm.国=1\nhide.cangjie.wirm.国=true"
            .parse()
            .unwrap(),
    )
    .unwrap();
    let rev = s.revision();
    let event = s.key(Tab);
    assert!(event.learn);
    assert_eq!(event.commit, "国");
    assert_eq!(s.select(rev, 0), Event::default());
    assert_eq!(calls.get(), 1)
}
#[test]
fn restart_legacy_and_privacy() {
    let root = std::env::temp_dir().join(format!("fusion-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let old = root.join("recent.tsv");
    let new = root.join("recent.tsv.v2");
    let unknown = "保留\n甲\t乙\n";
    fs::write(&old, unknown).unwrap();
    let (mut s, n) = fixture();
    s.enable_recent(old.clone(), "未知詞\t2222");
    s.key(Recent);
    assert!(s.overlay().is_none());
    s.replace("xy");
    assert_eq!(s.key(Tab).commit, "未知");
    assert_eq!(n.get(), 1);
    assert_eq!(s.overlay().unwrap().0, ["詞"]);
    s.key(Blur);
    let saved = fs::read_to_string(&new).unwrap();
    assert!(!saved.contains("xy"));
    assert_eq!(saved.matches("W\t未知\tzh:other").count(), 1);
    let (mut s, _) = fixture();
    s.enable_recent(old.clone(), "");
    s.set_private(true);
    assert!(s.key(Recent).pass);
    assert!(s.key(Letter('x')).pass);
    s.set_private(false);
    s.replace("xy");
    assert_eq!(s.results().items[0].primary.adjustment, 8);
    s.key(Esc);
    for cfg in ["provider.other=false", "language.zh=false"] {
        s.configure(cfg.parse().unwrap()).unwrap();
        s.key(Recent);
        assert!(s.overlay().is_none())
    }
    s.configure(
        "provider.cangjie=false\nhide.other.xy.未知=true"
            .parse()
            .unwrap(),
    )
    .unwrap();
    s.key(Recent);
    assert_eq!(s.overlay().unwrap().0, ["未知"]);
    s.configure("language.zh=false".parse().unwrap()).unwrap();
    assert!(s.key(Enter).pass);
    assert_eq!(saved, fs::read_to_string(&new).unwrap());
    assert_eq!(unknown, fs::read_to_string(&old).unwrap());
    fs::write(&new, "unknown-format").unwrap();
    let (mut s, _) = fixture();
    s.enable_recent(old.clone(), "");
    s.replace("xy");
    s.key(Tab);
    assert_eq!(fs::read_to_string(&new).unwrap(), "unknown-format");
    for f in [old, new] {
        fs::remove_file(f).unwrap()
    }
    fs::remove_dir(root).unwrap()
}
#[test]
fn same_surface_history_keeps_independent_routes() {
    let dir = std::env::temp_dir().join(format!("fusion-routes-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let file = dir.join("recent.tsv");
    let (mut s, callbacks) = fixture();
    s.enable_recent(file.clone(), "国人\t2000");
    for provider in ["cangjie", "other"] {
        s.configure(
            format!("provider.{provider}=false\npin.wirm.国=1")
                .parse()
                .unwrap(),
        )
        .unwrap();
        s.replace("wirm");
        assert_eq!(s.key(Tab).commit, "国");
        assert_eq!(s.overlay().unwrap().0, ["人"])
    }
    assert_eq!(callbacks.get(), 1);
    let side = dir.join("recent.tsv.v2");
    let saved = fs::read_to_string(&side).unwrap();
    assert!(saved.contains("W\t国\tzh:cangjie"));
    assert!(saved.contains("W\t国\tzh:other"));
    assert!(!saved.contains("wirm"));
    let (mut s, _) = fixture();
    s.enable_recent(file, "国人\t2000");
    for rule in ["", "provider.other=false", "provider.cangjie=false"] {
        s.configure(rule.parse().unwrap()).unwrap();
        s.key(Recent);
        assert_eq!(s.overlay().unwrap().0, ["国"])
    }
    s.configure("ban=true".parse().unwrap()).unwrap();
    assert!(s.key(Enter).pass);
    s.key(Recent);
    assert!(s.overlay().is_none());
    assert_eq!(saved, fs::read_to_string(&side).unwrap());
    fs::remove_file(side).unwrap();
    fs::remove_dir(dir).unwrap();
}
#[test]
fn standalone_and_single_enabled_are_equivalent() {
    let (mut mixed, _) = fixture();
    mixed
        .configure("provider.other=false".parse().unwrap())
        .unwrap();
    let mut single = Session::new(mixed.forms().clone(), Config::default()).unwrap();
    let d = Dictionary::parse(
        "[DATA]\nab 明\nmk 天\nanmk 𨳨\nwirm 國",
        "漢字\t倉頡碼\t標註",
        "",
    )
    .unwrap();
    single.add(
        "cangjie",
        "zh",
        Chinese::new(d, "明天\t58948\n未知\t91\n国\t8", "...").unwrap(),
    );
    for code in ["xy", "wirm", "anmk", "abmk", "zb"] {
        single.replace(code);
        mixed.replace(code);
        assert_eq!(single.results(), mixed.results());
        assert_eq!(single.key(Tab), mixed.key(Tab))
    }
}
