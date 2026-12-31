//! 平台先讀取快照權限，再把快捷鍵或點擊轉為同一個語意選取。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShortcutScope {
    #[default]
    ChineseOnly,
    AllLanguages,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PredictionShortcut {
    #[default]
    Shift,
    None,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PredictionPolicy {
    pub scope: ShortcutScope,
    pub shortcut: PredictionShortcut,
    pub tab: bool,
}
impl Default for PredictionPolicy {
    fn default() -> Self {
        Self {
            scope: ShortcutScope::ChineseOnly,
            shortcut: PredictionShortcut::Shift,
            tab: true,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PredictionSnapshot<'a> {
    pub revision: u64,
    pub source_language: Option<&'a str>,
    pub slots: usize,
    pub shortcut: PredictionShortcut,
    pub tab: bool,
}
impl PredictionSnapshot<'_> {
    pub fn permits_number(self, slot: usize) -> bool {
        self.shortcut != PredictionShortcut::None && (1..=self.slots).contains(&slot)
    }
}
