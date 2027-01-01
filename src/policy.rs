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
#[derive(Clone)]
pub struct Forms {
    ts: std::sync::Arc<Table>,
    st: Option<std::sync::Arc<Table>>,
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
            ts: table(TS, ts)?.into(),
            st: st.map(|s| table(ST, s)).transpose()?.map(Into::into),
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
    /// 只讀反向證據；沒有載入 ST 時回傳 None，與無對應分開。
    pub fn reverse_targets(&self, c: char) -> Option<&[char]> {
        self.st
            .as_ref()
            .map(|table| table.get(&c).map_or(&[][..], Vec::as_slice))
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
    pub confidence: Vec<(String, Confidence)>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub prediction: PredictionPolicy,
    pub settings: Settings,
    pub deferred: bool,
    pub boundary_words: HashSet<String>,
    pub english_bias: u8,
    pub english_first: bool,
    pub reverse: bool,
    pub reserve_en: bool,
    disabled: HashSet<String>,
    manual: HashSet<String>,
    weights: HashMap<String, i64>,
    hidden: HashSet<String>,
    pins: Vec<(Option<String>, String, usize)>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            prediction: PredictionPolicy::default(),
            settings: Settings::default(),
            boundary_words: HashSet::new(),
            english_bias: 0,
            deferred: false,
            english_first: false,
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
                ["prediction", "shortcut_scope"] => {
                    c.prediction.scope = match v {
                        "chinese_only" => ShortcutScope::ChineseOnly,
                        "all_languages" => ShortcutScope::AllLanguages,
                        _ => return Err(bad()),
                    }
                }
                ["prediction", "shortcut"] => {
                    c.prediction.shortcut = match v {
                        "shift" => PredictionShortcut::Shift,
                        "none" => PredictionShortcut::None,
                        _ => return Err(bad()),
                    }
                }
                ["prediction", "tab"] => c.prediction.tab = flag()?,
                ["trusted_word", word] if word.bytes().all(|x| x.is_ascii_lowercase()) => {
                    if flag()? {
                        c.boundary_words.insert(word.to_string());
                    }
                }
                ["english_bias"] => {
                    c.english_bias = v.parse().map_err(|_| bad())?;
                    if c.english_bias > 20 {
                        return Err(bad());
                    }
                }
                ["deferred_space"] => c.deferred = flag()?,
                ["english_first"] => c.english_first = flag()?,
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
                | ["boost", _, _, _]
                | ["boost", _, _]
                | ["calibration", _] => {
                    let n = v.parse::<i32>().map_err(|_| bad())?;
                    c.weights.insert(k.into(), n.into());
                }
                ["hide", provider, code, text] => {
                    if flag()? {
                        c.hidden.insert(format!("{provider}.{code}.{text}"));
                    }
                }
                ["pin", provider, code, text] => c.pins.push((
                    Some(provider.to_string()),
                    format!("{code}.{text}"),
                    v.parse().map_err(|_| bad())?,
                )),
                ["hide", code, text] => {
                    if flag()? {
                        c.hidden.insert(format!("{code}.{text}"));
                    }
                }
                ["pin", code, text] => c.pins.push((
                    None,
                    format!("{code}.{text}"),
                    v.parse().map_err(|_| bad())?,
                )),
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
                Match::Continuation => 1100,
                Match::Completion => 490,
                Match::Approximate => 300,
            }
        };
        p.calibrated = base
            + (freq * if p.language == "en" { 5. } else { 10. }).round() as i64
            + self.weight(format!("calibration.{}", p.provider_id))
            - english::correction_penalty(q, p)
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
            + self.weight(format!("boost.{q}.{}", p.text))
            + self.weight(format!("boost.{}.{q}.{}", p.provider_id, p.text));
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
    pub fn apply(&self, input: &str, raw: Vec<Path>, cfg: &Config) -> Result<Results, String> {
        self.apply_recent(input, raw, cfg, &recent::Recent::default())
    }
    pub(crate) fn apply_recent(
        &self,
        input: &str,
        mut raw: Vec<Path>,
        cfg: &Config,
        recent: &recent::Recent,
    ) -> Result<Results, String> {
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
            let hidden = !cfg.hidden.is_empty()
                && (cfg.hidden.contains(&format!("{q}.{}", p.text))
                    || cfg
                        .hidden
                        .contains(&format!("{}.{q}.{}", p.provider_id, p.text)));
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
        chinese::prefer_full_code(&q, &mut kept, &mut r.notes);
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
        r.arrange(&q, cfg, self, &ids, recent);
        // 只在所有合法路徑已評分、去重及固定後限制近似補充；不截斷精確匹配。
        let mut extras = 0;
        r.items.retain(|c| {
            if std::iter::once(&c.primary)
                .chain(&c.others)
                .any(|p| p.match_type != Match::Approximate)
            {
                return true;
            }
            extras += 1;
            extras <= 12
                || cfg.pins.iter().any(|(scope, key, _)| {
                    scope.as_deref().is_none_or(|s| s == c.primary.provider_id)
                        && key == &format!("{q}.{}", c.primary.text)
                })
        });
        Ok(r)
    }
}
impl Results {
    fn arrange(
        &mut self,
        q: &str,
        cfg: &Config,
        forms: &Forms,
        ids: &HashMap<String, usize>,
        recent: &recent::Recent,
    ) {
        let n = self.items.len();
        let evidence = english::evidence(q, &self.items, &mut self.notes, cfg);
        self.confidence = evidence
            .iter()
            .map(|&(i, g)| (self.items[i].primary.text.clone(), g))
            .collect();
        let en = evidence
            .iter()
            .find(|x| x.1 == Confidence::E1)
            .or_else(|| evidence.iter().find(|x| x.1 == Confidence::E2))
            .map(|x| x.0);
        let direct = self.items.iter().position(|c| {
            let p = &c.primary;
            !q.contains('z')
                && p.provider_id == "cangjie"
                && p.match_type == Match::Literal
                && p.consumed_length == q.len()
                && p.simplified_from.is_none()
                && p.traditional_from.is_none()
                && p.text.chars().count() == 1
        });
        let zh = direct.or_else(|| {
            en.and_then(|_| {
                self.items.iter().position(|c| {
                    c.primary.language == "zh"
                        && c.primary.match_type == Match::Phrase
                        && c.primary.consumed_length == q.len()
                })
            })
        });
        let offset = if cfg.english_first
            && en.is_none()
            && direct.is_none()
            && zh.is_none()
            && !self.items.iter().any(|c| {
                c.primary.match_type == Match::Phrase && c.primary.consumed_length == q.len()
            }) {
            i64::from(cfg.english_bias)
        } else {
            0
        };
        self.notes.push(format!(
            "RC1 english_first={} direct={direct:?} eligible={en:?} offset={offset}",
            cfg.english_first
        ));
        if n == 0 {
            return;
        }
        let mut slots = vec![None; n];
        let mut fixed = HashSet::new();
        for (scope, key, pos) in &cfg.pins {
            let Some((code, text)) = key.split_once('.') else {
                continue;
            };
            if code != q {
                continue;
            }
            if let Some(&id) = ids.get(text)
                && scope
                    .as_deref()
                    .is_none_or(|id_scope| id_scope == self.items[id].primary.provider_id)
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
        // Q1-C：只在首格未被有效 pin 佔用時，讓合併詞領先完整倉頡碼。
        if slots[0].is_none()
            && let Some(id) = self
                .items
                .iter()
                .position(|c| c.primary.match_type == Match::Continuation)
            && fixed.insert(id)
        {
            slots[0] = Some(id);
            self.notes.push("R7：已核實英文接續".into())
        }
        // 先鎖定同一對路徑，再依優先語言交換；有效 pin 永遠先行。
        let pair = match (zh, en) {
            (Some(z), Some(e)) if direct.is_some() || cfg.english_first || z < e => {
                if cfg.english_first {
                    vec![e, z]
                } else {
                    vec![z, e]
                }
            }
            (Some(z), _) if direct.is_some() => vec![z],
            (_, Some(e)) if cfg.english_first => vec![e],
            _ => vec![],
        };
        for id in pair {
            if !fixed.contains(&id)
                && let Some(slot) = slots.iter_mut().take(2).find(|x| x.is_none())
            {
                *slot = Some(id);
                fixed.insert(id);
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
        let mut free: Vec<_> = (0..n).filter(|i| !fixed.contains(i)).collect();
        if !recent.is_empty() {
            for &id in &free {
                let p = &mut self.items[id].primary;
                let bonus = recent.bonus(p);
                p.adjustment += bonus;
                if bonus != 0 {
                    self.notes.push(format!("RC3 {} +{bonus}", p.text))
                }
            }
        }
        if offset != 0 || !recent.is_empty() {
            for &i in &free {
                let p = &mut self.items[i].primary;
                if p.language == "en" {
                    p.adjustment += offset
                }
            }
            free.sort_by_key(|&i| {
                let p = &self.items[i].primary;
                Reverse(p.calibrated + p.adjustment)
            })
        }
        let mut order = free.into_iter();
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
