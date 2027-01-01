use super::*;
use std::path::Path as Dir;
use std::sync::Arc;
type Key = [u8; 20];
struct Word {
    key: Key,
    row: usize,
}
pub struct Chinese {
    dict: Dictionary,
    words: Vec<Word>,
    lexicon: Arc<ZhLexicon>,
}
impl Chinese {
    pub fn load(dir: &Dir) -> Result<Self, String> {
        Self::load_with(dir, ZhLexicon::load(dir)?)
    }
    pub fn load_with(dir: &Dir, lexicon: Arc<ZhLexicon>) -> Result<Self, String> {
        let d = Dictionary::parse(&checked(dir, CJ3)?, &checked(dir, CJ5)?, "")?;
        Ok(Self::from_lexicon(d, lexicon))
    }
    pub fn new(dict: Dictionary, freq: &str, hk: &str) -> Result<Self, String> {
        Ok(Self::from_lexicon(
            dict,
            Arc::new(ZhLexicon::parse(freq, hk)?),
        ))
    }
    pub fn from_lexicon(mut dict: Dictionary, lexicon: Arc<ZhLexicon>) -> Self {
        if dict.weights.is_empty() {
            dict.weights = lexicon.singles.clone()
        }
        let mut words = vec![];
        for (row, t) in lexicon.terms().enumerate() {
            let s = t.text;
            if !(2..=4).contains(&s.chars().count()) {
                continue;
            }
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
            words.extend(keys.into_iter().map(|(key, _)| Word { key, row }));
        }
        words.sort_unstable_by_key(|w| (w.key, w.row));
        words.dedup_by_key(|w| (w.key, w.row));
        Self {
            dict,
            words,
            lexicon,
        }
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
            let term = self.lexicon.term(w.row);
            let text = term.text.into();
            out.push(Path {
                text,
                provider_id: "cangjie",
                language: "zh",
                script: "Hani",
                match_type: kind,
                score: term.frequency,
                consumed_length: len,
                comment: String::new(),
                code: String::from_utf8(key[..len].to_vec()).unwrap(),
                evidence: vec![],
                traditional_from: None,
                simplified_from: None,
                origin: Some(term.source.into()),
                calibrated: 0,
                adjustment: 0,
                source_slot: None,
                callback_id: None,
            })
        }
    }
}
impl Provider for Chinese {
    fn family(&self) -> MethodFamily {
        MethodFamily::Shape
    }
    fn can_handle(&self, s: &str) -> bool {
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase())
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

// 方案內的碰撞只看有效原碼；保留原頻率、覆寫和其他來源的獨立校準值。
pub(crate) fn prefer_full_code(q: &str, paths: &mut [Path], notes: &mut Vec<String>) {
    if q.len() > 5 || q.contains('z') {
        return;
    }
    let full = |p: &Path| {
        p.provider_id == "cangjie"
            && p.consumed_length == q.len()
            && p.code == q
            && p.simplified_from.is_none()
            && p.traditional_from.is_none()
    };
    let Some(floor) = paths
        .iter()
        .filter(|p| full(p) && p.match_type == Match::Literal && p.text.chars().count() == 1)
        .map(|p| p.calibrated)
        .min()
    else {
        return;
    };
    for p in paths
        .iter_mut()
        .filter(|p| full(p) && p.match_type == Match::Phrase && p.text.chars().count() == 2)
    {
        let old = p.calibrated;
        p.calibrated = old.min(floor - 1);
        notes.push(format!(
            "倉頡整碼單字優先：{} 切分詞 {old} → {}",
            p.text, p.calibrated
        ))
    }
}
