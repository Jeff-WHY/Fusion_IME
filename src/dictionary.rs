use super::*;
use std::path::Path as Dir;
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Write,
    process::{Command, Stdio},
};
pub const CJ3: &str = "Cangjie3-Plus_cj3.txt";
pub const CJ5: &str = "Cangjie5_Cangjie5_HK.txt";
pub const FREQ: &str = "rime-essay_essay.txt";
pub const TS: &str = "OpenCC_TSCharacters.txt";
pub const ST: &str = "OpenCC_STCharacters.txt";
// 對實際解析的同一份位元組驗證，避免檔案在兩次讀取之間被換掉。
pub fn checked(dir: &Dir, name: &str) -> Result<String, String> {
    let digest = include_str!("../research/sources.tsv")
        .lines()
        .find_map(|l| {
            let mut f = l.split('\t');
            (f.next() == Some(name)).then(|| f.next().unwrap())
        })
        .ok_or("來源不在清單")?;
    let bytes = fs::read(dir.join(name)).map_err(|e| format!("{name}: {e}"))?;
    let mut child = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("sha256sum: {e}"))?;
    let sent = child.stdin.take().unwrap().write_all(&bytes);
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    if sent.is_err() || !output.status.success() || !output.stdout.starts_with(digest.as_bytes()) {
        return Err(format!("{name}: SHA-256 不符"));
    }
    String::from_utf8(bytes).map_err(|e| format!("{name}: {e}"))
}
#[derive(Default)]
pub struct Dictionary {
    entries: Vec<(String, char, Vec<Evidence>)>,
    exact: HashMap<String, Vec<usize>>,
    reverse: HashMap<char, Vec<usize>>,
    lengths: [Vec<usize>; 6],
    positions: HashMap<(usize, usize, u8), Vec<usize>>,
    weights: HashMap<char, u64>,
}
impl Dictionary {
    pub fn load(dir: &Dir) -> Result<Self, String> {
        Self::parse(
            &checked(dir, CJ3)?,
            &checked(dir, CJ5)?,
            &checked(dir, FREQ)?,
        )
    }
    pub fn parse(three: &str, five: &str, freq: &str) -> Result<Self, String> {
        let mut d = Self::default();
        for (generation, name, header, src) in [
            (3, CJ3, "[DATA]", three),
            (5, CJ5, "漢字\t倉頡碼\t標註", five),
        ] {
            let mut rows = src.trim_start_matches('\u{feff}').lines().enumerate();
            rows.find(|(_, l)| *l == header)
                .ok_or_else(|| format!("{name}: 缺資料區"))?;
            for (i, row) in rows {
                let bad = || format!("{name}:{} 格式錯誤 {row:?}", i + 1);
                let (code, glyph, note) = if generation == 3 {
                    let (k, v) = row.split_once([' ', '\t']).ok_or_else(bad)?;
                    (k, v.trim_start_matches([' ', '\t']), "")
                } else {
                    if row == "------------------------------" {
                        continue;
                    }
                    let mut fields = row.splitn(3, '\t');
                    let v = fields.next().unwrap();
                    (
                        fields.next().ok_or_else(bad)?,
                        v,
                        fields.next().unwrap_or_default(),
                    )
                };
                if !valid(code) {
                    return Err(bad());
                }
                let ch = glyph.parse::<char>().map_err(|_| bad())?;
                let ids = d.exact.entry(code.into()).or_default();
                let id = if let Some(&id) = ids.iter().find(|&&id| d.entries[id].1 == ch) {
                    id
                } else {
                    let id = d.entries.len();
                    ids.push(id);
                    d.entries.push((code.into(), ch, vec![]));
                    d.reverse.entry(ch).or_default().push(id);
                    if !code.contains('z') {
                        d.lengths[code.len()].push(id);
                        for (pos, b) in code.bytes().enumerate() {
                            d.positions
                                .entry((code.len(), pos, b))
                                .or_default()
                                .push(id)
                        }
                    }
                    id
                };
                d.entries[id].2.push(Evidence {
                    generation,
                    line: i + 1,
                    note: note.into(),
                });
            }
        }
        for (i, line) in freq.lines().enumerate() {
            let bad = || format!("{FREQ}:{}", i + 1);
            let (word, count) = line.split_once('\t').ok_or_else(bad)?;
            let n = count.parse().map_err(|_| bad())?;
            if let Ok(c) = word.parse::<char>() {
                d.weights.insert(c, n);
            }
        }
        Ok(d)
    }
    pub fn glyphs(&self) -> impl Iterator<Item = char> + '_ {
        self.reverse.keys().copied()
    }
    pub fn codes(&self, c: char) -> impl Iterator<Item = (&str, &[Evidence])> {
        self.reverse
            .get(&c)
            .into_iter()
            .flatten()
            .map(|&i| (self.entries[i].0.as_str(), self.entries[i].2.as_slice()))
    }
    pub fn stats(&self, generation: Option<u8>) -> [usize; 4] {
        let mut s = [0; 4];
        let mut chars = HashSet::new();
        for (k, c, e) in &self.entries {
            if generation.is_none_or(|g| e.iter().any(|x| x.generation == g)) {
                s[0] += 1;
                chars.insert(c);
                s[2] += usize::from(k.contains('z'));
                s[3] += usize::from(k.len() > 5)
            }
        }
        s[1] = chars.len();
        s
    }
    fn path(&self, id: usize, kind: Match) -> Path {
        let (code, c, e) = &self.entries[id];
        let comment = if kind == Match::Wildcard {
            let roots: String = code
                .bytes()
                .map(|b| {
                    "日月金木水火土竹戈十大中一弓人心手口尸廿山女田難卜"
                        .chars()
                        .nth((b - b'a') as usize)
                        .unwrap()
                })
                .collect();
            format!("{roots} ({})", code.to_ascii_uppercase())
        } else {
            String::new()
        };
        Path {
            text: c.to_string(),
            provider_id: "cangjie",
            language: "zh",
            script: "Hani",
            match_type: kind,
            score: self.weights.get(c).copied().unwrap_or_default(),
            consumed_length: code.len(),
            comment,
            code: code.clone(),
            evidence: e.clone(),
            traditional_from: None,
            simplified_from: None,
            origin: None,
            calibrated: 0,
            adjustment: 0,
            source_slot: None,
            callback_id: None,
        }
    }
}
fn valid(s: &str) -> bool {
    (1..=5).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase())
}
impl Provider for Dictionary {
    fn can_handle(&self, input: &str) -> bool {
        valid(&input.to_ascii_lowercase())
    }
    fn query(&mut self, input: &str) -> Vec<Path> {
        let q = input.to_ascii_lowercase();
        if !valid(&q) {
            return vec![];
        }
        let mut out: Vec<_> = self
            .exact
            .get(&q)
            .into_iter()
            .flatten()
            .map(|&i| self.path(i, Match::Literal))
            .collect();
        if q.contains('z') {
            // 取最短的已知位置清單，剩餘位置再逐一核對。
            let mut pool = &self.lengths[q.len()];
            for (pos, b) in q.bytes().enumerate() {
                if b != b'z' {
                    let Some(ids) = self.positions.get(&(q.len(), pos, b)) else {
                        return out;
                    };
                    if ids.len() < pool.len() {
                        pool = ids
                    }
                }
            }
            for &i in pool {
                if q.bytes()
                    .zip(self.entries[i].0.bytes())
                    .all(|(a, b)| a == b'z' || a == b)
                {
                    out.push(self.path(i, Match::Wildcard))
                }
            }
        }
        out
    }
}
impl Dictionary {
    // 放寬一個已知位，以最短剩餘倒排表縮小範圍；只限制補充項。
    pub(crate) fn approximate(&self, q: &str) -> Vec<Path> {
        let mut best = Vec::new();
        let mut seen = HashSet::new();
        for (skip, _) in q.bytes().enumerate().filter(|(_, b)| *b != b'z') {
            let mut pool = &self.lengths[q.len()];
            for (i, b) in q.bytes().enumerate() {
                if i != skip && b != b'z' {
                    let Some(v) = self.positions.get(&(q.len(), i, b)) else {
                        pool = &self.lengths[0];
                        break;
                    };
                    if v.len() < pool.len() {
                        pool = v
                    }
                }
            }
            for &id in pool {
                let (code, c, _) = &self.entries[id];
                if q.bytes()
                    .zip(code.bytes())
                    .enumerate()
                    .all(|(i, (a, b))| a == b'z' || (a != b) == (i == skip))
                    && seen.insert(*c)
                {
                    best.push((
                        std::cmp::Reverse(self.weights.get(c).copied().unwrap_or(0)),
                        id,
                    ))
                }
            }
        }
        best.sort_unstable();
        best.into_iter()
            .take(12)
            .map(|(_, id)| {
                let mut p = self.path(id, Match::Wildcard);
                p.match_type = Match::Approximate;
                p
            })
            .collect()
    }
}
