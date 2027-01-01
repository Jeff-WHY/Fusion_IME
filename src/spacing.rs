//! 一次性空格所有權。只保留預期狀態摘要，不保存文件原文。
use crate::{Event, Key, Session};
use sha2::{Digest, Sha256};
#[derive(Clone, Copy)]
pub struct Context<'a> {
    pub text: &'a str,
    pub cursor: usize,
    pub anchor: usize,
    pub focus: u64,
}
impl<'a> Context<'a> {
    pub(crate) fn split(self) -> Option<(&'a str, &'a str)> {
        if self.cursor != self.anchor {
            return None;
        }
        let i = self
            .text
            .char_indices()
            .map(|x| x.0)
            .chain([self.text.len()])
            .nth(self.cursor)?;
        Some(self.text.split_at(i))
    }
    pub(crate) fn stamp(self, insert: &str, delete: bool) -> Option<[u8; 32]> {
        let (l, r) = self.split()?;
        let l = if delete { l.strip_suffix(' ')? } else { l };
        Some(
            Sha256::new()
                .chain_update(self.focus.to_le_bytes())
                .chain_update((l.len() + insert.len()).to_le_bytes())
                .chain_update(l)
                .chain_update(insert)
                .chain_update(r)
                .finalize()
                .into(),
        )
    }
}
// 右側空格屬於文件。只有平台日後能核實並跨過它，才可移動游標。
#[derive(Default, Clone, Copy, PartialEq)]
enum Separator {
    #[default]
    None,
    Preview,
    ExistingRight,
}
impl Separator {
    fn after(ctx: Option<Context<'_>>) -> Self {
        if ctx
            .and_then(Context::split)
            .is_some_and(|(_, right)| right.starts_with(' '))
        {
            Self::ExistingRight
        } else {
            Self::Preview
        }
    }
}
#[derive(Default)]
pub struct Spacing {
    tail: crate::continuation::Tail,
    separator: Separator,
    owned: Option<[u8; 32]>,
    quotes: Vec<char>,
    contraction: bool,
}
impl Spacing {
    pub fn preview(&self) -> bool {
        self.separator == Separator::Preview
    }
    pub fn invalidate(&mut self) {
        *self = Self::default()
    }
    pub fn observe(&mut self, ctx: Context<'_>) {
        self.tail.observe(ctx);
        if self.owned.is_some() && ctx.stamp("", false) != self.owned {
            self.invalidate()
        }
    }
    pub fn key(&mut self, s: &mut Session, key: Key, ctx: Option<Context<'_>>) -> Event {
        if s.is_private() {
            self.invalidate();
            return s.key(key);
        }
        if key == Key::Shift {
            let join = self.tail.resolve(key, s.input().is_empty(), false, ctx);
            return s.field_key(key, join);
        }
        let separator = std::mem::take(&mut self.separator);
        let pending = separator != Separator::None;
        if separator == Separator::Preview && key == Key::Backspace {
            let word = self
                .tail
                .preview_word
                .take()
                .filter(|(r, _)| *r == s.revision())
                .map(|(_, word)| word);
            s.key(Key::Esc);
            self.invalidate();
            if ctx.is_none() {
                self.tail.cancel_preview(word)
            }
            return Event::default();
        }
        let empty = s.input().is_empty();
        let join = self.tail.resolve(key, empty, pending, ctx);
        let fallback = ctx.is_none() && join.is_some();
        if matches!(
            key,
            Key::Blur
                | Key::Esc
                | Key::Left
                | Key::Right
                | Key::Up
                | Key::Down
                | Key::Backspace
                | Key::Enter
        ) {
            self.owned = None;
            self.quotes.clear();
            self.contraction = false;
            if empty || matches!(key, Key::Blur | Key::Esc | Key::Enter) {
                self.tail = Default::default()
            }
        }
        // 原文撇號後的英文尾碼不另起一個倉頡組字。
        if self.contraction && matches!(key, Key::Letter(_)) && s.input().is_empty() {
            return Event {
                pass: true,
                ..Event::default()
            };
        }
        self.contraction = false;
        let selection = match key {
            Key::Tab | Key::Space => Some(s.highlight()),
            Key::Number(n @ 1..=5) => Some(s.highlight() / 5 * 5 + n - 1),
            _ => None,
        };
        let merged = selection
            .and_then(|i| s.results().items.get(i))
            .filter(|c| c.primary.match_type == crate::Match::Continuation)
            .map(|c| c.primary.text.clone());
        let mut e = s.field_key(key, join);
        if s.input().is_empty() {
            self.tail.end()
        }
        if fallback && merged.is_some() && e.learn {
            return e;
        }
        if s.config().deferred {
            if e.learn && e.commit.ends_with(' ') {
                e.commit.pop();
                if ctx.is_none() {
                    self.tail.preview_word =
                        Some((s.revision(), merged.unwrap_or_else(|| e.commit.clone())))
                }
                self.separator = Separator::after(ctx);
            }
            if pending && key == Key::Space && !e.learn {
                // 確認預覽，不再讓同一個 Space 插入第二次。
                e.pass = false;
                if separator == Separator::Preview {
                    e.commit.push(' ')
                }
            } else if pending && (matches!(key, Key::Letter(_)) || e.learn) {
                e.commit.insert(0, ' ')
            }
            self.owned = if self.separator != Separator::None {
                ctx.and_then(|c| c.stamp(&e.commit, false))
            } else {
                None
            };
            return e;
        }
        self.owned = if e.learn && e.commit.ends_with(' ') {
            ctx.and_then(|c| c.stamp(&e.commit, false))
        } else {
            None
        };
        e
    }
    // 回傳 true 才可先刪除游標前一字元。未驗證時原鍵交還應用程式。
    pub fn punctuation(
        &mut self,
        s: &mut Session,
        ch: char,
        ctx: Option<Context<'_>>,
    ) -> (Event, bool) {
        if s.is_private() {
            self.invalidate();
            return (
                Event {
                    pass: true,
                    ..Event::default()
                },
                false,
            );
        }
        if ch == '\''
            && s.input().is_empty()
            && self.separator == Separator::None
            && self.quotes.last() != Some(&ch)
            && ctx.and_then(crate::continuation::Join::at).is_some()
            && s.english_active()
        {
            return (self.key(s, Key::Letter(ch), ctx), false);
        }
        self.tail = Default::default();
        self.contraction = matches!(ch, '\'' | '’')
            && !s.input().is_empty()
            && s.selected().is_empty()
            && self.quotes.last() != Some(&ch);
        let pending = !s.input().is_empty();
        if !pending && s.overlay().is_some() {
            s.key(Key::Esc);
        }
        let mut e = s.key(Key::Enter);
        e.pass = true;
        let owned = self.owned.take();
        if pending {
            return (e, false);
        }
        if s.config().deferred {
            let separator = std::mem::take(&mut self.separator);
            let pending = separator != Separator::None;
            let close = if ch == '"' {
                if self.quotes.last() == Some(&ch) {
                    self.quotes.pop();
                    true
                } else {
                    self.quotes.push(ch);
                    false
                }
            } else {
                ").,!?;:]}”".contains(ch)
            };
            if pending && close {
                e.pass = false;
                e.commit.push(ch);
                self.separator = Separator::after(ctx);
                self.owned = ctx.and_then(|c| c.stamp(&e.commit, false));
            } else if pending && "([\"{“".contains(ch) {
                e.commit.push(' ')
            } else if pending && ch == '\'' {
                self.contraction = true
            }
            return (e, false);
        }
        let Some(c) = ctx else {
            self.invalidate();
            return (e, false);
        };
        let Some((left, _)) = c.split() else {
            self.invalidate();
            return (e, false);
        };
        let verified = owned.is_some() && owned == c.stamp("", false) && left.ends_with(' ');
        let closing = match ch {
            '"' | '\'' => {
                if self.quotes.last() == Some(&ch) {
                    self.quotes.pop();
                    true
                } else if ch == '\'' && left.trim_end_matches(' ').ends_with(char::is_alphabetic) {
                    false
                } else {
                    self.quotes.push(ch);
                    return (e, false);
                }
            }
            _ => ").,!?;:]}”’".contains(ch),
        };
        let chinese = "、，。「」『』！？；：（）【】《》…".contains(ch);
        let apostrophe = ch == '\'' && !closing;
        self.contraction = apostrophe && verified;
        if !verified || !(closing || chinese || apostrophe) {
            return (e, false);
        }
        e.pass = false;
        e.commit.push(ch);
        if closing {
            e.commit.push(' ');
            self.owned = c.stamp(&e.commit, true)
        }
        (e, true)
    }
}
