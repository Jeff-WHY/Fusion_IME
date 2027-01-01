use keyboard::*;
fn main() -> Result<(), String> {
    let root = std::path::Path::new("data");
    let d = Dictionary::load(root)?;
    let codes: std::collections::BTreeSet<_> = d
        .glyphs()
        .flat_map(|c| d.codes(c).map(|(q, _)| q))
        .filter(|q| !q.contains('z'))
        .collect();
    let mut s = Session::load(root, Config::default())?;
    let mut hits = 0;
    for q in &codes {
        s.replace(q);
        let p = &s.results().items[0].primary;
        if p.provider_id == "cangjie"
            && p.match_type == Match::Literal
            && p.consumed_length == q.len()
            && p.simplified_from.is_none()
        {
            hits += 1
        } else {
            println!("miss {q}")
        }
    }
    println!("{hits}/{}", codes.len());
    assert_eq!(hits, codes.len());
    Ok(())
}
