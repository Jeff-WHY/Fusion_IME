//! 固定公開輸入的倉頡單開回歸摘要；包含所有候選、次序、分數及路徑。
use keyboard::*;
use sha2::{Digest, Sha256};
fn main() -> Result<(), String> {
    let mut s = Session::new(Forms::load("data".as_ref(), true)?, Config::default())?;
    s.add("cangjie", "zh", Chinese::load("data".as_ref())?);
    let mut digest = Sha256::new();
    for line in include_str!("../research/rc1.tsv").lines().chain([
        "azc", "zxaa", "abmkgi", "cangjie", "my", "mks", "thsi", "zz",
    ]) {
        let q = line.split('\t').next().unwrap();
        s.replace(q);
        digest.update(format!("{q}:{:?}\n", s.results().items));
    }
    for b in digest.finalize() {
        print!("{b:02x}")
    }
    println!();
    Ok(())
}
