use keyboard::*;
#[test]
fn malformed() {
    assert!(
        Dictionary::parse("[DATA]\na 明天", "漢字\t倉頡碼\t標註", "")
            .err()
            .unwrap()
            .contains(":2")
    );
    assert!(Dictionary::parse("[DATA]", "漢字\t倉頡碼\t標註\n明", "").is_err());
}
#[test]
fn digest() {
    let dir = std::env::temp_dir().join(format!("keyboard-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    assert!(checked(&dir, CJ3).is_err());
    std::fs::write(dir.join(CJ3), "wrong").unwrap();
    assert!(checked(&dir, CJ3).unwrap_err().contains("SHA-256"));
    std::fs::remove_file(dir.join(CJ3)).unwrap();
    std::fs::remove_dir(dir).unwrap()
}
#[test]
fn merge() {
    let d = Dictionary::parse(
        "[DATA]\nab 明\nab 明\naa 明\nzxaa 　",
        "漢字\t倉頡碼\t標註\n明\tab\t[O]",
        "",
    )
    .unwrap();
    assert_eq!(d.stats(None), [3, 2, 1, 0]);
    let v: Vec<_> = d.codes('明').collect();
    assert_eq!(v.len(), 2);
    assert_eq!(v[0].1.len(), 3);
    assert_eq!(v[0].1[2].note, "[O]")
}
#[test]
#[ignore]
fn full_stats() {
    let d = Dictionary::load(std::path::Path::new(&std::env::var("D").unwrap())).unwrap();
    assert_eq!(d.stats(Some(3)), [116455, 102544, 524, 0]);
    assert_eq!(d.stats(Some(5)), [132441, 103602, 1524, 0]);
    assert_eq!(d.stats(None), [139221, 103943, 1949, 0]);
}
// 逐組驗證反查和原碼索引；全未知路徑逐碼長對照，不截斷。
#[test]
#[ignore]
fn all_pairs() {
    use std::collections::HashSet;
    let mut d = Dictionary::load(std::env::var("D").unwrap().as_ref()).unwrap();
    let mut pairs = HashSet::new();
    for c in d.glyphs() {
        for (code, _) in d.codes(c) {
            assert!(pairs.insert((code.to_owned(), c)))
        }
    }
    assert_eq!(pairs.len(), 139221);
    let codes: HashSet<_> = pairs.iter().map(|(k, _)| k).collect();
    let mut n = 0;
    for k in codes {
        for p in d.query(k) {
            if p.match_type == Match::Literal {
                assert_eq!(p.code, *k);
                assert!(pairs.contains(&(p.code, p.text.parse().unwrap())));
                n += 1
            }
        }
    }
    assert_eq!(n, pairs.len());
    pairs.retain(|(k, _)| !k.contains('z'));
    for len in 1..=5 {
        for p in d.query(&"z".repeat(len)) {
            if p.match_type == Match::Wildcard {
                assert_eq!(p.code.len(), len);
                assert!(pairs.remove(&(p.code, p.text.parse().unwrap())))
            }
        }
    }
    assert!(pairs.is_empty())
}
