#![forbid(unsafe_code)]
use keyboard::*;
use std::{
    env, fs,
    io::{self, Write},
};
const HELP: &str =
    "keyboard [interactive | query CODE] --data DIR [--config FILE] [--explain] [--exact]";
fn show(r: &Results, offset: usize, limit: usize, forms: &Forms, explain: bool) -> io::Result<()> {
    let mut out = io::stdout().lock();
    for (i, c) in r.items.iter().enumerate().skip(offset).take(limit) {
        writeln!(out, "{}. {}", i + 1, c.primary.display())?;
        if explain {
            for p in std::iter::once(&c.primary).chain(&c.others) {
                writeln!(
                    out,
                    "   校準={} 調權={} 消耗={} 詞表={:?} 反向自={:?}",
                    p.calibrated, p.adjustment, p.consumed_length, p.origin, p.traditional_from
                )?;
                writeln!(
                    out,
                    "   {} {:?} {} 字頻={} 來源={:?} 衍生自={:?} TS={:?} 分類={:?}",
                    p.provider_id,
                    p.match_type,
                    p.code,
                    p.score,
                    p.evidence,
                    p.simplified_from,
                    forms.targets(&p.text),
                    forms.classify(p.text.chars().next().unwrap())
                )?;
            }
        }
    }
    if r.items.is_empty() {
        writeln!(out, "沒有候選")?;
    }
    if offset == 0 && explain {
        for note in &r.notes {
            writeln!(out, "{note}")?;
        }
        for p in &r.blocked {
            writeln!(out, "策略排除：{p:?}")?;
        }
    }
    Ok(())
}
fn warn_filter() {
    eprintln!("禁簡只排除有 OpenCC 雙向證據的專用字；未知字保留。")
}
fn run() -> Result<(), String> {
    let mut args = env::args().skip(1).peekable();
    let query = match args.peek().map(String::as_str) {
        Some("query") => {
            args.next();
            Some(args.next().ok_or(HELP)?)
        }
        Some("interactive") => {
            args.next();
            None
        }
        _ => None,
    };
    let portable = args.peek().is_none();
    let mut dir = None;
    let mut explain = false;
    let mut cfg = Config::default();
    let mut exact = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--data" => dir = Some(args.next().ok_or(HELP)?),
            "--config" => {
                cfg = fs::read_to_string(args.next().ok_or(HELP)?)
                    .map_err(|e| e.to_string())?
                    .parse()?
            }
            "--exact" => exact = true,
            "--explain" => explain = true,
            "--help" => {
                println!("{HELP}");
                return Ok(());
            }
            _ => return Err(HELP.into()),
        }
    }
    let root = if portable {
        let exe = env::current_exe().map_err(|e| e.to_string())?;
        let base = exe.parent().ok_or(HELP)?;
        cfg = fs::read_to_string(base.join("policy.conf"))
            .map_err(|e| format!("policy.conf: {e}"))?
            .parse()?;
        base.join("data")
    } else {
        std::path::PathBuf::from(dir.ok_or(HELP)?)
    };
    let d = root.as_path();
    if cfg.settings.ban {
        warn_filter()
    }
    let mut session = if exact {
        let mut s = Session::new(
            Forms::load(d, cfg.settings.ban || cfg.reverse || d.join(ST).exists())?,
            cfg,
        )?;
        s.add("cangjie", "zh", Dictionary::load(d)?);
        s
    } else {
        Session::load(d, cfg)?
    };
    if let Some(code) = query {
        session.replace(&code);
        return match show(session.results(), 0, usize::MAX, session.forms(), explain) {
            Err(e) if e.kind() != io::ErrorKind::BrokenPipe => Err(e.to_string()),
            _ => Ok(()),
        };
    }
    println!(
        "輸入英文字母查詢 · :n/:p 翻頁 :e 解說 :ban :convert :reserve :reverse 切換 :q 離開\n:keys abmk Tab gi Space（逐鍵重播，支援 Up Down Left Right Backspace Esc Enter 1–5）\n:trigger english 手動觸發，:trigger auto 還原"
    );
    let mut page: usize = 0;
    loop {
        print!("輸入> ");
        io::stdout().flush().map_err(|e| e.to_string())?;
        let mut line = String::new();
        if io::stdin()
            .read_line(&mut line)
            .map_err(|e| e.to_string())?
            == 0
        {
            break;
        }
        let code = line.trim();
        match code {
            ":q" => break,
            ":e" => {
                explain = !explain;
                println!("解說={explain}");
                continue;
            }
            ":n" if page + 5 < session.results().items.len() => {
                page += 5;
                session.focus_item(page)
            }
            ":p" if page >= 5 => {
                page -= 5;
                session.focus_item(page)
            }
            ":n" | ":p" => {
                println!("已到頁界");
                continue;
            }
            ":ban" | ":convert" | ":reserve" | ":reverse" => {
                let mut c = session.config().clone();
                match code {
                    ":ban" => c.settings.ban = !c.settings.ban,
                    ":convert" => c.settings.convert = !c.settings.convert,
                    ":reserve" => c.settings.reserve = !c.settings.reserve,
                    _ => c.reverse = !c.reverse,
                }
                if c.settings.ban {
                    warn_filter()
                }
                if let Err(e) = session.configure(c) {
                    eprintln!("{e}")
                } else {
                    println!("{:?}", session.config());
                    page = 0
                }
                continue;
            }
            _ if code.starts_with(":trigger ") => {
                let id = &code[9..];
                session.trigger((id != "auto").then(|| id.into()));
                page = 0
            }
            _ if code.starts_with(":keys ") => {
                for token in code[6..].split_whitespace() {
                    use Key::*;
                    let key = match token {
                        "Tab" => Tab,
                        "Space" => Space,
                        "Enter" => Enter,
                        "Up" => Up,
                        "Down" => Down,
                        "Left" => Left,
                        "Right" => Right,
                        "Backspace" => Backspace,
                        "Esc" => Esc,
                        "Blur" => Blur,
                        "1" | "2" | "3" | "4" | "5" => Number(token.parse().unwrap()),
                        _ if token.bytes().all(|b| b.is_ascii_alphabetic()) => {
                            for c in token.chars() {
                                if session.key(Letter(c)).pass {
                                    println!("放行 {c}")
                                }
                            }
                            continue;
                        }
                        _ => {
                            println!("無效按鍵 {token}");
                            break;
                        }
                    };
                    let e = session.key(key);
                    if e.pass || !e.commit.is_empty() {
                        println!("{e:?}")
                    }
                }
                page = session.highlight() / 5 * 5;
                println!(
                    "已選={} 餘碼={} 游標={} 高亮={}",
                    session.selected(),
                    session.input(),
                    session.cursor(),
                    session.highlight() + 1
                )
            }
            _ => {
                if code.is_empty() || !code.bytes().all(|b| b.is_ascii_alphabetic()) {
                    println!("請輸入英文字母");
                    continue;
                }
                session.replace(code);
                page = 0
            }
        }
        println!("共 {} 項", session.results().items.len());
        show(session.results(), page, 5, session.forms(), explain).map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}
