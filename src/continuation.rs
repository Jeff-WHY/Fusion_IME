//! R7 僅借用當前單詞的邊界；不儲存文件、也不產生替換或刪除操作。
use crate::{Context, Key};
pub(crate) struct Join {
    pub left: String,
    pub right: String,
    pub space: bool,
}
impl Join {
    pub fn at(ctx: Context<'_>) -> Option<Self> {
        let (l, r) = ctx.split()?;
        let left = l.rsplit(|c: char| !c.is_ascii_alphabetic()).next()?;
        let right = r.split(|c: char| !c.is_ascii_alphabetic()).next()?;
        if left.is_empty()
            || left.len() + right.len() > 64
            || l[..l.len() - left.len()].ends_with(|c: char| c == '_' || c.is_ascii_digit())
        {
            return None;
        }
        Some(Self {
            left: left.into(),
            right: right.into(),
            space: right.is_empty() && !r.starts_with(' '),
        })
    }
    pub fn merged(&self, part: &str) -> String {
        format!("{}{}{}", self.left, part, self.right)
    }
}
#[derive(Default)]
pub(crate) struct Tail {
    stamp: Option<[u8; 32]>,
    // 只有本引擎剛確認、尚未落實間距的詞可充當無上下文後備。
    pub preview_word: Option<(u64, String)>,
    fallback: Option<String>,
}
impl Tail {
    pub fn cancel_preview(&mut self, word: Option<String>) {
        self.fallback = word;
        self.stamp = None
    }
    pub fn observe(&mut self, c: Context<'_>) {
        if self.stamp.is_some() && self.stamp != c.stamp("", false) {
            self.stamp = None
        }
        self.preview_word = None;
        self.fallback = None
    }
    pub fn resolve(
        &mut self,
        key: Key,
        empty: bool,
        pending: bool,
        ctx: Option<Context<'_>>,
    ) -> Option<Join> {
        if pending || matches!(key, Key::Blur | Key::Esc | Key::Enter | Key::Recent) {
            *self = Self::default();
            return None;
        }
        if empty {
            self.stamp = None;
            if !matches!(key, Key::Letter(_)) {
                self.fallback = None;
                return None;
            }
            if let Some(c) = ctx {
                self.fallback = None;
                let join = Join::at(c)?;
                self.stamp = c.stamp("", false);
                return Some(join);
            }
        }
        if let Some(c) = ctx {
            self.fallback = None;
            if self.stamp.is_some() && self.stamp == c.stamp("", false) {
                return Join::at(c);
            }
            self.stamp = None;
            return None;
        }
        self.stamp = None;
        self.fallback.as_ref().map(|word| Join {
            left: word.clone(),
            right: String::new(),
            space: key == Key::Space,
        })
    }
    pub fn end(&mut self) {
        self.stamp = None;
        self.fallback = None
    }
}
