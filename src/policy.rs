use super::*;
use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
    path::Path as Dir,
};
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub convert: bool,
    pub ban: bool,
    pub reserve: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            convert: true,
            ban: false,
            reserve: true,
        }
    }
}
impl std::str::FromStr for Settings {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let mut cfg = Self::default();
        let mut seen = HashSet::new();
        for (i, l) in s.lines().enumerate() {
            let l = l.trim();
            if l.is_empty() || l.starts_with('#') {
                continue;
            }
            let bad = || format!("設定第 {} 行錯誤或重複：{l}", i + 1);
            let (k, v) = l.split_once('=').ok_or_else(bad)?;
            if !seen.insert(k) {
                return Err(bad());
            }
            let field = match k {
                "convert" => &mut cfg.convert,
                "ban" => &mut cfg.ban,
                "reserve" => &mut cfg.reserve,
                _ => return Err(bad()),
            };
            *field = v.parse().map_err(|_| bad())?;
        }
        Ok(cfg)
    }
}
type Table = HashMap<char, Vec<char>>;
fn table(name: &str, s: &str) -> Result<Table, String> {
    let mut t = Table::new();
    for (i, l) in s.lines().enumerate() {
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let bad = || format!("{name}:{} 格式錯誤", i + 1);
        let (k, v) = l.split_once('\t').ok_or_else(bad)?;
        let vals = v
            .split(' ')
            .map(str::parse::<char>)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| bad())?;
        if t.insert(k.parse().map_err(|_| bad())?, vals).is_some() {
            return Err(bad());
        }
    }
    Ok(t)
}
#[derive(Debug, PartialEq, Eq, Hash)]
pub enum Form {
    Traditional,
    Simplified,
    Shared,
    NonHan,
    Unknown,
}
pub struct Forms {
    ts: Table,
    st: Option<Table>,
}
impl Forms {
    pub fn load(dir: &Dir, filter: bool) -> Result<Self, String> {
        Self::parse(
            &checked(dir, TS)?,
            filter.then(|| checked(dir, ST)).transpose()?.as_deref(),
        )
    }
    pub fn parse(ts: &str, st: Option<&str>) -> Result<Self, String> {
        Ok(Self {
            ts: table(TS, ts)?,
            st: st.map(|s| table(ST, s)).transpose()?,
        })
    }
    pub fn classify(&self, c: char) -> Form {
        // ST 自含代表共用；只把有 TS 回證的非自含關係當簡體專用。
        if let Some(v) = self.st.as_ref().and_then(|m| m.get(&c)) {
            if v.contains(&c) {
                return Form::Shared;
            }
            if v.iter()
                .any(|t| self.ts.get(t).is_some_and(|xs| xs.contains(&c)))
            {
                return Form::Simplified;
            }
            return Form::Unknown;
        }
        if let Some(v) = self.ts.get(&c) {
            return if v.contains(&c) {
                Form::Shared
            } else {
                Form::Traditional
            };
        }
        // 需求確認的共用字形，與查詢碼及排名無關。
        if include_str!("../research/shared.txt").trim().contains(c) {
            return Form::Shared;
        }
        match c {
            '〇'
            | '㐀'..='䶿'
            | '一'..='鿿'
            | '\u{f900}'..='\u{faff}'
            | '\u{20000}'..='\u{323af}' => Form::Unknown,
            _ => Form::NonHan,
        }
    }
    pub fn targets(&self, text: &str) -> &[char] {
        text.parse::<char>()
            .ok()
            .and_then(|c| self.ts.get(&c))
            .map_or(&[], Vec::as_slice)
    }
    pub fn rank(&self, raw: Vec<Path>, cfg: Settings) -> Result<Results, String> {
        let len = raw
            .iter()
            .map(|p| p.consumed_length)
            .max()
            .unwrap_or_default();
        let code = " ".repeat(len);
        self.apply(
            &code,
            raw,
            &Config {
                settings: cfg,
                ..Config::default()
            },
        )
    }
}
#[derive(Debug, PartialEq, Eq)]
pub struct Candidate {
    pub primary: Path,
    pub others: Vec<Path>,
}
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Results {
    pub items: Vec<Candidate>,
    pub blocked: Vec<Path>,
    pub promoted_from: Option<usize>,
    pub notes: Vec<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub settings: Settings,
    pub reverse: bool,
    pub reserve_en: bool,
    disabled: HashSet<String>,
    manual: HashSet<String>,
    weights: HashMap<String, i64>,
    hidden: HashSet<String>,
    pins: Vec<(String, usize)>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            reverse: false,
            reserve_en: true,
            disabled: HashSet::new(),
            manual: HashSet::new(),
            weights: HashMap::new(),
            hidden: HashSet::new(),
            pins: vec![],
        }
    }
}
impl std::str::FromStr for Config {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let mut c = Config::default();
        let mut seen = HashSet::new();
        for (i, l) in s.lines().enumerate() {
            let l = l.trim();
            if l.is_empty() || l.starts_with('#') {
                continue;
            }
            let bad = || format!("設定第 {} 行無效或重複：{l}", i + 1);
            let (k, v) = l.split_once('=').ok_or_else(bad)?;
            if !seen.insert(k) {
                return Err(bad());
            }
            let flag = || v.parse::<bool>().map_err(|_| bad());
            let parts: Vec<_> = k.split('.').collect();
            if parts.contains(&"") {
                return Err(bad());
            }
            match parts.as_slice() {
                ["convert"] => c.settings.convert = flag()?,
                ["ban"] => c.settings.ban = flag()?,
                ["reserve"] => c.settings.reserve = flag()?,
                ["reverse"] => c.reverse = flag()?,
                ["reserve_en"] => c.reserve_en = flag()?,
                ["provider", _] | ["language", _] => {
                    if !flag()? {
                        c.disabled.insert(k.into());
                    }
                }
                ["trigger", provider] => match v {
                    "manual" => {
                        c.manual.insert(provider.to_string());
                    }
                    "auto" => {}
                    _ => return Err(bad()),
                },
                [
                    "weight",
                    "language" | "script" | "provider" | "match" | "text",
                    _,
                ]
                | ["boost", _, _]
                | ["calibration", _] => {
                    let n = v.parse::<i32>().map_err(|_| bad())?;
                    c.weights.insert(k.into(), n.into());
                }
                ["hide", code, text] => {
                    if flag()? {
                        c.hidden.insert(format!("{code}.{text}"));
                    }
                }
                ["pin", code, text] => c
                    .pins
                    .push((format!("{code}.{text}"), v.parse().map_err(|_| bad())?)),
                _ => return Err(bad()),
            }
        }
        Ok(c)
    }
}
impl Config {
    pub fn enabled(&self, id: &str, lang: &str) -> bool {
        self.disabled.is_empty()
            || !self.disabled.contains(&format!("provider.{id}"))
                && !self.disabled.contains(&format!("language.{lang}"))
    }
    pub fn triggered(&self, id: &str, lang: &str, manual: Option<&str>) -> bool {
        self.enabled(id, lang) && (!self.manual.contains(id) || manual == Some(id))
    }
    fn weight(&self, k: String) -> i64 {
        self.weights.get(&k).copied().unwrap_or(0)
    }
    fn score(&self, q: &str, p: &mut Path) {
        let freq = (p.score as f64 + 1.).log2();
        let base = if p.consumed_length < q.len() {
            150 + 10 * p.consumed_length as i64
        } else {
            match p.match_type {
                Match::Phrase if q.len() <= 3 => 700,
                Match::Phrase => 900,
                Match::Literal if p.language == "en" => 850,
                Match::Literal | Match::Wildcard => 800,
                Match::Typo if q.len() <= 3 => 500,
                Match::Typo => 680,
                Match::Correction => 570,
                Match::Completion => 490,
                Match::Approximate => 300,
            }
        };
        p.calibrated = base
            + (freq * if p.language == "en" { 5. } else { 10. }).round() as i64
            + self.weight(format!("calibration.{}", p.provider_id))
            - if p.simplified_from.is_some() || p.traditional_from.is_some() {
                100
            } else {
                0
            };
        if self.weights.is_empty() {
            p.adjustment = 0;
            return;
        }
        p.adjustment = self.weight(format!("weight.language.{}", p.language))
            + self.weight(format!("weight.script.{}", p.script))
            + self.weight(format!("weight.provider.{}", p.provider_id))
            + self.weight(format!("weight.match.{:?}", p.match_type))
            + self.weight(format!("weight.text.{}", p.text))
            + self.weight(format!("boost.{q}.{}", p.text));
    }
}
impl Forms {
    pub fn validate(&self, c: &Config) -> Result<(), String> {
        if (c.settings.ban || c.reverse) && self.st.is_none() {
            Err("禁簡或反向生成需要 ST 分類資料".into())
        } else {
            Ok(())
        }
    }
    pub fn allowed(&self, s: &str, c: &Config) -> bool {
        !c.settings.ban || !s.chars().any(|x| self.classify(x) == Form::Simplified)
    }
    pub fn apply(&self, input: &str, mut raw: Vec<Path>, cfg: &Config) -> Result<Results, String> {
        self.validate(cfg)?;
        let q = input.to_ascii_lowercase();
        let mut r = Results::default();
        raw.retain(|p| cfg.enabled(p.provider_id, p.language));
        for i in 0..raw.len() {
            let p = &mut raw[i];
            if p.language != "zh" {
                continue;
            }
            let Ok(ch) = p.text.parse::<char>() else {
                continue;
            };
            p.script = match self.classify(ch) {
                Form::Simplified => "Hans",
                Form::Traditional => "Hant",
                _ => "Hani",
            };
            if p.match_type != Match::Literal {
                continue;
            }
            for reverse in [false, true] {
                let p = &raw[i];
                let map = if reverse && cfg.reverse {
                    self.st.as_ref()
                } else if !reverse && cfg.settings.convert {
                    Some(&self.ts)
                } else {
                    None
                };
                if let Some([to]) = map.and_then(|m| m.get(&ch)).map(Vec::as_slice)
                    && *to != ch
                {
                    let mut alt = p.clone();
                    alt.text = to.to_string();
                    if reverse {
                        alt.traditional_from = Some(ch);
                        alt.script = "Hant"
                    } else {
                        alt.simplified_from = Some(ch);
                        alt.script = "Hans"
                    }
                    raw.push(alt)
                }
            }
        }
        let mut kept = vec![];
        for mut p in raw {
            let hidden = !cfg.hidden.is_empty() && cfg.hidden.contains(&format!("{q}.{}", p.text));
            if !self.allowed(&p.text, cfg) || hidden {
                r.notes.push(format!(
                    "{}：{}",
                    if hidden { "條件隱藏" } else { "禁簡" },
                    p.text
                ));
                r.blocked.push(p);
                continue;
            }
            cfg.score(&q, &mut p);
            kept.push(p)
        }
        kept.sort_by_key(|p| Reverse(p.calibrated + p.adjustment));
        let mut ids = HashMap::new();
        for p in kept {
            let id = *ids.entry(p.text.clone()).or_insert(r.items.len());
            if id == r.items.len() {
                r.items.push(Candidate {
                    primary: p,
                    others: vec![],
                })
            } else {
                r.items[id].others.push(p)
            }
        }
        r.arrange(&q, cfg, self, &ids);
        Ok(r)
    }
}
impl Results {
    fn arrange(&mut self, q: &str, cfg: &Config, forms: &Forms, ids: &HashMap<String, usize>) {
        let n = self.items.len();
        if n == 0 || (cfg.pins.is_empty() && n <= 5) {
            return;
        }
        let mut slots = vec![None; n];
        let mut fixed = HashSet::new();
        for (key, pos) in &cfg.pins {
            let Some((code, text)) = key.split_once('.') else {
                continue;
            };
            if code != q {
                continue;
            }
            if let Some(&id) = ids.get(text)
                && (1..=n).contains(pos)
                && slots[pos - 1].is_none()
                && fixed.insert(id)
            {
                slots[pos - 1] = Some(id);
                self.notes.push(format!("固定 {text} → {pos}"))
            } else {
                self.notes.push(format!("固定無效或衝突 {text} → {pos}"))
            }
        }
        let mut required = vec![];
        if cfg.settings.reserve
            && cfg.settings.convert
            && let Some((i, c)) = self.items.iter().enumerate().find(|(_, c)| {
                let p = &c.primary;
                p.language == "zh"
                    && p.match_type == Match::Literal
                    && p.simplified_from.is_none()
                    && p.traditional_from.is_none()
                    && p.consumed_length == q.len()
            })
            && let [to] = forms.targets(&c.primary.text)
            && let Some(&id) = ids.get(&to.to_string())
            && id != i
        {
            required.extend([i, id])
        }
        if cfg.reserve_en
            && let Some(i) = self.items.iter().position(|c| c.primary.language == "en")
        {
            required.push(i)
        }
        required.sort_unstable();
        let mut order = (0..n).filter(|i| !fixed.contains(i));
        for slot in &mut slots {
            if slot.is_none() {
                *slot = order.next()
            }
        }
        let mut order: Vec<_> = slots.into_iter().flatten().collect();
        for &id in &required {
            if fixed.contains(&id) {
                continue;
            }
            let from = order.iter().position(|&x| x == id).unwrap();
            if from < 5 {
                continue;
            }
            if let Some(to) = (0..5)
                .rev()
                .find(|&i| !fixed.contains(&order[i]) && !required.contains(&order[i]))
            {
                let mut moving = id;
                for slot in &mut order[to..=from] {
                    if !fixed.contains(slot) {
                        std::mem::swap(slot, &mut moving)
                    }
                }
                self.promoted_from = Some(from + 1);
                self.notes.push(format!("保留 {} → {}", from + 1, to + 1))
            }
        }
        if order.iter().copied().eq(0..n) {
            return;
        }
        let mut items: Vec<_> = self.items.drain(..).map(Some).collect();
        self.items = order
            .into_iter()
            .map(|id| items[id].take().unwrap())
            .collect()
    }
}
