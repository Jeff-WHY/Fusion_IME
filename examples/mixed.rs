#![forbid(unsafe_code)]
use keyboard::*;
use std::{env, hint::black_box, time::Instant};
fn main() -> Result<(), String> {
    let d = env::args().nth(1).ok_or("mixed DIR")?;
    let mut s = Session::load(d.as_ref(), Config::default())?;
    for (label, cfg) in [("A6", "language.en=false"), ("B2", "")] {
        s.configure(cfg.parse()?)?;
        for code in [
            "ab", "abmk", "anmk", "gi", "zb", "bkzzf", "bkzzg", "wirm", "wmgi", "functoin", "hello",
        ] {
            s.replace(code);
            let mut times = Vec::with_capacity(1000);
            for _ in 0..1000 {
                let t = Instant::now();
                s.replace(black_box(code));
                times.push(t.elapsed().as_nanos())
            }
            times.sort_unstable();
            println!(
                "{label} {code} ns {} {} {} {}",
                times[499], times[949], times[989], times[999]
            )
        }
    }
    Ok(())
}
