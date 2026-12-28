use super::*;
use std::path::Path as Dir;
pub const HK: &str = "rime-cantonese_jyut6ping3.words.dict.yaml";
// 四字最多二十碼。較長組字只查可消耗的前綴，原始餘碼留在工作階段。
type Key = [u8; 20];
struct Word {
    key: Key,
    text: [char; 4],
    freq: u64,
    hk: bool,
}
pub struct Chinese {
    dict: Dictionary,
    words: Vec<Word>,
}
impl Chinese {
    pub fn load(dir: &Dir) -> Result<Self, String> {
        let freq = checked(dir, FREQ)?;
        let d = Dictionary::parse(&checked(dir, CJ3)?, &checked(dir, CJ5)?, &freq)?;
        Self::new(d, &freq, &checked(dir, HK)?)
    }
    pub fn new(dict: Dictionary, freq: &str, hk: &str) -> Result<Self, String> {
        let mut words = Vec::new();
        for (source, data) in [(false, freq), (true, hk)] {
            let mut rows = data.lines().enumerate();
            if source && rows.find(|(_, s)| *s == "...").is_none() {
                return Err(format!("{HK}: 缺資料區"));
            }
            for (i, row) in rows {
                if row.is_empty() || row.starts_with('#') {
                    continue;
                }
                let bad = || format!("{}:{}", if source { HK } else { FREQ }, i + 1);
                let (s, n) = row.split_once('\t').ok_or_else(bad)?;
                if !(2..=4).contains(&s.chars().count()) {
                    continue;
                }
                let mut text = ['\0'; 4];
                for (t, c) in text.iter_mut().zip(s.chars()) {
                    *t = c
                }
                let weight = if source {
                    1
                } else {
                    n.parse().map_err(|_| bad())?
                };
                let mut keys = vec![([0; 20], 0)];
                for c in s.chars() {
                    let mut next = vec![];
                    for (code, _) in dict.codes(c).filter(|(k, _)| !k.contains('z')) {
                        for &(mut key, pos) in &keys {
                            key[pos..pos + code.len()].copy_from_slice(code.as_bytes());
                            next.push((key, pos + code.len()))
                        }
                    }
                    keys = next;
                    if keys.is_empty() {
                        break;
                    }
                }
                words.extend(keys.into_iter().map(|(key, _)| Word {
                    key,
                    text,
                    freq: weight,
                    hk: source,
                }));
            }
        }
        words.sort_unstable_by_key(|w| (w.key, w.text, w.hk));
        words.dedup_by_key(|w| (w.key, w.text, w.hk));
        Ok(Self { dict, words })
    }
    fn single_chars(&mut self, q: &str) -> Vec<Path> {
        let mut out = self.dict.query(q);
        if !q.contains('z') {
            for i in 1..q.len() {
                out.extend(self.dict.query(&q[..i]))
            }
        }
        out
    }
    fn lookup(&self, key: Key, len: usize, kind: Match, out: &mut Vec<Path>) {
        let start = self.words.partition_point(|w| w.key < key);
        for w in self.words[start..].iter().take_while(|w| w.key == key) {
            let text = w.text.iter().take_while(|&&c| c != '\0').collect();
            out.push(Path {
                text,
                provider_id: "cangjie",
                language: "zh",
                script: "Hani",
                match_type: kind,
                score: w.freq,
                consumed_length: len,
                comment: String::new(),
                code: String::from_utf8(key[..len].to_vec()).unwrap(),
                evidence: vec![],
                traditional_from: None,
                simplified_from: None,
                origin: Some(if w.hk { HK } else { FREQ }.into()),
                calibrated: 0,
                adjustment: 0,
                source_slot: None,
                callback_id: None,
            })
        }
    }
}
impl Provider for Chinese {
    fn can_handle(&self, s: &str) -> bool {
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphabetic())
    }
    fn query(&mut self, s: &str) -> Vec<Path> {
        if !self.can_handle(s) {
            return vec![];
        }
        let q = s.to_ascii_lowercase();
        // 超過單字碼長後只保留詞語前綴，不拿短碼單字填滿候選列。
        let mut out = if q.len() <= 5 {
            self.single_chars(&q)
        } else {
            Vec::new()
        };
        if q.contains('z') && q.len() <= 5 {
            out.extend(self.dict.approximate(&q));
            return out;
        }
        let mut key = [0; 20];
        for (i, b) in q.bytes().take(20).enumerate() {
            key[i] = b;
            if i > 0 {
                self.lookup(key, i + 1, Match::Phrase, &mut out)
            }
        }
        if (3..=20).contains(&q.len()) && !q.contains('z') {
            for (i, old) in q.bytes().enumerate() {
                for b in b'a'..=b'y' {
                    if b != old {
                        key[i] = b;
                        self.lookup(key, q.len(), Match::Typo, &mut out)
                    }
                }
                key[i] = old
            }
        }
        out
    }
}
