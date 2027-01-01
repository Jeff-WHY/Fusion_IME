//! 與 RC1 調參例分開的小型意圖集，無私人歷史。
use keyboard::{Confidence::*, *};
use std::{collections::BTreeMap, time::Instant};
fn main() -> Result<(), String> {
    let mut s = Session::load("data".as_ref(), Config::default())?;
    let cases = [
        ("short", "ab", "明"),
        ("short", "gi", "去"),
        ("short", "mwsl", "面"),
        ("word", "hi", "hi"),
        ("word", "screen", "screen"),
        ("word", "device", "device"),
        ("tech", "wifi", "wifi"),
        ("tech", "debug", "debug"),
        ("tech", "pc", "pc"),
        ("typo", "udpate", "update"),
        ("typo", "keybaord", "keyboard"),
        ("typo", "moues", "mouse"),
        ("typo", "systm", "system"),
        ("ambiguous", "worl", "world"),
        ("ambiguous", "helo", "hello"),
        ("none", "qvxkqvxkqvxkqvxk", ""),
        ("none", "zzqxxqzzqqqqqq", ""),
    ];
    for (mode, settings) in [
        ("B", ""),
        ("C", "trusted_word.hi=true"),
        ("B+15", "english_bias=15"),
    ] {
        let mut groups = BTreeMap::new();
        let mut times = vec![];
        for (bucket, q, target) in cases {
            let en = bucket != "short";
            s.configure(format!("english_first={en}\n{settings}").parse()?)?;
            s.replace(q);
            let r = s.results();
            let rank = r.items.iter().position(|c| c.primary.text == target);
            let confident = r.confidence.iter().any(|(_, g)| matches!(g, E1 | E2));
            let high = r.confidence.iter().any(|(_, g)| *g == E2);
            let m = groups.entry(bucket).or_insert([0usize; 7]);
            let first = rank == Some(0);
            let wrong = r
                .items
                .first()
                .is_some_and(|c| c.primary.language == "en" && !first);
            for (v, n) in m.iter_mut().zip([
                true,
                first,
                rank.is_some_and(|n| n < 5),
                !confident,
                high,
                high && first,
                wrong,
            ]) {
                *v += usize::from(n)
            }
            for _ in 0..100 {
                let t = Instant::now();
                s.replace(q);
                times.push(t.elapsed().as_nanos())
            }
        }
        times.sort_unstable();
        println!(
            "{mode} n/top1/top5/abstain/E2/E2top1/otherEnglishFirst {groups:?} p99={}ns",
            times[times.len() * 99 / 100 - 1]
        );
    }
    Ok(())
}
