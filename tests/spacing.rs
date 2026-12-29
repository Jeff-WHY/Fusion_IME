use keyboard::{Key::*, *};
fn ctx(t: &str) -> Context<'_> {
    Context {
        text: t,
        cursor: t.chars().count(),
        anchor: t.chars().count(),
        focus: 1,
    }
}
fn session() -> Session {
    let mut s = Session::new(Forms::parse("", None).unwrap(), Config::default()).unwrap();
    s.add("english","en",English::parse("hello 1\nworld 1\nreally 1\nfirmware 1\nsaid 1\nhe 1\nyesterday 1\nagain 1\njeff 1\ndon 1").unwrap());
    s
}
#[test]
fn examples() {
    for (seq, expected) in [
        ("hello , world !", "hello, world! "),
        ("Really ? !", "Really?! "),
        ("firmware ， 版本", "firmware，版本"),
        ("firmware 、 版本", "firmware、版本"),
        ("你好 ， 世界 。", "你好，世界。"),
        ("你好 「 世界 」", "你好「世界」"),
        (
            "He said \" hello \" yesterday .",
            "He said \"hello\" yesterday. ",
        ),
        ("Hello ( world ) again .", "Hello (world) again. "),
        ("\" hello ! \"", "\"hello!\" "),
        ("don ' t", "don't"),
        ("Jeff ' s", "Jeff's"),
    ] {
        for k in [Tab, Space, Number(1)] {
            let mut s = session();
            let mut a = Spacing::default();
            let mut t = String::new();
            let mut learns = 0;
            for part in seq.split_whitespace() {
                if part.len() > 1 && part.is_ascii() {
                    s.replace(part);
                    let e = a.key(&mut s, k, Some(ctx(&t)));
                    assert!(e.learn);
                    learns += 1;
                    t += &e.commit
                } else if part.chars().next().unwrap().is_alphabetic() {
                    t += part
                } else {
                    let (e, delete) =
                        a.punctuation(&mut s, part.chars().next().unwrap(), Some(ctx(&t)));
                    assert!(!e.learn);
                    if delete {
                        assert_eq!(t.pop(), Some(' '))
                    }
                    t += &e.commit;
                    if e.pass {
                        t += part
                    }
                }
            }
            assert_eq!(t, expected);
            assert_eq!(
                learns,
                seq.split_whitespace()
                    .filter(|w| w.is_ascii() && w.len() > 1)
                    .count()
            )
        }
    }
}
#[test]
fn safety() {
    for after in [
        None,
        Some(ctx("hello  ")),
        Some(ctx("jello ")),
        Some(Context {
            focus: 2,
            ..ctx("hello ")
        }),
        Some(Context {
            anchor: 1,
            ..ctx("hello ")
        }),
        Some(Context {
            cursor: 1,
            anchor: 1,
            ..ctx("hello ")
        }),
    ] {
        let mut s = session();
        let mut a = Spacing::default();
        s.replace("hello");
        a.key(&mut s, Tab, Some(ctx("")));
        let (e, d) = a.punctuation(&mut s, ',', after);
        assert!(e.pass && !d && e.commit.is_empty())
    }
}
#[test]
fn invalidation() {
    for k in [Blur, Left, Space, Esc] {
        let mut s = session();
        let mut a = Spacing::default();
        s.replace("hello");
        a.key(&mut s, Tab, Some(ctx("")));
        a.key(&mut s, k, Some(ctx("hello ")));
        assert!(!a.punctuation(&mut s, ',', Some(ctx("hello "))).1)
    }
}
