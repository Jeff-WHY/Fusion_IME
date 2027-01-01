use super::*;
use std::{path::Path as Dir, rc::Rc};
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
    Recent,
    Shift,
}
#[derive(Default)]
struct Menu {
    source: Option<String>,
    texts: Vec<String>,
    records: Vec<recent::Record>,
}
impl Menu {
    fn new(records: Vec<recent::Record>) -> Self {
        Self {
            source: None,
            texts: records.iter().map(|r| r.text.clone()).collect(),
            records,
        }
    }
    fn clear(&mut self) {
        *self = Self::default()
    }
}
struct Partial {
    route: String,
    raw: String,
    consumed: usize,
    selected_len: usize,
    cursor: usize,
    highlight: usize,
    navigated: bool,
    callback: Option<(usize, u64)>,
}
struct PendingEdit {
    id: u64,
    callbacks: Vec<(usize, u64)>,
    record: Option<recent::Record>,
    reset: bool,
}

pub struct Session {
    joined_results: bool,
    join: Option<continuation::Join>,
    applying: bool,
    pending: Option<PendingEdit>,
    undo: Vec<Partial>,
    reg: Registry,
    names: Vec<(&'static str, &'static str)>,
    forms: Forms,
    cfg: Config,
    manual: Option<String>,
    input: String,
    selected: String,
    cursor: usize,
    highlight: usize,
    navigated: bool,
    revision: u64,
    results: Rc<Results>,
    wildcard_pages: Vec<(&'static str, Rc<Results>)>,
    predictions: Menu,
    private: bool,
    memory: recent::Recent,
    panel: Option<(Menu, usize)>,
}
impl Session {
    pub fn new(forms: Forms, cfg: Config) -> Result<Self, String> {
        forms.validate(&cfg)?;
        Ok(Self {
            joined_results: false,
            join: None,
            applying: false,
            pending: None,
            undo: vec![],
            reg: Registry::default(),
            names: vec![],
            forms,
            cfg,
            manual: None,
            input: String::new(),
            selected: String::new(),
            cursor: 0,
            highlight: 0,
            navigated: false,
            revision: 0,
            results: Rc::default(),
            wildcard_pages: vec![],
            predictions: Menu::default(),
            private: false,
            memory: recent::Recent::default(),
            panel: None,
        })
    }
    pub fn load(d: &Dir, cfg: Config) -> Result<Self, String> {
        let resources =
            ZhResources::load(d, cfg.reverse || cfg.settings.ban || d.join(ST).exists())?;
        let mut s = Self::new(resources.forms, cfg)?;
        s.add("cangjie", "zh", Chinese::load_with(d, resources.lexicon)?);
        if d.join(EN).exists() {
            s.add("english", "en", English::load(d)?)
        } else {
            eprintln!("缺少 {EN}，僅啟用中文")
        };
        Ok(s)
    }
    // 只快取無歷史、固定來源下的公開查詢，不快取使用者輸入。
    pub fn load_desktop(d: &Dir, cfg: Config) -> Result<Self, String> {
        let mut session = Self::load(d, cfg)?;
        for code in ["zzz", "zzzz", "zzzzz"] {
            session.replace(code);
            session
                .wildcard_pages
                .push((code, Rc::clone(&session.results)));
        }
        session.clear();
        Ok(session)
    }
    pub fn add(&mut self, id: &'static str, lang: &'static str, p: impl Provider + 'static) {
        self.wildcard_pages.clear();
        self.names.push((id, lang));
        self.reg.register(p);
        self.refresh()
    }
    pub fn config(&self) -> &Config {
        &self.cfg
    }
    pub fn configure(&mut self, c: Config) -> Result<(), String> {
        self.forms.validate(&c)?;
        self.abort_edit();
        self.reg.reset();
        self.wildcard_pages.clear();
        self.panel = None;
        self.memory.boundary();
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
        self.abort_edit();
        self.panel = None;
        self.predictions.clear();
        self.memory.boundary();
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
            self.navigated = true;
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
        self.panel = None;
        self.input.clear();
        self.undo.clear();
        self.selected.clear();
        self.cursor = 0;
        self.manual = None;
        if let Some(edit) = &mut self.pending {
            edit.reset = true;
        } else {
            self.reg.reset();
        }
        self.predictions.clear();
        self.refresh()
    }
    pub fn replace(&mut self, s: &str) {
        self.abort_edit();
        self.reg.reset();
        self.panel = None;
        self.input.clear();
        self.undo.clear();
        self.selected.clear();
        self.predictions.clear();
        if !self.private && self.active() && s.bytes().all(|b| b.is_ascii_alphabetic()) {
            self.memory.prepare();
            self.input.push_str(s)
        }
        self.cursor = self.input.len();
        self.refresh()
    }
    fn capitals(&self) -> bool {
        !self.input.is_empty() && self.input.bytes().all(|b| b.is_ascii_uppercase())
    }
    pub fn prediction_snapshot(&self) -> Option<PredictionSnapshot<'_>> {
        if self.private
            || self.pending.is_some() && !self.applying
            || self.panel.is_some()
            || !self.input.is_empty()
            || self.predictions.texts.is_empty()
        {
            return None;
        }
        let source = self.predictions.source.as_deref();
        let policy = self.cfg.prediction;
        let allowed =
            source == Some("zh") || source.is_some() && policy.scope == ShortcutScope::AllLanguages;
        Some(PredictionSnapshot {
            revision: self.revision,
            source_language: source,
            slots: self.predictions.texts.len().min(5),
            shortcut: if allowed {
                policy.shortcut
            } else {
                PredictionShortcut::None
            },
            tab: policy.tab && source.is_some(),
        })
    }
    /// 一起算的格位；Alt 是相容舊接口的內部代號，不是實體 Alt 鍵。
    pub fn prediction_key(&self, revision: u64, slot: usize) -> Option<Key> {
        let snapshot = self.prediction_snapshot()?;
        (snapshot.revision == revision && (1..=snapshot.slots).contains(&slot))
            .then_some(Key::Alt(slot))
    }
    pub fn select_prediction(&mut self, revision: u64, slot: usize) -> Option<Event> {
        let key = self.prediction_key(revision, slot)?;
        Some(self.key(key))
    }
    pub fn click_key(&mut self, revision: u64, slot: usize) -> Option<Key> {
        if self.private
            || self.pending.is_some() && !self.applying
            || self.revision != revision
            || slot >= 5
        {
            return None;
        }
        let key = if let Some((v, i)) = self.overlay() {
            let n = i / 5 * 5 + slot;
            if n >= v.len() {
                return None;
            }
            if let Some((_, pos)) = &mut self.panel {
                *pos = n;
                Key::Enter
            } else {
                self.prediction_key(revision, slot + 1)?
            }
        } else {
            if self.highlight / 5 * 5 + slot >= self.results.items.len() {
                return None;
            }
            Key::Number(slot + 1)
        };
        Some(key)
    }
    pub(crate) fn field_key(&mut self, k: Key, join: Option<continuation::Join>) -> Event {
        if self.private || (self.pending.is_some() && !self.applying) {
            return self.key(k);
        }
        let stale = join.is_none() && self.joined_results;
        if stale && !matches!(k, Key::Blur | Key::Esc | Key::Enter) {
            self.refresh();
            if matches!(k, Key::Tab | Key::Space | Key::Number(_)) {
                return Event::default();
            }
        }
        self.join = join;
        let e = self.key(k);
        self.join = None;
        e
    }
    pub(crate) fn english_active(&self) -> bool {
        self.names
            .iter()
            .any(|&(id, lang)| lang == "en" && self.cfg.triggered(id, lang, self.manual.as_deref()))
    }
    pub(crate) fn is_private(&self) -> bool {
        self.private
    }
    fn english_only(&self) -> bool {
        self.input.bytes().any(|x| x.is_ascii_uppercase())
    }
    fn refresh(&mut self) {
        self.revision += 1;
        self.highlight = 0;
        self.navigated = false;
        self.joined_results = false;
        self.results = Rc::default();
        if self.capitals() {
            return;
        }
        if self.join.is_none()
            && self.manual.is_none()
            && let Some((_, cached)) = self
                .wildcard_pages
                .iter()
                .find(|(code, _)| *code == self.input)
        {
            self.results = Rc::clone(cached);
            return;
        }
        if self.input.is_empty() {
            return;
        }
        let english_only = self.english_only();
        let mut raw = self.reg.routed(&self.input, |slot| {
            let (id, lang) = self.names[slot];
            (!english_only || lang == "en") && self.cfg.triggered(id, lang, self.manual.as_deref())
        });
        if self.selected.is_empty()
            && let Some(j) = &self.join
        {
            for (slot, (enabled, p)) in self.reg.0.iter().enumerate() {
                let (id, lang) = self.names[slot];
                if *enabled
                    && lang == "en"
                    && self.cfg.triggered(id, lang, self.manual.as_deref())
                    && let Some(mut hit) = p.continuation(&j.left, &self.input, &j.right)
                {
                    hit.source_slot = Some(slot);
                    raw.push(hit)
                }
            }
        }
        self.accept(self.revision, raw);
    }
    pub fn accept(&mut self, revision: u64, mut paths: Vec<Path>) -> bool {
        if self.pending.is_some() && !self.applying
            || revision != self.revision
            || self.input.is_empty()
            || self.capitals()
        {
            return false;
        }
        let english_only = self.english_only();
        paths.retain(|p| {
            (p.match_type != Match::Continuation
                || (p.language == "en"
                    && p.consumed_length == self.input.len()
                    && self
                        .join
                        .as_ref()
                        .is_some_and(|j| j.merged(&self.input) == p.text)))
                && (!english_only || p.language == "en")
                && (1..=self.input.len()).contains(&p.consumed_length)
                && self
                    .cfg
                    .triggered(p.provider_id, p.language, self.manual.as_deref())
                && p.source_slot.is_some_and(|i| {
                    self.names
                        .get(i)
                        .is_some_and(|&(id, _)| id == p.provider_id)
                })
        });
        self.joined_results = paths.iter().any(|p| p.match_type == Match::Continuation);
        self.results = self
            .forms
            .apply_recent(&self.input, paths, &self.cfg, &self.memory)
            .expect("設定已驗證")
            .into();
        self.highlight = 0;
        self.navigated = false;
        self.revision += 1;
        true
    }
    pub fn select(&mut self, revision: u64, index: usize) -> Event {
        if self.pending.is_some() && !self.applying || revision != self.revision {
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
        let route = format!("{}:{}", p.language, p.provider_id);
        let joining = p.match_type == Match::Continuation;
        if joining
            && self
                .join
                .as_ref()
                .is_none_or(|j| j.merged(&self.input) != p.text)
        {
            return Event::default();
        }
        let callback = p.source_slot.zip(p.callback_id);
        if p.consumed_length == self.input.len() {
            for (i, id) in self.undo.iter().filter_map(|u| u.callback).chain(callback) {
                if let Some(edit) = &mut self.pending {
                    edit.callbacks.push((i, id));
                } else {
                    self.reg.0[i].1.on_select(id)
                }
            }
            let route = self
                .undo
                .iter()
                .map(|u| u.route.as_str())
                .chain([route.as_str()])
                .collect::<Vec<_>>()
                .join(",");
            let record = recent::Record {
                text: text.clone(),
                route,
            };
            if joining {
                text = self.input.clone()
            }
            if p.language == "en" && (!joining || self.join.as_ref().is_some_and(|j| j.space)) {
                text.push(' ')
            }
            self.clear();
            self.learn(record);
            Event {
                commit: text,
                learn: true,
                pass: false,
            }
        } else {
            self.undo.push(Partial {
                route,
                raw: self.input.clone(),
                consumed: p.consumed_length,
                selected_len: self.selected.len(),
                cursor: self.cursor,
                highlight: self.highlight,
                navigated: self.navigated,
                callback,
            });
            self.input.drain(..p.consumed_length);
            self.selected = text;
            self.cursor = self.input.len();
            self.refresh();
            Event::default()
        }
    }
    fn raw(&mut self, pass: bool) -> Event {
        for (i, id) in self.undo.iter().filter_map(|u| u.callback) {
            if let Some(edit) = &mut self.pending {
                edit.callbacks.push((i, id))
            } else {
                self.reg.0[i].1.on_select(id)
            }
        }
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
        if !self.private && self.input.is_empty() && self.active() {
            self.revision += 1;
            self.predictions.clear();
            self.predictions.texts = words
                .iter()
                .filter(|s| self.forms.allowed(s, &self.cfg))
                .map(|s| s.to_string())
                .collect()
        }
    }
    /// 純記憶體模式：不建立或讀取任何歷史檔。
    pub fn enable_session_recent(&mut self, essay: &str) {
        self.abort_edit();
        self.clear();
        self.memory = recent::Recent::session(essay);
    }

    /// 僅供單筆同步事件。呼叫端驗證租約及順序，等待確認期間不得另送按鍵。
    pub fn prepare_edit(
        &mut self,
        id: u64,
        apply: impl FnOnce(&mut Self) -> Event,
    ) -> Option<Event> {
        if id == 0 || self.pending.is_some() || self.private {
            return None;
        }
        self.pending = Some(PendingEdit {
            id,
            callbacks: Vec::new(),
            record: None,
            reset: false,
        });
        self.applying = true;
        let event = apply(self);
        self.applying = false;
        Some(event)
    }

    pub fn abort_edit(&mut self) {
        if self.pending.take().is_some() {
            self.memory.boundary();
            self.clear();
        }
    }

    pub fn confirm_edit(&mut self, id: u64) -> bool {
        if self.pending.as_ref().map(|e| e.id) != Some(id) {
            return false;
        }
        let edit = self.pending.take().unwrap();
        for (slot, callback) in edit.callbacks {
            self.reg.0[slot].1.on_select(callback);
        }
        if edit.reset {
            self.reg.reset();
        }
        if let Some(record) = edit.record {
            self.learn(record);
        }
        true
    }

    pub fn disable_recent(&mut self) {
        self.abort_edit();
        self.memory = recent::Recent::default();
        self.panel = None;
        self.predictions.clear();
        self.refresh()
    }
    pub fn enable_recent(&mut self, path: std::path::PathBuf, essay: &str) {
        self.abort_edit();
        self.clear();
        self.memory = recent::Recent::new(path, essay)
    }
    pub fn overlay(&self) -> Option<(&[String], usize)> {
        if let Some((v, i)) = &self.panel {
            Some((&v.texts, *i))
        } else if !self.predictions.texts.is_empty() {
            Some((&self.predictions.texts, 0))
        } else {
            None
        }
    }
    fn learn(&mut self, record: recent::Record) {
        if !self.private && self.memory.enabled() {
            if let Some(edit) = &mut self.pending {
                edit.record = Some(record);
                return;
            }
            let source = record.last_language().map(str::to_owned);
            let text = record.text.clone();
            self.memory.confirm(record);
            self.predictions =
                Menu::new(
                    self.memory
                        .predictions(&text, &self.cfg, &self.forms, &self.names),
                );
            self.predictions.source = source;
            self.revision += 1;
        }
    }
    pub fn set_private(&mut self, on: bool) {
        self.abort_edit();
        self.private = on;
        self.memory.boundary();
        self.clear()
    }
    pub fn key(&mut self, k: Key) -> Event {
        if k == Key::Blur || (k == Key::Esc && !self.applying) {
            self.abort_edit();
        }
        if self.private || self.pending.is_some() && !self.applying {
            return Event {
                pass: true,
                ..Event::default()
            };
        }
        use Key::*;
        if k == Tab && self.prediction_snapshot().is_some_and(|p| !p.tab) {
            self.predictions.clear();
            self.memory.boundary();
            self.revision += 1;
            return Event {
                pass: true,
                ..Event::default()
            };
        }
        if matches!(k, Up | Down | Left | Right | Recent | Esc) {
            self.revision += 1
        }
        if k == Shift {
            let target = self
                .navigated
                .then(|| self.results.items[self.highlight].primary.text.clone());
            self.cfg.english_first = !self.cfg.english_first;
            self.refresh();
            if let Some(t) = target
                && let Some(i) = self.results.items.iter().position(|c| c.primary.text == t)
            {
                self.focus_item(i)
            }
            return Event::default();
        }
        if self.capitals() && matches!(k, Space | Tab | Enter | Number(_)) {
            self.memory.boundary();
            return self.raw(true);
        }
        if !self.memory.enabled() {
            return self.key_inner(k);
        }
        if k == Blur {
            self.memory.boundary();
            return self.key_inner(k);
        }
        if matches!(k, Letter(_) | Recent) {
            self.memory.prepare()
        }
        if k == Recent && self.input.is_empty() {
            let words = self.memory.panel(&self.cfg, &self.forms, &self.names);
            if !words.is_empty() {
                self.panel = Some((Menu::new(words), 0));
                return Event::default();
            }
        }
        let mut choice = None;
        if let Some((words, i)) = &mut self.panel {
            let last = words.records.len() - 1;
            match k {
                Up => *i = i.saturating_sub(1),
                Down => *i = (*i + 1).min(last),
                Left => *i = i.saturating_sub(5),
                Right => *i = (*i + 5).min(last),
                Enter => choice = Some(words.records[*i].clone()),
                Esc => self.panel = None,
                _ => {
                    self.panel = None;
                    return self.key(k);
                }
            }
            if choice.is_none() {
                return Event::default();
            }
        } else if self.input.is_empty() {
            let idx = match k {
                Tab => Some(0),
                Alt(n @ 1..=5) => Some(n - 1),
                _ => None,
            };
            choice = idx.and_then(|i| self.predictions.records.get(i).cloned())
        }
        let event = if let Some(record) = choice {
            self.clear();
            if !record.visible(&self.cfg, &self.forms, &self.names) {
                return Event::default();
            }
            let mut w = record.text.clone();
            if record.english() {
                w.push(' ')
            }
            self.learn(record);
            Event {
                commit: w,
                pass: false,
                learn: true,
            }
        } else {
            self.key_inner(k)
        };
        if !event.learn && (event.pass || matches!(k, Enter | Esc)) {
            self.memory.boundary()
        }
        event
    }
    fn key_inner(&mut self, k: Key) -> Event {
        use Key::*;
        let pass = Event {
            pass: true,
            ..Event::default()
        };
        if matches!(k, Esc | Blur) {
            let idle = self.input.is_empty() && self.predictions.texts.is_empty();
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
                && let Some(w) = self.predictions.texts.get(n - 1)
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
            Letter(c) if c.is_ascii_alphabetic() || (c == '\'' && self.join.is_some()) => {
                self.input.insert(self.cursor, c);
                self.cursor += 1;
                self.refresh()
            }
            Backspace
                if self
                    .undo
                    .last()
                    .is_some_and(|u| u.raw[u.consumed..] == self.input) =>
            {
                let u = self.undo.pop().unwrap();
                self.input = u.raw;
                self.selected.truncate(u.selected_len);
                self.cursor = u.cursor;
                self.refresh();
                self.focus_item(u.highlight);
                self.navigated = u.navigated;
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
            Backspace => {} // 組字首位不能退到應用程式內刪字。
            Left => self.cursor = self.cursor.saturating_sub(1),
            Right => self.cursor = (self.cursor + 1).min(self.input.len()),
            Up => self.focus_item(self.highlight.saturating_sub(1)),
            Down => self
                .focus_item((self.highlight + 1).min(self.results.items.len().saturating_sub(1))),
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
