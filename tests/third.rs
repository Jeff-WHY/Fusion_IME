use keyboard::{Key::*, *};
use std::{cell::Cell, rc::Rc};
#[derive(Default, Clone)]
struct Mock {
    selected: Rc<Cell<usize>>,
    calls: Rc<Cell<usize>>,
    pending: Rc<Cell<bool>>,
}
impl Provider for Mock {
    fn can_handle(&self, q: &str) -> bool {
        matches!(
            q,
            "Ab" | "ming" | "mingtian" | "zhongguo" | "tian" | "ab" | "wirm"
        )
    }
    fn query(&mut self, q: &str) -> Vec<Path> {
        self.calls.set(self.calls.get() + 1);
        let words = match q {
            "ming" => vec!["明"],
            "mingtian" => vec!["明天", "明"],
            "zhongguo" => vec!["中國"],
            "tian" => vec!["天"],
            "ab" => vec!["明", "甲", "乙", "丙", "丁", "戊", "己"],
            "wirm" => vec!["国"],
            _ => unreachable!(),
        };
        words
            .into_iter()
            .map(|t| Path {
                text: t.into(),
                provider_id: "mock",
                language: "zh",
                script: "Hani",
                match_type: Match::Literal,
                score: 1,
                consumed_length: if t == "明" && q == "mingtian" {
                    4
                } else {
                    q.len()
                },
                comment: String::new(),
                code: q.into(),
                evidence: vec![],
                traditional_from: None,
                simplified_from: None,
                origin: None,
                calibrated: 0,
                adjustment: 0,
                source_slot: None,
                callback_id: Some(77),
            })
            .collect()
    }
    fn on_select(&mut self, id: u64) {
        assert_eq!(id, 77);
        self.pending.set(true);
        self.selected.set(self.selected.get() + 1)
    }
    fn reset(&mut self) {
        self.pending.set(false)
    }
}
fn fixture() -> (Session, Mock) {
    let mut s = Session::new(
        Forms::parse("國\t国", Some("国\t國")).unwrap(),
        Config::default(),
    )
    .unwrap();
    s.add(
        "cangjie",
        "zh",
        Dictionary::parse("[DATA]\nab 明\nwirm 國", "漢字\t倉頡碼\t標註", "明\t500").unwrap(),
    );
    s.add("english", "en", English::parse("about 100").unwrap());
    let m = Mock::default();
    s.add("mock", "zh", m.clone());
    (s, m)
}
fn index(s: &Session, t: &str) -> usize {
    s.results()
        .items
        .iter()
        .position(|x| x.primary.text == t)
        .unwrap()
}
#[test]
fn auto_manual_partial() {
    let (mut s, m) = fixture();
    s.replace("x");
    assert_eq!(m.calls.get(), 0);
    for (q, t) in [("ming", "明"), ("mingtian", "明天"), ("zhongguo", "中國")] {
        s.replace(q);
        assert_eq!(s.key(Tab).commit, t)
    }
    s.configure("trigger.mock=manual".parse().unwrap()).unwrap();
    s.replace("ming");
    assert!(s.results().items.is_empty());
    s.trigger(Some("mock".into()));
    assert_eq!(s.key(Space).commit, "明");
    s.configure(Config::default()).unwrap();
    for k in [Esc, Tab] {
        s.replace("mingtian");
        assert_eq!(s.select(s.revision(), index(&s, "明")), Event::default());
        assert!(!m.pending.get());
        assert_eq!(s.input(), "tian");
        assert_eq!(s.key(k).commit, if k == Esc { "" } else { "明天" });
        assert!(!m.pending.get());
        assert!(s.selected().is_empty())
    }
}
#[test]
fn overlap_and_paging() {
    let (mut s, m) = fixture();
    s.replace("ab");
    assert_eq!(s.results().items[0].primary.provider_id, "cangjie");
    s.configure("calibration.mock=300".parse().unwrap())
        .unwrap();
    let v = &s.results().items;
    assert_eq!(v[0].primary.provider_id, "mock");
    assert_eq!(v[0].others.len(), 1);
    assert_eq!(v.iter().filter(|x| x.primary.text == "明").count(), 1);
    let rev = s.revision();
    assert_eq!(
        s.key(Tab),
        Event {
            commit: "明".into(),
            learn: true,
            pass: false
        }
    );
    assert_eq!(s.select(rev, 0), Event::default());
    assert_eq!(m.selected.get(), 1);
    for k in [Tab, Space, Number(2)] {
        s.replace("ab");
        for _ in 0..5 {
            s.key(Down);
        }
        s.key(Up);
        assert_eq!(s.highlight(), 4);
        s.key(Down);
        let expected = s.results().items[if k == Number(2) { 6 } else { 5 }]
            .primary
            .text
            .clone();
        assert_eq!(s.key(k).commit, expected)
    }
}
#[test]
fn p8() {
    let (mut s, _) = fixture();
    s.replace("wirm");
    assert_eq!(s.results().items[index(&s, "国")].others.len(), 1);
    for (cfg, n) in [
        ("convert=false", 1),
        ("provider.mock=false", 1),
        ("ban=true", 0),
        ("hide.wirm.国=true", 0),
        ("convert=false\nprovider.mock=false", 0),
    ] {
        s.configure(cfg.parse().unwrap()).unwrap();
        assert_eq!(
            s.results()
                .items
                .iter()
                .filter(|x| x.primary.text == "国")
                .count(),
            n
        )
    }
}
#[test]
#[ignore]
fn disabled_replay() {
    let d = std::env::var("D").unwrap();
    let mut s = Session::load(d.as_ref(), Config::default()).unwrap();
    let replay = |s: &mut Session| {
        include_str!("../research/rc1.tsv")
            .lines()
            .map(|l| {
                let mut f = l.split('\t');
                s.replace(f.next().unwrap());
                let i = index(s, f.next().unwrap());
                assert_eq!(i + 1, f.next().unwrap().parse::<usize>().unwrap());
                let snapshot = format!("{:?}", s.results());
                s.focus_item(i);
                (snapshot, s.key(Tab))
            })
            .collect::<Vec<_>>()
    };
    let original = replay(&mut s);
    let m = Mock::default();
    s.add("mock", "zh", m.clone());
    s.configure("provider.mock=false".parse().unwrap()).unwrap();
    assert_eq!(original, replay(&mut s));
    assert_eq!(m.calls.get(), 0)
}
#[test]
fn routing_and_undo() {
    let (mut s, m) = fixture();
    s.replace("mingtian");
    let i = index(&s, "明");
    s.focus_item(i);
    s.key(Tab);
    s.key(Backspace);
    assert_eq!(s.input(), "mingtian");
    assert_eq!(s.highlight(), i);
    s.key(Tab);
    s.key(Esc);
    assert_eq!(m.selected.get(), 0);
    s.replace("mingtian");
    s.focus_item(i);
    s.key(Tab);
    assert_eq!(s.key(Tab).commit, "明天");
    assert_eq!(m.selected.get(), 2);
    let count = m.calls.get();
    s.replace("Ab");
    assert_eq!(count, m.calls.get());
    s.key(Left);
    s.key(Backspace);
    s.key(Letter('a'));
    assert_eq!(m.calls.get(), count + 1);
}
#[test]
fn independent_scores() {
    let (mut s, _) = fixture();
    let mut d = dictionary_for_overlap();
    let mut paths = d.query("abcd");
    let mut other = paths.clone();
    for p in &mut other {
        p.provider_id = "mock";
        p.text = if p.match_type == Match::Phrase {
            "文字"
        } else {
            "字"
        }
        .into()
    }
    let apply = |v| s.forms().apply("abcd", v, s.config()).unwrap();
    let independent = apply(other.clone());
    paths.extend(other);
    let all = apply(paths);
    let scores = |r: &Results| {
        r.items
            .iter()
            .filter(|x| x.primary.provider_id == "mock")
            .map(|x| (x.primary.text.clone(), x.primary.calibrated))
            .collect::<Vec<_>>()
    };
    assert_eq!(scores(&independent), scores(&all));
    assert_eq!(scores(&all)[0].0, "文字");
    s.key(Esc);
}
fn dictionary_for_overlap() -> Chinese {
    Chinese::new(
        Dictionary::parse("[DATA]\nabcd 甲\nab 乙\ncd 丙", "漢字\t倉頡碼\t標註", "").unwrap(),
        "乙丙\t999999",
        "...",
    )
    .unwrap()
}
#[test]
fn language_gate_before_query() {
    struct Counter(Rc<Cell<usize>>);
    impl Provider for Counter {
        fn can_handle(&self, _: &str) -> bool {
            true
        }
        fn query(&mut self, _: &str) -> Vec<Path> {
            self.0.set(self.0.get() + 1);
            vec![]
        }
    }
    let mut s = Session::new(Forms::parse("", None).unwrap(), Config::default()).unwrap();
    let calls = Rc::new(Cell::new(0));
    for id in ["cangjie", "mock"] {
        s.add(id, "zh", Counter(calls.clone()))
    }
    s.replace("Zb");
    assert_eq!(calls.get(), 0);
    s.key(Left);
    s.key(Backspace);
    assert_eq!(calls.get(), 2);
}
