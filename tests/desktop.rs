use keyboard::{Config, Key::*, Session};
#[test]
#[ignore]
fn warmed_navigation_and_invalidation() {
    let d = std::env::var("D").unwrap();
    let mut s = Session::load_desktop(d.as_ref(), Config::default()).unwrap();
    s.replace("zzzzz");
    assert!(s.results().items.len() >= 52665);
    let last = s.results().items.len() - 1;
    let text = s.results().items[last].primary.text.clone();
    s.focus_item(last);
    assert_eq!(s.key(Tab).commit, text);
    s.replace("zzzzz");
    let old = s.revision();
    s.configure("language.zh=false".parse().unwrap()).unwrap();
    assert!(!s.select(old, 0).learn);
    assert!(s.results().items.iter().all(|c| c.primary.language != "zh"));
    s.replace("ab");
    s.key(Left);
    s.key(Left);
    assert!(!s.key(Backspace).pass);
    assert_eq!(s.input(), "ab");
}
