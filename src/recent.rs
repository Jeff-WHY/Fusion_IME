//! 只保存確認文字和勝出來源，不保存組字、拆碼或回呼。舊檔不讀、不改。
use crate::{Config, Forms, Path};
use std::{
    collections::HashMap,
    fs,
    io::{self, Write},
    path::PathBuf,
};
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Record {
    pub text: String,
    pub route: String,
}
fn eligible(s: &str) -> bool {
    !s.is_empty() && s.chars().count() <= 32 && s.chars().all(char::is_alphabetic)
}
fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-.".contains(&c))
}
impl Record {
    pub fn valid(&self) -> bool {
        eligible(&self.text)
            && self.route.split(',').all(|segment| {
                segment
                    .split_once(':')
                    .is_some_and(|(lang, id)| identifier(lang) && (id == "*" || identifier(id)))
            })
    }
    pub fn visible(&self, c: &Config, f: &Forms, names: &[(&str, &str)]) -> bool {
        f.allowed(&self.text, c)
            && self.route.split(',').all(|segment| {
                segment.split_once(':').is_some_and(|(lang, id)| {
                    names.iter().any(|&(provider, l)| {
                        l == lang && (id == "*" || id == provider) && c.triggered(provider, l, None)
                    })
                })
            })
    }
    pub fn last_language(&self) -> Option<&str> {
        self.route
            .rsplit(',')
            .next()?
            .split_once(':')
            .map(|(lang, _)| lang)
    }
    pub fn english(&self) -> bool {
        self.route
            .rsplit(',')
            .next()
            .is_some_and(|x| x.starts_with("en:"))
    }
    fn matches(&self, p: &Path) -> bool {
        self.text == p.text
            && self
                .route
                .split_once(':')
                .is_some_and(|(lang, id)| lang == p.language && id == p.provider_id)
    }
}
#[derive(Default)]
pub(crate) struct Recent {
    pub path: Option<PathBuf>,
    ram: bool,
    words: Vec<Record>,
    pairs: Vec<(Record, Record)>,
    previous: Option<Record>,
    loaded: bool,
    public: HashMap<String, Vec<(String, u64, &'static str)>>,
}
impl Recent {
    pub fn new(path: PathBuf, essay: &str) -> Self {
        let mut name = path.into_os_string();
        name.push(".v2");
        Self::build(Some(name.into()), essay)
    }
    pub fn session(essay: &str) -> Self {
        Self::build(None, essay)
    }
    pub fn enabled(&self) -> bool {
        self.ram || self.path.is_some()
    }
    fn build(path: Option<PathBuf>, essay: &str) -> Self {
        let mut m = Self {
            ram: path.is_none(),
            path,
            ..Self::default()
        };
        for line in essay.lines() {
            let Some((word, n)) = line.split_once('\t') else {
                continue;
            };
            let Ok(n) = n.parse::<u64>() else { continue };
            if n < 1000 || word.is_ascii() || !eligible(word) || word.chars().count() > 4 {
                continue;
            }
            for (i, _) in word.char_indices().skip(1) {
                let (head, tail) = word.split_at(i);
                m.public
                    .entry(head.into())
                    .or_default()
                    .push((tail.into(), n, "zh:*"))
            }
        }
        for (a, b, route) in [
            ("hello", "world", "en:*"),
            ("更新", "firmware", "en:*"),
            ("firmware", "版本", "zh:*"),
            ("明天", "去", "zh:*"),
        ] {
            m.public
                .entry(a.into())
                .or_default()
                .push((b.into(), 4000, route))
        }
        m
    }
    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }
    pub fn bonus(&self, p: &Path) -> i64 {
        let base = if self.words.iter().any(|x| x.matches(p)) {
            8
        } else {
            0
        };
        let Some(prev) = &self.previous else {
            return base;
        };
        base + self
            .pairs
            .iter()
            .filter(|(a, b)| a == prev && b.matches(p))
            .take(3)
            .count() as i64
            * 6
    }
    pub fn boundary(&mut self) {
        self.previous = None
    }
    pub fn panel(&self, c: &Config, f: &Forms, names: &[(&str, &str)]) -> Vec<Record> {
        let mut v = vec![];
        for w in &self.words {
            if w.visible(c, f, names) && !v.iter().any(|r: &Record| r.text == w.text) {
                v.push(w.clone())
            }
        }
        v
    }
    pub fn prepare(&mut self) {
        if self.loaded {
            return;
        }
        let Some(path) = self.path.as_ref() else {
            return;
        };
        self.loaded = true;
        let data = match fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return,
            Err(_) => {
                self.path = None;
                return;
            }
        };
        if !self.decode(&data) {
            self.path = None;
            self.words.clear();
            self.pairs.clear();
            eprintln!("不支援的近期詞格式，保留原檔並停用記憶")
        }
    }
    fn decode(&mut self, data: &str) -> bool {
        let mut lines = data.lines();
        if lines.next() != Some("keyboard-recent-v2") {
            return false;
        }
        for line in lines {
            let fields: Vec<_> = line.split('\t').collect();
            let record = |text: &str, route: &str| Record {
                text: text.into(),
                route: route.into(),
            };
            match fields.as_slice() {
                ["W", t, r] if self.words.len() < 100 => self.words.push(record(t, r)),
                ["P", a, b, x, y] if self.pairs.len() < 200 => {
                    self.pairs.push((record(a, x), record(b, y)))
                }
                _ => return false,
            }
        }
        self.words.iter().all(Record::valid)
            && self.pairs.iter().all(|(a, b)| a.valid() && b.valid())
    }
    fn save(&self) -> io::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut opts = fs::OpenOptions::new();
        opts.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut file = opts.open(&tmp)?;
        let result = (|| {
            writeln!(file, "keyboard-recent-v2")?;
            for w in &self.words {
                writeln!(file, "W\t{}\t{}", w.text, w.route)?
            }
            for (a, b) in &self.pairs {
                writeln!(file, "P\t{}\t{}\t{}\t{}", a.text, b.text, a.route, b.route)?
            }
            drop(file);
            fs::rename(&tmp, path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result
    }
    pub fn confirm(&mut self, w: Record) {
        if !self.enabled() || !w.valid() {
            self.boundary();
            return;
        }
        self.prepare();
        if !self.enabled() {
            return;
        }
        self.words.retain(|x| x != &w);
        self.words.insert(0, w.clone());
        self.words.truncate(100);
        if let Some(a) = self.previous.replace(w.clone()) {
            self.pairs.insert(0, (a, w));
            self.pairs.truncate(200)
        }
        if self.save().is_err() {
            eprintln!("無法儲存最近詞")
        }
    }
    pub fn predictions(
        &self,
        w: &str,
        c: &Config,
        f: &Forms,
        names: &[(&str, &str)],
    ) -> Vec<Record> {
        let mut v: Vec<_> = self
            .public
            .get(w)
            .into_iter()
            .flatten()
            .filter_map(|(t, n, route)| {
                let dst = Record {
                    text: t.clone(),
                    route: (*route).into(),
                };
                if !dst.visible(c, f, names) {
                    return None;
                }
                let count = self
                    .pairs
                    .iter()
                    .filter(|(a, b)| {
                        Some(a) == self.previous.as_ref()
                            && b.text == *t
                            && b.visible(c, f, names)
                            && b.route
                                .rsplit(',')
                                .next()
                                .and_then(|r| r.split_once(':'))
                                .map(|x| x.0)
                                == route.split_once(':').map(|x| x.0)
                    })
                    .count()
                    .min(10);
                Some((dst, n.saturating_mul(10 + count as u64)))
            })
            .collect();
        v.sort_by_key(|(_, score)| std::cmp::Reverse(*score));
        let mut words = vec![];
        for (t, _) in v {
            if !words.iter().any(|x: &Record| x.text == t.text) {
                words.push(t)
            }
            if words.len() == 5 {
                break;
            }
        }
        words
    }
}
