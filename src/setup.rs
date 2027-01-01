//! 只管理七份固定公開資料，不讀使用者詞庫或最近詞。
use keyboard::{CJ3, CJ5, Config, EN, FREQ, HK, SOURCES, ST, Session, TS, checked};
use std::{
    env,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const USAGE: &str =
    "dictionaries [--desktop] check | setup [--yes] | import DIR | repair [DIR | --yes]";
// 檔案身分、網址和摘要只取自編譯清單；大小是傳輸上限。
const LIMITS: [(&str, u64); 7] = [
    (CJ3, 1480224),
    (CJ5, 1348789),
    (EN, 1332881),
    (FREQ, 5884770),
    (HK, 5880483),
    (ST, 36038),
    (TS, 104520),
];
struct Entry {
    name: &'static str,
    url: &'static str,
    size: u64,
}
fn entries(external: &str) -> Result<Vec<Entry>> {
    if external.lines().ne(SOURCES.lines()) || SOURCES.lines().count() != 7 {
        return Err("Manifest mismatch: research/sources.tsv".into());
    }
    LIMITS
        .iter()
        .map(|&(name, size)| {
            let line = SOURCES
                .lines()
                .find(|l| l.split('\t').next() == Some(name))
                .ok_or("unknown file")?;
            let url = line.split('\t').nth(2).ok_or("missing URL")?;
            if !url.starts_with("https://raw.githubusercontent.com/") {
                return Err("unexpected host".into());
            }
            Ok(Entry { name, url, size })
        })
        .collect()
}
// 同時檢查中間目錄，包括斷開的連結。
fn inspect(path: &Path, dir: bool) -> Result<Option<u64>> {
    if path
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err("Use an absolute local directory without ..".into());
    }
    #[cfg(windows)]
    if let Some(std::path::Component::Prefix(p)) = path.components().next() {
        use std::path::Prefix;
        if !matches!(p.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)) {
            return Err("Local drive required".into());
        }
    }
    for p in path.ancestors().filter(|p| !p.as_os_str().is_empty()) {
        let m = match fs::symlink_metadata(p) {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("{}: {e}", p.display()).into()),
        };
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if m.file_attributes() & 0x400 != 0 {
                return Err(format!("Unsafe path: {}", p.display()).into());
            }
        }
        if m.is_symlink()
            || if p == path && !dir {
                !m.is_file()
            } else {
                !m.is_dir()
            }
        {
            return Err(format!("Unsafe path: {}", p.display()).into());
        }
    }
    Ok(match fs::symlink_metadata(path) {
        Ok(m) => Some(m.len()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.into()),
    })
}
#[cfg(not(windows))]
fn transport(item: &Entry) -> Command {
    let mut cmd = Command::new("curl");
    cmd.args([
        "-q",
        "-fsS",
        "--proto",
        "=https",
        "--connect-timeout",
        "15",
        "--max-time",
        "90",
        "--max-filesize",
        &item.size.to_string(),
        "--",
        item.url,
    ]);
    cmd
}
#[cfg(windows)]
fn transport(item: &Entry) -> Command {
    let mut cmd = Command::new(
        PathBuf::from(env::var_os("SystemRoot").unwrap())
            .join(r"System32\WindowsPowerShell\v1.0\powershell.exe"),
    );
    cmd.env("FUSION_SOURCE", item.url).args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        r#"
 $ErrorActionPreference='Stop'
 $r=[Net.HttpWebRequest]::Create($env:FUSION_SOURCE)
 $r.AllowAutoRedirect=$false; $r.Timeout=15000; $r.ReadWriteTimeout=30000
 $response=$r.GetResponse()
 if ([int]$response.StatusCode -ne 200) {exit 1}
 $stream=$response.GetResponseStream(); $out=[Console]::OpenStandardOutput()
 $buf=New-Object byte[] 65536; $timer=[Diagnostics.Stopwatch]::StartNew()
 while (($n=$stream.Read($buf,0,$buf.Length)) -gt 0) {
   if ($timer.Elapsed.TotalSeconds -gt 90) {exit 1}
   $out.Write($buf,0,$n)
 }
 "#,
    ]);
    cmd
}
fn fetch(item: &Entry) -> Result<Vec<u8>> {
    for attempt in 1..=3 {
        let mut child = transport(item)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()?;
        let mut bytes = Vec::new();
        let read = child
            .stdout
            .take()
            .unwrap()
            .take(item.size + 1)
            .read_to_end(&mut bytes);
        if read.is_err() || bytes.len() as u64 > item.size {
            let _ = child.kill();
        }
        let status = child.wait()?;
        read?;
        if bytes.len() as u64 > item.size {
            return Err("oversized response".into());
        }
        if status.success() && bytes.len() as u64 == item.size {
            return Ok(bytes);
        }
        if attempt < 3 {
            std::thread::sleep(std::time::Duration::from_secs(attempt));
        }
    }
    Err(format!("Download failed: {}. Retry or import DIR", item.name).into())
}
fn trial(dir: &Path) -> Result<()> {
    let mut session = Session::load_desktop(dir, Config::default())?;
    session.replace("anmk");
    if !session
        .results()
        .items
        .iter()
        .take(2)
        .map(|c| c.primary.text.as_str())
        .eq(["𨳨", "明天"])
    {
        return Err("Trial query failed".into());
    }
    Ok(())
}
struct Stage(PathBuf);
impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn prompt(msg: &str) -> Result<String> {
    print!("{msg}");
    io::stdout().flush()?;
    let mut s = String::new();
    io::stdin().read_line(&mut s)?;
    Ok(s.trim().to_string())
}
pub fn run(mut args: Vec<String>) -> Result<()> {
    let exe = env::current_exe()?;
    let package = exe.parent().ok_or(USAGE)?;
    let desktop = args.first().is_some_and(|a| a == "--desktop");
    let base = if desktop {
        args.remove(0);
        PathBuf::from(env::var_os("HOME").ok_or("HOME missing")?).join(".local/share/keyboard-test")
    } else {
        package.to_owned()
    };
    if !base.is_absolute() {
        return Err("absolute HOME required".into());
    }
    let manifest = package.join("research/sources.tsv");
    inspect(&manifest, false)?;
    let files = entries(&fs::read_to_string(manifest)?)?;
    let data = base.join("data");
    inspect(&data, true)?;
    let op = args.first().ok_or(USAGE)?.as_str();
    let yes = args.get(1).is_some_and(|a| a == "--yes");
    let mut source = match (op, args.len(), yes) {
        ("check" | "setup" | "repair", 1, _) | ("setup" | "repair", 2, true) => None,
        ("import" | "repair", 2, false) => Some(PathBuf::from(&args[1])),
        _ => return Err(USAGE.into()),
    };
    let write = op != "check";
    let _lock = if write {
        fs::create_dir_all(&base)?;
        let path = base.join(".dictionary.lock");
        inspect(&path, false)?;
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path)?;
        file.try_lock().map_err(|_| "Setup busy / 設定中")?;
        Some(file)
    } else {
        None
    };
    let mut todo = Vec::new();
    let mut corrupt = false;
    for f in &files {
        let state = inspect(&data.join(f.name), false)?;
        let valid = state == Some(f.size) && checked(&data, f.name).is_ok();
        println!(
            "{} {}",
            if valid {
                "OK"
            } else if state.is_some() {
                "SHA-256 mismatch"
            } else {
                "Missing"
            },
            f.name
        );
        if !valid {
            corrupt |= state.is_some();
            todo.push((f, state.is_some()));
        }
    }
    if corrupt && op != "repair" {
        return Err("保留原檔 / run dictionaries repair [DIR]".into());
    }
    let policy = base.join("policy.conf");
    let need_policy = desktop && inspect(&policy, false)?.is_none();
    if todo.is_empty() {
        trial(&data)?;
    } else {
        if !write {
            return Err("Incomplete / 字庫未齊".into());
        }
        if source.is_none() {
            println!(
                "{} bytes · THIRD_PARTY_NOTICES.md / LICENSES/",
                todo.iter().map(|(f, _)| f.size).sum::<u64>()
            );
            for (f, _) in &todo {
                println!("{}  {}", f.size, f.url);
            }
            println!(
                "Cangjie3-Plus / Cangjie5 · Gong Chen et al. (Essay) · CanCLID · OpenCC · SymSpell (Google Books Ngram / SCOWL). See notices before downloading."
            );
            if !yes {
                match prompt("下載 / Download [y], offline import [i], cancel [Enter]: ")?.as_str()
                {
                    "y" | "Y" => (),
                    "i" | "I" => {
                        let s = prompt("Directory: ")?;
                        if s.is_empty() {
                            return Err("Cancelled".into());
                        }
                        source = Some(s.into())
                    }
                    _ => return Err("Cancelled".into()),
                }
            }
        }
        let tag = format!(
            "{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
        );
        let temp = base.join(format!(".stage-{tag}"));
        fs::create_dir(&temp)?;
        let stage = Stage(temp);
        for f in &files {
            let missing = todo.iter().any(|(i, _)| i.name == f.name);
            let src = if missing {
                source.as_ref()
            } else {
                Some(&data)
            };
            let bytes = if let Some(dir) = src {
                let path = dir.join(f.name);
                if inspect(&path, false)? != Some(f.size) {
                    return Err(format!("Missing or wrong size: {}", path.display()).into());
                }
                fs::read(path)?
            } else {
                println!("Downloading {}", f.name);
                fetch(f)?
            };
            let mut out = File::create_new(stage.0.join(f.name))?;
            out.write_all(&bytes)?;
            out.sync_all()?;
            drop(out);
            checked(&stage.0, f.name)?;
        }
        trial(&stage.0)?;
        // 只發布原本缺少或已確認損壞的檔案。正常檔案永不替換。
        publish(&base, &data, &stage.0, &tag, todo)?;
    }
    if need_policy && write {
        let mut out = File::create_new(policy)?;
        out.write_all(include_bytes!("../policy.conf"))?;
    }
    println!("Ready / 字庫就緒: {}", data.display());
    Ok(())
}

fn publish(
    base: &Path,
    data: &Path,
    stage: &Path,
    tag: &str,
    todo: Vec<(&Entry, bool)>,
) -> Result<()> {
    let corrupt = todo.iter().any(|(_, bad)| *bad);
    if inspect(data, true)?.is_none() {
        fs::rename(stage, data)?;
    } else {
        let backup = base.join(format!("dictionary-backup-{tag}"));
        if corrupt {
            fs::create_dir(&backup)?;
            println!("Backup: {}", backup.display());
        }
        let mut published = Vec::new();
        let result = (|| -> Result<()> {
            for (f, bad) in todo {
                let target = data.join(f.name);
                let new = stage.join(f.name);
                if bad {
                    inspect(&target, false)?;
                    let mut save = File::create_new(backup.join(f.name))?;
                    io::copy(&mut File::open(&target)?, &mut save)?;
                    save.sync_all()?;
                    fs::rename(new, &target)?;
                } else {
                    fs::hard_link(new, &target)?;
                }
                published.push((target, bad));
            }
            Ok(())
        })();
        if let Err(e) = result {
            for (target, bad) in published.into_iter().rev() {
                if bad {
                    fs::rename(backup.join(target.file_name().unwrap()), target)?
                } else {
                    fs::remove_file(target)?
                }
            }
            return Err(e);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pinned_only() {
        assert_eq!(
            entries(SOURCES)
                .unwrap()
                .iter()
                .map(|e| e.size)
                .sum::<u64>(),
            16067705
        );
        assert!(entries(&SOURCES.replace("raw.github", "other.github")).is_err());
        assert!(entries(&format!("{SOURCES}{SOURCES}")).is_err());
        assert!(inspect(Path::new("../other"), true).is_err());
    }
    #[test]
    fn rollback_on_partial_publish() -> Result<()> {
        let root = env::temp_dir().join(format!(
            "fusion-rollback-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
        ));
        fs::create_dir(&root)?;
        let _cleanup = Stage(root.clone());
        let data = root.join("data");
        let stage = root.join("new");
        fs::create_dir(&data)?;
        fs::create_dir(&stage)?;
        let files = entries(SOURCES)?;
        fs::write(data.join(CJ3), "old")?;
        fs::write(stage.join(CJ3), "new")?;
        fs::write(stage.join(CJ5), "added")?;
        // 第三個暫存檔消失：復原第一個檔案，撤回第二個。
        assert!(
            publish(
                &root,
                &data,
                &stage,
                "test",
                vec![(&files[0], true), (&files[1], false), (&files[2], false)]
            )
            .is_err()
        );
        assert_eq!(fs::read(data.join(CJ3))?, b"old");
        assert!(!data.join(CJ5).exists());
        Ok(())
    }
}
