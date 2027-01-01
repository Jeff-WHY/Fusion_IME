#![forbid(unsafe_code)]
use keyboard::*;
use std::{env, fs, hint::black_box, path::Path, time::Instant};
fn memory(label: &str) {
    if let Ok(s) = fs::read_to_string("/proc/self/smaps_rollup") {
        println!(
            "{label}: {}",
            s.lines()
                .filter(|l| l.starts_with("Rss:")
                    || l.starts_with("Pss:")
                    || l.starts_with("Private_"))
                .collect::<Vec<_>>()
                .join(" ")
        )
    }
}
fn main() -> Result<(), String> {
    let start = Instant::now();
    let arg = env::args().nth(1).ok_or("baseline DIR")?;
    let dir = Path::new(&arg);
    let mut r = Registry::default();
    r.register(Dictionary::load(dir)?);
    let forms = Forms::load(dir, false)?;
    let mut lookup = |code: &str| {
        r.query(black_box(code), |raw| forms.rank(raw, Settings::default()))
            .unwrap()
    };
    let first = lookup("wirm");
    println!("startup {:?}", start.elapsed());
    assert_eq!(first.items[0].primary.text, "國");
    if env::args().nth(2).as_deref() == Some("cold") {
        return Ok(());
    }
    memory("ready");
    for k in [
        "mwyl", "mwsl", "ab", "wirm", "wmgi", "zxaa", "anmk", "abmk", "zb", "azc", "bkzzf", "az",
        "zz", "za", "zmgi", "zzzzz",
    ] {
        let n = if k == "zzzzz" { 100 } else { 10000 };
        let mut samples = Vec::with_capacity(n);
        let count = lookup(k).items.len();
        for _ in 0..n {
            let t = Instant::now();
            let result = black_box(lookup(k));
            samples.push(t.elapsed().as_nanos());
            assert_eq!(result.items.len(), count)
        }
        samples.sort_unstable();
        println!(
            "{k} {count} {n} ns p50/p95/p99/max {} {} {} {}",
            samples[n / 2 - 1],
            samples[n * 95 / 100 - 1],
            samples[n * 99 / 100 - 1],
            samples[n - 1]
        );
        if k == "zmgi" {
            memory("warm")
        }
    }
    memory("stress");
    Ok(())
}
