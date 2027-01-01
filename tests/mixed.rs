use keyboard::{Key::*, *};
use std::{cell::Cell, rc::Rc};
fn forms() -> Forms {
    Forms::parse("國\t国", Some("国\t國")).unwrap()
}
fn dictionary() -> Dictionary {
    Dictionary::parse("[DATA]\na 甲\na 乙\na 丙\na 丁\na 戊\na 己\na 庚\na 辛\nab 明\nmk 天\nwirm 國\nwirm 甲\nwirm 乙\nwirm 丙\nwirm 丁\nwmgi 国\nanmk 𨳨\ngi 去","漢字\t倉頡碼\t標註","國\t1000").unwrap()
}
fn session() -> Session {
    let mut s = Session::new(forms(), Config::default()).unwrap();
    s.add(
        "cangjie",
        "zh",
        Chinese::new(dictionary(), "明天\t58948", "...\n明天\tm\n明天\tn").unwrap(),
    );
    s.add(
        "english",
        "en",
        English::parse("hello 9000\nworld 7000\nabout 1000").unwrap(),
    );
    s
}
fn type_in(s: &mut Session, code: &str) {
    for c in code.chars() {
        assert_eq!(s.key(Letter(c)), Event::default())
    }
}
fn texts(r: &Results) -> Vec<&str> {
    r.items.iter().map(|c| c.primary.text.as_str()).collect()
}
fn list(s: &Session) -> Vec<&str> {
    texts(s.results())
}
fn rank(s: &Session, t: &str) -> usize {
    list(s)
        .iter()
        .position(|&x| x == t)
        .unwrap_or_else(|| panic!("{} missing {t} in {:?}", s.input(), list(s)))
        + 1
}
fn set(s: &mut Session, c: &str) {
    s.configure(c.parse().unwrap()).unwrap()
}
#[test]
fn a6_partial() {
    let mut s = session();
    for q in ["abmk", "anmk"] {
        type_in(&mut s, q);
        s.focus_item(rank(&s, "明天") - 1);
        assert_eq!(s.results().items[s.highlight()].others.len(), 1);
        if q == "anmk" {
            assert!(rank(&s, "𨳨") <= 5)
        }
        assert_eq!(s.key(Tab).commit, "明天");
        type_in(&mut s, "gi");
        assert_eq!(s.key(Space).commit, "去")
    }
    for k in [Enter, Esc, Tab] {
        s.replace("abmkgi");
        let n = rank(&s, "明天");
        assert_eq!(s.select(s.revision(), n - 1), Event::default());
        assert_eq!((s.selected(), s.input()), ("明天", "gi"));
        let e = s.key(k);
        assert_eq!(
            e.commit,
            match k {
                Enter => "明天gi",
                Esc => "",
                _ => "明天去",
            }
        );
        assert_eq!(e.learn, k == Tab)
    }
    let long = "gi".repeat(30);
    s.replace(&format!("abmk{long}"));
    s.select(s.revision(), rank(&s, "明天") - 1);
    assert_eq!(s.input(), long)
}
#[test]
fn b1_keys() {
    let mut s = session();
    s.replace("a");
    for i in 1..8 {
        s.key(Down);
        assert_eq!(s.highlight(), i)
    }
    assert_eq!(s.key(Tab).commit, "辛");
    s.replace("a");
    for _ in 0..5 {
        s.key(Down);
    }
    s.key(Up);
    assert_eq!(s.highlight(), 4);
    assert_eq!(s.key(Space).commit, "戊");
    s.replace("a");
    assert_eq!(s.key(Number(2)).commit, "乙");
    s.replace("a");
    for _ in 0..5 {
        s.key(Down);
    }
    assert_eq!(s.key(Number(2)).commit, "庚");
    s.replace("amk");
    s.key(Left);
    s.key(Left);
    s.key(Letter('b'));
    assert_eq!(s.input(), "abmk");
    s.key(Backspace);
    s.key(Right);
    assert_eq!(s.cursor(), 2);
    s.key(Blur);
    assert!(s.input().is_empty());
    for k in [Tab, Space, Number(5)] {
        s.replace("qq");
        let e = s.key(k);
        assert!(e.pass && !e.learn);
        assert_eq!(e.commit, "qq")
    }
    for k in [Tab, Alt(2), Number(2), Space] {
        s.mock_predictions(&["甲", "乙", "丙", "丁", "戊"]);
        let e = s.key(k);
        match k {
            Tab => assert!(e.pass), // 無來源的替身不攔截 Tab
            Alt(2) => assert_eq!(e.commit, "乙"),
            _ => assert!(e.pass),
        }
    }
    for (q, t) in [("Hello", "Hello "), ("hel", "hello ")] {
        type_in(&mut s, q);
        assert_eq!(s.key(Tab).commit, t);
        assert!(s.key(Space).pass)
    }
    set(&mut s, "ban=true");
    type_in(&mut s, "WiRm");
    let e = s.key(Enter);
    assert_eq!(e.commit, "WiRm");
    assert!(!e.learn)
}
#[test]
fn p1_p4_p6_p7() {
    let mut s = session();
    s.replace("wmgi");
    let before = list(&s).join("");
    set(&mut s, "reverse=true");
    assert_eq!(list(&s), ["国", "國"]);
    set(&mut s, "");
    assert_eq!(list(&s).join(""), before);
    s.replace("wirm");
    set(&mut s, "weight.script.Hans=-999");
    assert_eq!(rank(&s, "国"), 5);
    set(&mut s, "weight.script.Hans=-999\nreserve=false");
    assert_eq!(rank(&s, "国"), 6);
    set(&mut s, "weight.script.Hans=200\nreserve=false");
    assert!(rank(&s, "国") <= 5);
    set(&mut s, "ban=true\npin.wirm.国=1");
    assert_eq!(list(&s), ["國", "甲", "乙", "丙", "丁"]);
    set(&mut s, "hide.wirm.国=true\npin.wirm.国=1");
    assert!(!list(&s).contains(&"国"));
    s.replace("wmgi");
    assert_eq!(list(&s), ["国"]);
    set(&mut s, "boost.anmk.明天=400\npin.anmk.假=1");
    for (q, n) in [("anmk", 400), ("abmk", 0)] {
        s.replace(q);
        assert_eq!(
            s.results().items[rank(&s, "明天") - 1].primary.adjustment,
            n
        );
        assert!(!list(&s).contains(&"假"))
    }
    s.replace("a");
    set(&mut s, "pin.a.丙=2\npin.a.丁=2\npin.a.己=9");
    assert_eq!(list(&s).join(""), "甲丙乙丁戊己庚辛");
    set(&mut s, "pin.a.丙=2\npin.a.丁=2\nhide.a.丙=true");
    assert_eq!(list(&s).join(""), "甲丁乙戊己庚辛");
    s.replace("wirm");
    set(
        &mut s,
        "pin.wirm.國=1\npin.wirm.甲=2\npin.wirm.乙=3\npin.wirm.丙=4\npin.wirm.丁=5",
    );
    assert_eq!(rank(&s, "国"), 6)
}
#[test]
fn p5_overlap() {
    let mut a = dictionary().query("a").remove(0);
    a.provider_id = "mock"; // P5 測未受 RC1 保障的路徑。
    let mut b = English::parse("about 1").unwrap().query("a");
    assert!(b.is_empty());
    b = English::parse("about 1").unwrap().query("ab");
    b[0].consumed_length = 1;
    let f = forms();
    for key in [
        "language.en",
        "script.Latn",
        "provider.english",
        "match.Completion",
        "text.about",
    ] {
        let r = f
            .apply(
                "a",
                vec![a.clone(), b[0].clone()],
                &format!("weight.{key}=600").parse().unwrap(),
            )
            .unwrap();
        assert_eq!(texts(&r), ["about", "甲"]);
        assert_eq!(r.items[1].primary.adjustment, 0);
        assert_eq!(r.items[0].primary.adjustment, 600)
    }
    a.text = "about".into();
    let r = f
        .apply(
            "a",
            vec![a, b.remove(0)],
            &"calibration.english=600".parse().unwrap(),
        )
        .unwrap();
    assert_eq!(r.items.len(), 1);
    assert_eq!(r.items[0].primary.language, "en");
    assert_eq!(r.items[0].others.len(), 1)
}
struct Callback(Dictionary, Rc<Cell<usize>>);
impl Provider for Callback {
    fn can_handle(&self, _: &str) -> bool {
        true
    }
    fn query(&mut self, q: &str) -> Vec<Path> {
        let mut v = self.0.query(q);
        for p in &mut v {
            p.callback_id = Some(9)
        }
        v
    }
    fn on_select(&mut self, id: u64) {
        assert_eq!(id, 9);
        self.1.set(self.1.get() + 1)
    }
}
#[test]
fn p9() {
    let mut s = Session::new(forms(), Config::default()).unwrap();
    let count = Rc::new(Cell::new(0));
    s.add("cangjie", "zh", Callback(dictionary(), count.clone()));
    s.add("english", "en", English::parse("about 10").unwrap());
    s.replace("ab");
    let old = s.revision();
    let stale = s.results().items[0].primary.clone();
    let base = list(&s).join("");
    for cfg in [
        "provider.cangjie=false",
        "language.zh=false",
        "trigger.cangjie=manual",
    ] {
        set(&mut s, cfg);
        assert_eq!(list(&s), ["about"]);
        assert!(!s.accept(old, vec![stale.clone()]));
        assert_eq!(s.select(old, 0), Event::default());
        assert_eq!(count.get(), 0)
    }
    s.trigger(Some("cangjie".into()));
    assert_eq!(list(&s).join(""), base);
    set(&mut s, "");
    assert_eq!(list(&s).join(""), base);
    let rev = s.revision();
    assert!(s.select(rev, 0).learn);
    assert!(!s.select(rev, 0).learn);
    assert_eq!(count.get(), 1);
    set(&mut s, "language.zh=false\nprovider.english=false");
    assert!(s.key(Letter('a')).pass);
    assert!("ban=true\nreverse=bad".parse::<Config>().is_err())
}
#[test]
fn reserve_en() {
    let mut v = dictionary().query("a");
    v.extend(English::parse("about 1").unwrap().query("ab"));
    let f = forms();
    for (c, n) in [("", 5), ("reserve_en=false", 9)] {
        let r = f
            .apply(
                "ab",
                v.clone(),
                &format!("weight.language.en=-1000\n{c}").parse().unwrap(),
            )
            .unwrap();
        assert_eq!(texts(&r)[n - 1], "about");
        assert_eq!(r.items.len(), 9)
    }
}
#[test]
#[ignore]
fn full_replay() {
    let d = std::env::var("D").unwrap();
    let mut s = Session::load(d.as_ref(), Config::default()).unwrap();
    for (q, t) in [
        ("neccessay", "necessary"),
        ("neccessary", "necessary"),
        ("funciotnal", "functional"),
    ] {
        s.replace(q);
        assert_eq!(rank(&s, t), 1);
        assert!(
            s.results()
                .items
                .iter()
                .all(|c| c.primary.language != "zh" || c.primary.text.chars().count() >= 2)
        );
        assert_eq!(s.key(Enter).commit, q);
    }
    s.replace("phqm");
    assert_eq!(rank(&s, "性"), 1);
    assert!(rank(&s, "心生") > 1);
    s.replace("cangjie");
    s.key(Tab);
    assert_eq!((s.selected(), s.input()), ("金門", "gjie"));
    s.key(Letter('x'));
    s.key(Backspace);
    assert_eq!(s.input(), "gjie");
    s.key(Backspace);
    assert_eq!(s.input(), "cangjie");
    s.key(Backspace);
    assert_eq!(s.input(), "cangji");
    let mut totals = [0; 4];
    for l in include_str!("../research/rc1.tsv").lines() {
        let mut fields = l.split('\t');
        let q = fields.next().unwrap();
        let t = fields.next().unwrap();
        let want = fields.next().unwrap().parse::<usize>().unwrap();
        s.replace(q);
        let n = rank(&s, t);
        assert_eq!(n, want, "{q} {t}");
        totals[0] += 1;
        totals[1] += usize::from(n == 1);
        totals[2] += usize::from(n <= 5);
        totals[3] += (n - 1) / 5;
        if q == "bkzzg" {
            assert_eq!(
                s.results().items[n - 1].primary.display(),
                "≈ 鷄 月大竹日火 (BKHAF)"
            )
        }
    }
    println!("recall/top1/top5/pages {totals:?}");
    for (q, n) in [("zb", 62), ("azc", 7), ("bkzzf", 9)] {
        s.replace(q);
        assert_eq!(
            s.results()
                .items
                .iter()
                .filter(|c| std::iter::once(&c.primary)
                    .chain(&c.others)
                    .any(|p| p.match_type == Match::Wildcard))
                .count(),
            n
        )
    }
    for (words, expected) in [
        ("abmk gi", "明天去"),
        ("anmk gi", "𨳨去"),
        ("hello world", "hello world "),
        ("mlwkydhml firmware llhedm", "更新firmware 版本"),
        ("functoin", "function "),
    ] {
        s.key(Esc);
        let mut text = String::new();
        for word in words.split_whitespace() {
            type_in(&mut s, word);
            text.push_str(&s.key(Tab).commit)
        }
        assert_eq!(text, expected)
    }
    type_in(&mut s, "functoin");
    assert_eq!(s.key(Enter).commit, "functoin");
    s.replace("wmgi");
    assert!(!list(&s).contains(&"國"));
    s.replace("wirm");
    assert!(!list(&s).contains(&"wirm"));
    set(&mut s, "language.en=false");
    for (q, t) in [
        ("ab", "明"),
        ("abmk", "明天"),
        ("anmk", "明天"),
        ("anmk", "𨳨"),
        ("gi", "去"),
        ("sgjwpa", "聽日"),
        ("zb", "明"),
        ("bkzzf", "鷄"),
        ("bkzzg", "鷄"),
    ] {
        s.replace(q);
        let n = rank(&s, t);
        assert_eq!(n <= 5, q != "bkzzg");
        assert!(s.results().items.iter().all(|c| c.primary.language == "zh"))
    }
}
#[test]
#[ignore]
fn missing_english() {
    let d = std::path::PathBuf::from(std::env::var("D").unwrap())
        .canonicalize()
        .unwrap();
    let tmp = std::env::temp_dir().join(format!("kb-zh-{}", std::process::id()));
    std::fs::create_dir(&tmp).unwrap();
    for f in [CJ3, CJ5, FREQ, TS, HK] {
        std::fs::copy(d.join(f), tmp.join(f)).unwrap();
    }
    let mut s = Session::load(&tmp, Config::default()).unwrap();
    s.replace("abmk");
    assert_eq!(rank(&s, "明天"), 1);
    assert!(s.results().items.iter().all(|c| c.primary.language == "zh"));
    for f in [CJ3, CJ5, FREQ, TS, HK] {
        std::fs::remove_file(tmp.join(f)).unwrap()
    }
    std::fs::remove_dir(tmp).unwrap()
}
#[test]
fn long_codes_exclude_single_cangjie_chars() {
    let d = Dictionary::parse(
        "[DATA]\na 日\nabcde 字\nabc 明\ndef 天",
        "漢字\t倉頡碼\t標註",
        "",
    )
    .unwrap();
    let mut zh = Chinese::new(d, "明天\t100", "...").unwrap();
    assert!(zh.query("abcde").iter().any(|p| p.text == "字"));
    for code in ["abcdef", "abcdefghi"] {
        let paths = zh.query(code);
        assert!(
            paths
                .iter()
                .any(|p| p.text == "明天" && p.consumed_length == 6)
        );
        assert!(paths.iter().all(|p| p.text.chars().count() >= 2))
    }
    let mut en =
        English::parse("necessary 200\nnecessarily 100\nfunctional 90\nfunctionally 50").unwrap();
    for (q, t) in [
        ("neccessay", "necessary"),
        ("Neccessary", "Necessary"),
        ("funciotnal", "functional"),
    ] {
        let v = en.query(q);
        assert_eq!(v[0].text, t);
        assert_eq!(v[1].match_type, Match::Completion)
    }
}
#[test]
fn full_code_collision() {
    let d = Dictionary::parse("[DATA]\nqrst 甲\nqr 乙\nst 丙", "漢字\t倉頡碼\t標註", "").unwrap();
    let mut s = Session::new(forms(), Config::default()).unwrap();
    s.add(
        "cangjie",
        "zh",
        Chinese::new(d, "乙丙\t999999999", "...").unwrap(),
    );
    s.replace("qrst");
    assert_eq!(rank(&s, "甲"), 1);
    assert_eq!(rank(&s, "乙丙"), 2);
    set(&mut s, "pin.qrst.乙丙=1");
    assert_eq!(rank(&s, "乙丙"), 1)
}
#[test]
fn undo_levels() {
    let mut s = session();
    s.replace("abmkabmkgi");
    s.key(Left);
    s.focus_item(rank(&s, "明天") - 1);
    let n = s.highlight();
    let rev = s.revision();
    for _ in 0..2 {
        assert_eq!(
            s.select(s.revision(), rank(&s, "明天") - 1),
            Event::default()
        )
    }
    for text in ["abmkgi", "abmkabmkgi"] {
        assert_eq!(s.key(Backspace), Event::default());
        assert_eq!(s.input(), text)
    }
    assert_eq!((s.cursor(), s.highlight()), (9, n));
    assert_eq!(s.select(rev, n), Event::default());
    s.key(Tab);
    s.key(Esc);
    assert!(s.selected().is_empty());
    assert!(s.key(Backspace).pass)
}
#[test]
fn routing() {
    let mut s = session();
    s.replace("ab");
    let stale = s.results().items[0].primary.clone();
    s.key(Left);
    s.key(Letter('Z'));
    assert!(s.results().items.is_empty());
    assert!(s.accept(s.revision(), vec![stale]));
    assert!(s.results().items.is_empty());
    s.key(Backspace);
    assert!(list(&s).contains(&"明"));
    for q in ["Cangjie", "iPhone", "USB", "Zb", "bkZZf", "ZZZZZ", "Hello"] {
        s.replace(q);
        assert!(s.results().items.iter().all(|c| c.primary.language == "en"));
        assert_eq!(s.key(Enter).commit, q)
    }
    set(&mut s, "provider.english=false");
    s.replace("Ab");
    assert!(list(&s).is_empty());
    assert_eq!(s.key(Enter).commit, "Ab")
}
