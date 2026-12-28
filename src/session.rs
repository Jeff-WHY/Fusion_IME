use super::*;
use std::path::Path as Dir;
#[derive(Default, Debug, PartialEq)]
pub struct Event {
    pub commit: String,
    pub learn: bool,
    pub pass: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    Letter(char),
    Left,
    Right,
    Backspace,
    Up,
    Down,
    Tab,
    Space,
    Number(usize),
    Alt(usize),
    Enter,
    Esc,
    Blur,
}
pub struct Session {
    reg: Registry,
    names: Vec<(&'static str, &'static str)>,
    forms: Forms,
    cfg: Config,
    manual: Option<String>,
    input: String,
    selected: String,
    cursor: usize,
    highlight: usize,
    revision: u64,
    results: Results,
    predictions: Vec<String>,
}
impl Session {
    pub fn new(forms: Forms, cfg: Config) -> Result<Self, String> {
        forms.validate(&cfg)?;
        Ok(Self {
            reg: Registry::default(),
            names: vec![],
            forms,
            cfg,
            manual: None,
            input: String::new(),
            selected: String::new(),
            cursor: 0,
            highlight: 0,
            revision: 0,
            results: Results::default(),
            predictions: vec![],
        })
    }
    pub fn load(d: &Dir, cfg: Config) -> Result<Self, String> {
        let mut s = Self::new(
            Forms::load(d, cfg.reverse || cfg.settings.ban || d.join(ST).exists())?,
            cfg,
        )?;
        s.add("cangjie", "zh", Chinese::load(d)?);
        if d.join(EN).exists() {
            s.add("english", "en", English::load(d)?)
        } else {
            eprintln!("缺少 {EN}，僅啟用中文")
        };
        Ok(s)
    }
    pub fn add(&mut self, id: &'static str, lang: &'static str, p: impl Provider + 'static) {
        self.names.push((id, lang));
        self.reg.register(p);
        self.refresh()
    }
    pub fn config(&self) -> &Config {
        &self.cfg
    }
    pub fn configure(&mut self, c: Config) -> Result<(), String> {
        self.forms.validate(&c)?;
        self.reg.reset();
        self.cfg = c;
        self.manual = None;
        self.predictions.clear();
        if !self.selected.is_empty() || !self.active() {
            self.clear()
        } else {
            self.refresh()
        }
        Ok(())
    }
    pub fn trigger(&mut self, id: Option<String>) {
        self.manual = id;
        self.refresh()
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn input(&self) -> &str {
        &self.input
    }
    pub fn selected(&self) -> &str {
        &self.selected
    }
    pub fn cursor(&self) -> usize {
        self.cursor
    }
    pub fn focus_item(&mut self, index: usize) {
        if index < self.results.items.len() {
            self.highlight = index
        }
    }
    pub fn highlight(&self) -> usize {
        self.highlight
    }
    pub fn results(&self) -> &Results {
        &self.results
    }
    pub fn forms(&self) -> &Forms {
        &self.forms
    }
    fn active(&self) -> bool {
        self.names
            .iter()
            .any(|&(id, lang)| self.cfg.triggered(id, lang, self.manual.as_deref()))
    }
    fn clear(&mut self) {
        self.input.clear();
        self.selected.clear();
        self.cursor = 0;
        self.manual = None;
        self.reg.reset();
        self.predictions.clear();
        self.refresh()
    }
    pub fn replace(&mut self, s: &str) {
        self.reg.reset();
        self.input.clear();
        self.selected.clear();
        self.predictions.clear();
        if self.active() && s.bytes().all(|b| b.is_ascii_alphabetic()) {
            self.input.push_str(s)
        }
        self.cursor = self.input.len();
        self.refresh()
    }
    fn refresh(&mut self) {
        self.revision += 1;
        self.highlight = 0;
        self.results = Results::default();
        if self.input.is_empty() {
            return;
        }
        for (slot, &(id, lang)) in self.names.iter().enumerate() {
            self.reg
                .enable(slot, self.cfg.triggered(id, lang, self.manual.as_deref()))
        }
        let raw = self.reg.raw(&self.input);
        self.accept(self.revision, raw);
    }
    pub fn accept(&mut self, revision: u64, mut paths: Vec<Path>) -> bool {
        if revision != self.revision || self.input.is_empty() {
            return false;
        }
        paths.retain(|p| {
            (1..=self.input.len()).contains(&p.consumed_length)
                && self
                    .cfg
                    .triggered(p.provider_id, p.language, self.manual.as_deref())
                && p.source_slot.is_some_and(|i| {
                    self.names
                        .get(i)
                        .is_some_and(|&(id, _)| id == p.provider_id)
                })
        });
        self.results = self
            .forms
            .apply(&self.input, paths, &self.cfg)
            .expect("設定已驗證");
        self.highlight = 0;
        self.revision += 1;
        true
    }
    pub fn select(&mut self, revision: u64, index: usize) -> Event {
        if revision != self.revision {
            return Event::default();
        }
        let Some(c) = self.results.items.get(index) else {
            return Event::default();
        };
        let p = &c.primary;
        let mut text = format!("{}{}", self.selected, p.text);
        if !self.forms.allowed(&text, &self.cfg) {
            return Event::default();
        }
        if let (Some(i), Some(id)) = (p.source_slot, p.callback_id) {
            self.reg.0[i].1.on_select(id)
        }
        self.input.drain(..p.consumed_length);
        if self.input.is_empty() {
            if p.language == "en" {
                text.push(' ')
            }
            self.clear();
            Event {
                commit: text,
                learn: true,
                pass: false,
            }
        } else {
            self.selected = text;
            self.cursor = self.input.len();
            self.refresh();
            Event::default()
        }
    }
    fn raw(&mut self, pass: bool) -> Event {
        let commit = format!("{}{}", self.selected, self.input);
        self.clear();
        Event {
            commit,
            pass,
            learn: false,
        }
    }
    // 只供離線重播的假前端注入，沒有預測模型。
    pub fn mock_predictions(&mut self, words: &[&str]) {
        if self.input.is_empty() && self.active() {
            self.predictions = words
                .iter()
                .filter(|s| self.forms.allowed(s, &self.cfg))
                .map(|s| s.to_string())
                .collect()
        }
    }
    pub fn key(&mut self, k: Key) -> Event {
        use Key::*;
        let pass = Event {
            pass: true,
            ..Event::default()
        };
        if matches!(k, Esc | Blur) {
            let idle = self.input.is_empty() && self.predictions.is_empty();
            self.clear();
            return Event {
                pass: idle,
                ..Event::default()
            };
        }
        if self.input.is_empty() {
            let n = match k {
                Tab => 1,
                Alt(n @ 1..=5) => n,
                _ => 0,
            };
            if n > 0
                && let Some(w) = self.predictions.get(n - 1)
            {
                let commit = w.clone();
                self.clear();
                return Event {
                    commit,
                    learn: true,
                    pass: false,
                };
            }
            self.predictions.clear();
            if !matches!(k, Letter(_)) || !self.active() {
                return pass;
            }
        }
        match k {
            Letter(c) if c.is_ascii_alphabetic() => {
                self.input.insert(self.cursor, c);
                self.cursor += 1;
                self.refresh()
            }
            Backspace if self.cursor > 0 => {
                self.cursor -= 1;
                self.input.remove(self.cursor);
                if self.input.is_empty() {
                    if !self.selected.is_empty() {
                        return self.raw(false);
                    }
                    self.clear()
                } else {
                    self.refresh()
                }
            }
            Left => self.cursor = self.cursor.saturating_sub(1),
            Right => self.cursor = (self.cursor + 1).min(self.input.len()),
            Up => self.highlight = self.highlight.saturating_sub(1),
            Down => {
                self.highlight =
                    (self.highlight + 1).min(self.results.items.len().saturating_sub(1))
            }
            Enter => return self.raw(false),
            Tab | Space | Number(1..=5) => {
                let i = if let Number(n) = k {
                    self.highlight / 5 * 5 + n - 1
                } else {
                    self.highlight
                };
                if i >= self.results.items.len() {
                    return self.raw(true);
                }
                return self.select(self.revision, i);
            }
            _ => return pass,
        }
        Event::default()
    }
}
