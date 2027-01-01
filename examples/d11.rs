use keyboard::{Config, Key::*, Session};
use std::time::Instant;
fn main() {
    let t = Instant::now();
    let mut s = Session::load_desktop("data".as_ref(), Config::default()).unwrap();
    println!(
        "ready {:?} {}",
        t.elapsed(),
        std::fs::read_to_string("/proc/self/status")
            .unwrap()
            .lines()
            .find(|l| l.starts_with("VmRSS"))
            .unwrap()
    );
    for text in [
        "Q".repeat(128),
        "zzzzz".into(),
        "phqm".into(),
        "cangjie".into(),
    ] {
        let mut v = [vec![], vec![]];
        for _ in 0..100 {
            for k in text
                .chars()
                .map(Letter)
                .chain(text.chars().map(|_| Backspace))
            {
                let t = Instant::now();
                s.key(k);
                v[usize::from(k == Backspace)].push(t.elapsed().as_nanos())
            }
        }
        for a in &mut v {
            a.sort_unstable();
            print!(
                "{} {} ns ",
                &text[..5.min(text.len())],
                a[(a.len() * 99).div_ceil(100) - 1]
            )
        }
        println!()
    }
}
