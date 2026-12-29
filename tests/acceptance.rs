use keyboard::*;
use std::collections::HashSet;
fn fixture(rows: &str) -> Dictionary {
    Dictionary::parse(
        &format!("[DATA]\n{rows}"),
        "漢字\t倉頡碼\t標註",
        "國\t42\n明\t10",
    )
    .unwrap()
}
fn forms() -> Forms {
    Forms::parse("國\t国\n儘\t尽 侭\n明\t明", Some("国\t國\n面\t面 麪")).unwrap()
}
fn visible(r: &Results) -> Vec<&str> {
    r.items.iter().map(|c| c.primary.text.as_str()).collect()
}
fn replay(mut d: Dictionary, f: Forms, full: bool) {
    let normal = Settings::default();
    let off = "convert=false".parse().unwrap();
    let ban = "ban=true".parse().unwrap();
    let q = |d: &mut Dictionary, k: &str, cfg| f.rank(d.query(k), cfg).unwrap();
    for (k, g) in [("mwyl", 3), ("mwsl", 5)] {
        let r = q(&mut d, k, normal);
        assert!(
            r.items
                .iter()
                .take(5)
                .any(|c| c.primary.text == "面"
                    && c.primary.evidence.iter().any(|e| e.generation == g))
        )
    }
    let ab = q(&mut d, "ab", normal);
    assert_eq!(visible(&ab).iter().filter(|&&s| s == "明").count(), 1);
    let ming = ab
        .items
        .iter()
        .take(5)
        .find(|c| c.primary.text == "明")
        .unwrap();
    assert_eq!(
        ming.primary
            .evidence
            .iter()
            .map(|e| e.generation)
            .collect::<Vec<_>>(),
        [3, 5]
    );
    assert_eq!(ming.primary.display(), "明");
    assert_eq!(visible(&q(&mut d, "wirm", off)), ["國", "㽣"]);
    let base = q(&mut d, "wirm", normal);
    assert_eq!(visible(&base)[0], "國");
    assert!(visible(&base).iter().take(5).any(|s| *s == "国"));
    for cfg in [normal, off, normal] {
        let r = q(&mut d, "wirm", cfg);
        assert_eq!(visible(&r).contains(&"国"), cfg.convert);
        if cfg.convert {
            assert_eq!(r, base)
        }
        assert_eq!(visible(&q(&mut d, "wmgi", cfg)), ["国"])
    }
    for (k, s) in [("zxaa", "　"), ("anmk", "𨳨")] {
        assert!(
            d.query(k)
                .iter()
                .any(|p| p.match_type == Match::Literal && p.text == s)
        )
    }
    assert!(d.query("abmk").is_empty());
    assert_eq!(visible(&q(&mut d, "olmt", normal)), ["儘"]);
    assert_eq!(f.targets("儘"), ['尽', '侭']);
    assert_eq!(f.classify('面'), Form::Shared);
    assert_eq!(f.classify('国'), Form::Simplified);
    assert_eq!(f.classify('!'), Form::NonHan);
    for (k, s) in [("mwyl", "面"), ("ab", "明")] {
        assert!(visible(&q(&mut d, k, ban)).contains(&s))
    }
    for k in ["wirm", "wmgi", "zmgi"] {
        let r = q(&mut d, k, ban);
        assert!(!visible(&r).contains(&"国"));
        assert!(r.blocked.iter().any(|p| p.text == "国"));
    }
    let mut mixed = d.query("wmgi");
    mixed[0].text = "中国 test".into();
    assert!(f.rank(mixed, ban).unwrap().items.is_empty());
    assert_eq!(q(&mut d, "wirm", normal), base);
    for (k, n) in [("zb", 62), ("azc", 7), ("bkzzf", 9)] {
        let raw = d.query(k);
        let hits: HashSet<_> = raw
            .iter()
            .filter(|p| p.match_type == Match::Wildcard)
            .map(|p| p.text.as_str())
            .collect();
        assert!(!hits.is_empty());
        if full {
            assert_eq!(hits.len(), n);
            if k == "zb" {
                assert_eq!(
                    raw.iter()
                        .filter(|p| p.match_type == Match::Literal)
                        .count(),
                    10
                )
            }
        }
        let r = q(&mut d, k, normal);
        for p in &raw {
            assert!(visible(&r).contains(&p.text.as_str()))
        }
    }
    for (k, s) in [
        ("zb", "= 明 日月 (AB)"),
        ("bkzzf", "= 鷄 月大竹日火 (BKHAF)"),
    ] {
        assert!(
            q(&mut d, k, normal)
                .items
                .iter()
                .take(5)
                .any(|c| c.primary.display() == s)
        )
    }
}
#[test]
fn small() {
    let d=Dictionary::parse("[DATA]\nmwyl 面\nab 明\nwirm 國\nwirm 㽣\nwmgi 国\nzxaa 　\nanmk 𨳨\nolmt 儘\nbkhaf 鷄\naac 晎","漢字\t倉頡碼\t標註\n面\tmwsl\n明\tab","國\t42").unwrap();
    replay(d, forms(), false)
}
#[test]
#[ignore]
fn full() {
    let dir = std::env::var("D").unwrap();
    let d = Dictionary::load(dir.as_ref()).unwrap();
    let f = Forms::load(dir.as_ref(), true).unwrap();
    let mut counts = std::collections::HashMap::new();
    for c in d.glyphs() {
        *counts.entry(f.classify(c)).or_insert(0) += 1
    }
    println!("{counts:?}");
    replay(d, f, true)
}
#[test]
fn c5() {
    let mut d = fixture("ab 明\naa 昌\nbkhaf 鷄\nza “");
    for k in ["az", "zz", "za", "ab"] {
        let raw = d.query(k);
        let r = forms().rank(raw, Settings::default()).unwrap();
        match k {
            "ab" => assert_eq!(r.items[0].primary.display(), "明"),
            "za" => assert_eq!(visible(&r), ["“", "昌"]),
            _ => assert_eq!(visible(&r), ["明", "昌"]),
        }
    }
}
#[test]
fn settings() {
    let mut d = fixture("a 國\na 甲\na 乙\na 丙\na 丁");
    for bad in ["ban=1", "ban=true\nban=false", "x=true"] {
        assert!(bad.parse::<Settings>().is_err())
    }
    let f = forms();
    assert_eq!(
        visible(&f.rank(d.query("a"), Settings::default()).unwrap()),
        ["國", "甲", "乙", "丙", "国", "丁"]
    );
    assert_eq!(
        visible(
            &f.rank(d.query("a"), "reserve=false".parse().unwrap())
                .unwrap()
        )[5],
        "国"
    );
    assert!(
        Forms::parse("國\t国", None)
            .unwrap()
            .rank(d.query("a"), "ban=true".parse().unwrap())
            .is_err()
    );
}
