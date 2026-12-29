//! 不知道倉頡碼的中文資源。字串集中儲存；方案索引只需保存列號。
use crate::{FREQ, Forms, checked};
use std::{collections::HashMap, path::Path, sync::Arc};
pub const HK: &str = "rime-cantonese_jyut6ping3.words.dict.yaml";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Term<'a> {
    pub text: &'a str,
    pub frequency: u64,
    pub source: &'static str,
}
struct Row {
    start: u32,
    len: u32,
    frequency: u64,
    hk: bool,
}
impl Row {
    fn text<'a>(&self, blob: &'a str) -> &'a str {
        &blob[self.start as usize..][..self.len as usize]
    }
}
#[derive(Default)]
pub struct ZhLexicon {
    blob: String,
    rows: Vec<Row>,
    pub(crate) singles: Arc<HashMap<char, u64>>,
}
impl ZhLexicon {
    pub fn load(dir: &Path) -> Result<Arc<Self>, String> {
        Ok(Arc::new(Self::parse(
            &checked(dir, FREQ)?,
            &checked(dir, HK)?,
        )?))
    }
    pub fn parse(essay: &str, hk: &str) -> Result<Self, String> {
        let mut blob = String::new();
        let mut rows = vec![];
        let mut singles = HashMap::new();
        for (name, data) in [(FREQ, essay), (HK, hk)] {
            let local = name == HK;
            let mut lines = data.lines().enumerate();
            if local && lines.find(|(_, s)| *s == "...").is_none() {
                return Err(format!("{name}: 缺資料區"));
            }
            for (i, line) in lines {
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                let bad = || format!("{name}:{}", i + 1);
                let (text, n) = line.split_once('\t').ok_or_else(bad)?;
                if text.is_empty() {
                    return Err(bad());
                }
                let frequency = if local {
                    1
                } else {
                    n.parse().map_err(|_| bad())?
                };
                if !local && let Ok(ch) = text.parse::<char>() {
                    singles.insert(ch, frequency);
                }
                rows.push(Row {
                    start: blob.len().try_into().map_err(|_| bad())?,
                    len: text.len().try_into().map_err(|_| bad())?,
                    frequency,
                    hk: local,
                });
                blob.push_str(text);
            }
        }
        rows.sort_unstable_by_key(|r| (r.text(&blob), r.hk, std::cmp::Reverse(r.frequency)));
        rows.dedup_by_key(|r| (r.text(&blob), r.hk));
        Ok(Self {
            blob,
            rows,
            singles: Arc::new(singles),
        })
    }
    pub(crate) fn term(&self, i: usize) -> Term<'_> {
        let r = &self.rows[i];
        Term {
            text: r.text(&self.blob),
            frequency: r.frequency,
            source: if r.hk { HK } else { FREQ },
        }
    }
    pub fn terms(&self) -> impl Iterator<Item = Term<'_>> {
        (0..self.rows.len()).map(|i| self.term(i))
    }
    pub fn lookup<'a>(&'a self, text: &'a str) -> impl Iterator<Item = Term<'a>> {
        let i = self.rows.partition_point(|r| r.text(&self.blob) < text);
        (i..self.rows.len())
            .map(|i| self.term(i))
            .take_while(move |t| t.text == text)
    }
}
#[derive(Clone)]
pub struct ZhResources {
    pub lexicon: Arc<ZhLexicon>,
    pub forms: Forms,
}
impl ZhResources {
    pub fn load(dir: &Path, reverse: bool) -> Result<Self, String> {
        Ok(Self {
            lexicon: ZhLexicon::load(dir)?,
            forms: Forms::load(dir, reverse)?,
        })
    }
}
