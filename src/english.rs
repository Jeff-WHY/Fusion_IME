use super::*;
use std::{
    collections::BTreeMap,
    io::{self, BufRead, BufReader, Write},
    path::Path as Dir,
    process::{Child, ChildStdout, Command, Stdio},
};
pub const EN: &str = "SymSpell_frequency_dictionary_en_82_765.txt";
// 只送 ASCII 詞，禁用個人設定、個人字典與持久修正紀錄。
struct Speller {
    child: Child,
    reader: BufReader<ChildStdout>,
}
impl Drop for Speller {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Speller {
    fn open() -> io::Result<Self> {
        let mut child = Command::new("aspell")
            .env_clear()
            .env("HOME", "/nonexistent")
            .args([
                "-a",
                "--lang=en_US",
                "--per-conf=/dev/null",
                "--home-dir=/nonexistent",
                "--encoding=utf-8",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let reader = BufReader::new(child.stdout.take().unwrap());
        let mut s = Self { child, reader };
        s.line()?;
        Ok(s)
    }
    fn line(&mut self) -> io::Result<String> {
        let mut s = String::new();
        if self.reader.read_line(&mut s)? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        Ok(s)
    }
    fn suggest(&mut self, q: &str) -> io::Result<Vec<String>> {
        writeln!(self.child.stdin.as_mut().unwrap(), "^{q}")?;
        let mut words = vec![];
        loop {
            let line = self.line()?;
            if line.trim().is_empty() {
                break;
            }
            if let Some((_, list)) = line.trim().split_once(": ") {
                words.extend(list.split(", ").map(str::to_ascii_lowercase))
            }
        }
        Ok(words)
    }
}
pub struct English {
    words: BTreeMap<String, u64>,
    speller: Option<Speller>,
}
impl English {
    pub fn load(dir: &Dir) -> Result<Self, String> {
        let mut e = Self::parse(&checked(dir, EN)?)?;
        // Windows 測試包不搜尋或啟動旁邊的外部程式。
        if !cfg!(target_os = "linux") || std::env::var_os("KEYBOARD_NO_ASPELL").is_some() {
            return Ok(e);
        }
        match Speller::open() {
            Ok(s) => e.speller = Some(s),
            Err(err) => eprintln!("Aspell: {err}；改用詞表查詢及內建糾錯"),
        };
        Ok(e)
    }
    pub fn parse(s: &str) -> Result<Self, String> {
        let mut words = BTreeMap::new();
        for (i, l) in s.trim_start_matches('\u{feff}').lines().enumerate() {
            let bad = || format!("{EN}:{}", i + 1);
            let (w, n) = l.split_once(' ').ok_or_else(bad)?;
            words.insert(w.into(), n.parse().map_err(|_| bad())?);
        }
        Ok(Self {
            words,
            speller: None,
        })
    }
}
fn casing(input: &str, word: &str) -> String {
    if input.eq_ignore_ascii_case(word) {
        return input.into();
    }
    if input.bytes().all(|b| b.is_ascii_uppercase()) {
        return word.to_ascii_uppercase();
    }
    let mut text = word.to_string();
    if input.as_bytes()[0].is_ascii_uppercase() {
        text[..1].make_ascii_uppercase()
    }
    text
}
// Aspell 的長距離建議不應佔用短倉頡碼的英文保留位。
fn plausible(q: &str, w: &str) -> bool {
    if !w.is_ascii() || w.len().abs_diff(q.len()) > 2 {
        return false;
    }
    fn close(a: &[u8], b: &[u8], budget: usize) -> bool {
        if a.is_empty() || b.is_empty() {
            return a.len() + b.len() <= budget;
        }
        if a[0] == b[0] {
            return close(&a[1..], &b[1..], budget);
        }
        if budget == 0 {
            return false;
        }
        let n = budget - 1;
        close(&a[1..], &b[1..], n)
            || close(&a[1..], b, n)
            || close(a, &b[1..], n)
            || (a.len() > 1
                && b.len() > 1
                && a[0] == b[1]
                && a[1] == b[0]
                && close(&a[2..], &b[2..], n))
    }
    close(q.as_bytes(), w.as_bytes(), if q.len() < 6 { 1 } else { 2 })
}
impl Provider for English {
    fn can_handle(&self, s: &str) -> bool {
        (1..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphabetic())
    }
    fn query(&mut self, s: &str) -> Vec<Path> {
        if !self.can_handle(s) {
            return vec![];
        }
        let q = s.to_ascii_lowercase();
        let mut out = vec![];
        let mut add = |w: &str, score, kind, source: &str| {
            out.push(Path {
                text: casing(s, w),
                provider_id: "english",
                language: "en",
                script: "Latn",
                match_type: kind,
                score,
                consumed_length: s.len(),
                comment: String::new(),
                code: q.clone(),
                evidence: vec![],
                traditional_from: None,
                simplified_from: None,
                origin: Some(source.to_owned()),
                calibrated: 0,
                adjustment: 0,
                source_slot: None,
                callback_id: None,
            })
        };
        let mut corrections = BTreeMap::new();
        if let Some(&f) = self.words.get(&q) {
            add(&q, f, Match::Literal, EN)
        } else if q.len() >= 3
            && let Some(speller) = &mut self.speller
        {
            match speller.suggest(&q) {
                Ok(words) => {
                    for w in words {
                        if plausible(&q, &w)
                            && let Some(&f) = self.words.get(&w)
                        {
                            corrections.insert(w, (f, "Aspell + SymSpell"));
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Aspell: {e}");
                    self.speller = None
                }
            }
        }
        // 無外部引擎時，用詞表核對一個編輯步驟，包括首字錯誤及相鄰換位。
        if self.speller.is_none() && q.len() >= 3 && !self.words.contains_key(&q) {
            let mut candidate = q.clone();
            let mut check = |word: &str| {
                if let Some(&freq) = self.words.get(word) {
                    corrections.insert(word.to_owned(), (freq, EN));
                }
            };
            for i in 0..=q.len() {
                if i < q.len() {
                    candidate.remove(i);
                    check(&candidate);
                    for c in 'a'..='z' {
                        candidate.insert(i, c);
                        check(&candidate);
                        candidate.remove(i);
                    }
                    candidate.clone_from(&q);
                }
                if i + 1 < q.len() {
                    let c = candidate.remove(i);
                    candidate.insert(i + 1, c);
                    check(&candidate);
                    candidate.clone_from(&q);
                }
                for c in 'a'..='z' {
                    candidate.insert(i, c);
                    check(&candidate);
                    candidate.remove(i);
                }
            }
        }
        // Aspell 偶爾漏掉重複鍵加漏字的組合。只搜尋同首兩碼的詞表區段。
        if q.len() > 5 && corrections.is_empty() && !self.words.contains_key(&q) {
            let prefix = &q[..2];
            for (word, &freq) in self
                .words
                .range(prefix.to_owned()..)
                .take_while(|(w, _)| w.starts_with(prefix))
            {
                if plausible(&q, word) {
                    corrections.entry(word.clone()).or_insert((freq, EN));
                }
            }
        }
        for (word, &(freq, source)) in &corrections {
            add(word, freq, Match::Correction, source)
        }
        // 長詞先糾錯，再從最可信的詞幹補充同族詞，避免補入無關短詞。
        if q.len() >= 8
            && let Some((best, _)) = corrections.iter().max_by_key(|(_, v)| v.0)
            && best.len() >= 8
        {
            let stem = best.strip_suffix('y').unwrap_or(best);
            let mut related: Vec<_> = self
                .words
                .range(stem.to_owned()..)
                .take_while(|(w, _)| w.starts_with(stem))
                .filter(|(w, _)| {
                    w.len() >= best.len() && !corrections.contains_key(*w) && !w.starts_with(&q)
                })
                .collect();
            related.sort_by_key(|(_, f)| std::cmp::Reverse(**f));
            for (w, &f) in related.into_iter().take(4) {
                add(w, f, Match::Completion, "SymSpell (corrected prefix)")
            }
        }
        if q.len() >= 2 {
            let mut prefix: Vec<_> = self
                .words
                .range(q.clone()..)
                .take_while(|(w, _)| w.starts_with(&q))
                .filter(|(w, _)| w.len() > q.len())
                .collect();
            prefix.sort_by_key(|(_, f)| std::cmp::Reverse(**f));
            for (w, &f) in prefix.into_iter().take(12) {
                add(w, f, Match::Completion, EN)
            }
        }
        out
    }
}
