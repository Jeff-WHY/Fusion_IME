//! 唯一的原生邊界。IBus 同一主迴圈一次只讓一個焦點擁有組字。
use keyboard::{Config, Context, Key, Session, Spacing};
use std::{
    cell::RefCell,
    ffi::{CString, c_char, c_void},
    fs,
    path::PathBuf,
};
thread_local! {static DISPLAYED:RefCell<Option<(u64,u64)>>=const{RefCell::new(None)};static SPACE:RefCell<Spacing>=RefCell::default();static MARKER:RefCell<Option<PathBuf>>=const{RefCell::new(None)};static CORE:RefCell<Option<Session>>=const{RefCell::new(None)};}
unsafe extern "C" {
    fn run_bus(installed: i32) -> i32;
    fn render(
        engine: *mut c_void,
        delete: i32,
        commit: *const c_char,
        preedit: *const c_char,
        cursor: u32,
        items: *const *const c_char,
        count: u32,
        highlight: u32,
        hints: u32,
    );
}
// engine 只在 C 的同步回呼中有效；所有文字由 render 複製，沒有跨界釋放。
#[unsafe(no_mangle)]
extern "C" fn dispatch(
    engine: *mut c_void,
    key: u32,
    text: *const c_char,
    cursor: u32,
    anchor: u32,
) -> i32 {
    // SAFETY: IBus 在本次同步回呼期間持有以 NUL 結尾的 UTF-8 字串。
    let ctx = if text.is_null() {
        None
    } else {
        unsafe { std::ffi::CStr::from_ptr(text) }
            .to_str()
            .ok()
            .map(|text| Context {
                text,
                cursor: cursor as usize,
                anchor: anchor as usize,
                focus: engine as u64,
            })
    };
    if key == 266 {
        let preview = SPACE.with_borrow_mut(|a| {
            let preview = a.preview();
            a.invalidate();
            preview
        });
        let prediction = CORE.with_borrow(|cell| {
            cell.as_ref()
                .is_some_and(|s| s.prediction_snapshot().is_some())
        });
        if !prediction && !preview {
            return 0;
        }
    }
    if key == 267 {
        if let Some(c) = ctx {
            SPACE.with_borrow_mut(|a| a.observe(c))
        }
        return 0;
    }

    let k = match key {
        266 => Key::Esc,
        0 => Key::Blur,
        8 => Key::Backspace,
        9 => Key::Tab,
        13 => Key::Enter,
        27 => Key::Esc,
        32 | 276 => Key::Space,
        49..=53 => Key::Number((key - 48) as usize),
        268 => Key::Shift,
        270..=274 => Key::Recent,
        260 => Key::Recent,
        261..=265 => Key::Recent,
        275 => Key::Enter,
        256 => Key::Left,
        257 => Key::Right,
        258 => Key::Up,
        259 => Key::Down,
        65..=90 | 97..=122 => Key::Letter(key as u8 as char),
        33..=126 | 0x10000.. => Key::Enter, // 非選字的可列印字元先送原文，原按鍵仍放行。
        _ => return 0,
    };
    let frame = CORE.with_borrow_mut(|cell| {
        let s = cell.as_mut().unwrap();
        if k != Key::Blur {
            MARKER.with_borrow_mut(|marker| {
                if marker.as_ref().is_some_and(|path| !path.is_file()) {
                    s.disable_recent();
                    *marker = None;
                }
            })
        }
        let k = if (261..=265).contains(&key) {
            let (owner, revision) = DISPLAYED.with_borrow(|d| *d)?;
            let slot = (key - 260) as usize;
            if owner != engine as u64 || !s.prediction_snapshot()?.permits_number(slot) {
                return None;
            }
            s.prediction_key(revision, slot)?
        } else if (270..=274).contains(&key) {
            let (owner, rev) = DISPLAYED.take()?;
            if owner != engine as u64 {
                return None;
            }
            s.click_key(rev, (key - 270) as usize)?
        } else {
            k
        };
        let raw_space = k == Key::Space
            && !s.input().is_empty()
            && s.input().bytes().all(|b| b.is_ascii_uppercase());
        if key == 276 && !raw_space {
            return None;
        }
        let (mut event, delete) = SPACE.with_borrow_mut(|a| {
            if k == Key::Enter && !(270..=274).contains(&key) && key != 13 {
                a.punctuation(
                    s,
                    char::from_u32(if key >= 0x10000 { key - 0x10000 } else { key })
                        .unwrap_or_default(),
                    ctx,
                )
            } else {
                (a.key(s, k, ctx), false)
            }
        });
        // GTK 可把放行的 Space 排在下一次提交之後。把原文與手動空格
        // 合成一次提交，不能再放行同一個鍵，也不建立自動空格所有權。
        if raw_space && event.pass && !event.commit.is_empty() && !event.learn {
            event.commit.push(' ');
            event.pass = false;
        }
        let (preedit, cursor) = if s.input().is_empty() && SPACE.with_borrow(Spacing::preview) {
            (CString::new(" ").unwrap(), 1)
        } else {
            (
                CString::new(format!("{}{}", s.selected(), s.input())).unwrap(),
                s.selected().chars().count() + s.cursor(),
            )
        };
        let (items, highlight): (Vec<CString>, usize) = if let Some((words, i)) = s.overlay() {
            (
                words
                    .iter()
                    .skip(i / 5 * 5)
                    .take(5)
                    .map(|w| CString::new(w.as_str()).unwrap())
                    .collect(),
                i % 5,
            )
        } else {
            (
                s.results()
                    .items
                    .iter()
                    .skip(s.highlight() / 5 * 5)
                    .take(5)
                    .map(|c| CString::new(c.primary.display()).unwrap())
                    .collect(),
                s.highlight() % 5,
            )
        };
        DISPLAYED.set((!items.is_empty()).then_some((engine as u64, s.revision())));
        let hints = s.prediction_snapshot().map_or(0, |p| {
            1 | if p.tab { 2 } else { 0 } | if p.permits_number(1) { 4 } else { 0 }
        });
        Some((event, delete, preedit, cursor, items, highlight, hints))
    });
    let Some((event, delete, preedit, cursor, items, highlight, hints)) = frame else {
        return 0;
    };
    let commit = CString::new(event.commit).unwrap();
    let ptrs: Vec<_> = items.iter().map(|s| s.as_ptr()).collect();
    // SAFETY: C 呼叫者持有 engine，切片長度最多五，字串存活至同步呼叫返回。
    unsafe {
        render(
            engine,
            delete.into(),
            commit.as_ptr(),
            preedit.as_ptr(),
            cursor as u32,
            ptrs.as_ptr(),
            ptrs.len() as u32,
            highlight as u32,
            hints,
        )
    };
    i32::from(key != 266 && !event.pass)
}
fn main() -> Result<(), String> {
    let mode = std::env::args().nth(1);
    let installed = mode.as_deref() == Some("--ibus");
    let root = match mode.as_deref() {
        Some("--ibus") => PathBuf::from(std::env::var_os("HOME").ok_or("HOME")?)
            .join(".local/share/keyboard-test"),
        Some("--check") => PathBuf::from(std::env::args_os().nth(2).ok_or("--check DIR")?),
        None if std::env::var("KEYBOARD_ISOLATED").as_deref() == Ok("1") => PathBuf::from("."),
        _ => return Err("請使用 IBus 或 desktop/isolated.sh".into()),
    };
    let mut cfg: Config = fs::read_to_string(root.join("policy.conf"))
        .map_err(|e| e.to_string())?
        .parse()?;
    if installed && root.join("deferred-space").is_file() {
        cfg.deferred = true;
    }
    let mut session = Session::load_desktop(&root.join("data"), cfg)?;
    if mode.as_deref() == Some("--check") {
        return Ok(());
    }
    if installed && root.join("enable-recent").is_file() {
        let essay = keyboard::checked(&root.join("data"), keyboard::FREQ)?;
        MARKER.set(Some(root.join("enable-recent")));
        session.enable_recent(root.join("recent.tsv"), &essay);
    }
    CORE.set(Some(session));
    // SAFETY: 主執行緒上初始化一次，IBus 只在此執行緒呼叫 dispatch。
    if unsafe { run_bus(installed.into()) } != 0 {
        return Err("IBus 註冊失敗".into());
    }
    Ok(())
}
