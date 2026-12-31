#![forbid(unsafe_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Match {
    Literal,
    Wildcard,
    Approximate,
    Phrase,
    Typo,
    Completion,
    Correction,
    Continuation,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    pub generation: u8,
    pub line: usize,
    pub note: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Path {
    pub text: String,
    pub provider_id: &'static str,
    pub language: &'static str,
    pub script: &'static str,
    pub match_type: Match,
    pub score: u64,
    pub consumed_length: usize,
    pub comment: String,
    pub code: String,
    pub evidence: Vec<Evidence>,
    pub traditional_from: Option<char>,
    pub simplified_from: Option<char>,
    pub origin: Option<String>,
    pub calibrated: i64,
    pub adjustment: i64,
    pub source_slot: Option<usize>,
    pub callback_id: Option<u64>,
}
impl Path {
    pub fn display(&self) -> String {
        if self.comment.is_empty() {
            self.text.clone()
        } else {
            format!(
                "{} {} {}",
                if self.match_type == Match::Approximate {
                    "≈"
                } else {
                    "="
                },
                self.text,
                self.comment
            )
        }
    }
}
/// 分類僅供描述，不能代替語言、書寫系統或方案身分。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MethodFamily {
    Shape,
    Phonetic,
    Orthographic,
    Other,
}
pub trait Provider {
    fn family(&self) -> MethodFamily {
        MethodFamily::Other
    }
    /// 只回傳經詞庫核實的完整詞；不可把欄位內容傳給拼字服務。
    fn continuation(&self, _left: &str, _part: &str, _right: &str) -> Option<Path> {
        None
    }
    fn initialize(&mut self) {}
    fn can_handle(&self, input: &str) -> bool;
    fn query(&mut self, input: &str) -> Vec<Path>;
    fn reset(&mut self) {}
    fn on_select(&mut self, _id: u64) {}
}
#[derive(Default)]
pub struct Registry(Vec<(bool, Box<dyn Provider>)>);
impl Registry {
    pub fn register(&mut self, mut provider: impl Provider + 'static) -> usize {
        provider.initialize();
        self.0.push((true, Box::new(provider)));
        self.0.len() - 1
    }
    pub fn enable(&mut self, id: usize, on: bool) {
        let (enabled, p) = &mut self.0[id];
        if !on {
            p.reset()
        }
        *enabled = on;
    }
    pub fn reset(&mut self) {
        for (_, p) in &mut self.0 {
            p.reset()
        }
    }
    pub fn raw(&mut self, input: &str) -> Vec<Path> {
        self.routed(input, |_| true)
    }
    // 暫時不查某語言並非停用，不應重設尚有部分選字的來源。
    fn routed(&mut self, input: &str, eligible: impl Fn(usize) -> bool) -> Vec<Path> {
        let mut out = vec![];
        let n = input.chars().count();
        for (slot, (enabled, p)) in self.0.iter_mut().enumerate() {
            if *enabled && eligible(slot) && p.can_handle(input) {
                out.extend(
                    p.query(input)
                        .into_iter()
                        .filter(|x| (1..=n).contains(&x.consumed_length))
                        .map(|mut x| {
                            x.source_slot = Some(slot);
                            x
                        }),
                )
            }
        }
        out
    }
    pub fn query<T>(&mut self, input: &str, policy: impl FnOnce(Vec<Path>) -> T) -> T {
        policy(self.raw(input))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, rc::Rc};
    struct Mock(Rc<Cell<usize>>);
    impl Provider for Mock {
        fn can_handle(&self, s: &str) -> bool {
            s == "a"
        }
        fn query(&mut self, _: &str) -> Vec<Path> {
            self.0.set(self.0.get() + 1);
            vec![]
        }
        fn reset(&mut self) {
            self.0.set(0)
        }
    }
    #[test]
    fn registry() {
        let mut r = Registry::default();
        assert!(r.raw("a").is_empty());
        let n = Rc::new(Cell::new(0));
        let id = r.register(Mock(n.clone()));
        r.raw("b");
        assert_eq!(n.get(), 0);
        r.query("a", drop);
        assert_eq!(n.get(), 1);
        r.enable(id, false);
        r.raw("a");
        assert_eq!(n.get(), 0);
        r.enable(id, true);
        r.raw("a");
        assert_eq!(n.get(), 1);
        r.reset();
        assert_eq!(n.get(), 0)
    }
}
mod dictionary;
pub use dictionary::*;
mod policy;
pub use policy::*;

mod chinese;
pub use chinese::*;
mod english;
pub use english::*;
mod session;
pub use session::*;
mod recent;

mod spacing;
pub use spacing::*;
mod zh_lexicon;
pub use zh_lexicon::*;
mod prediction;
pub use prediction::*;

mod continuation;
