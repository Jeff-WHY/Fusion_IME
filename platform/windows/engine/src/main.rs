#[cfg(any(test, feature = "tsf-pipe"))]
mod pipe;
#[path = "../../protocol/wire.rs"]
mod wire;
use keyboard::{Chinese, Config, Dictionary, English, Forms, Key, Session, Spacing};
use std::{env, io, sync::mpsc, thread, time::{Duration, Instant}};

fn fixture() -> Result<Session, String> {
    let mut s = Session::new(Forms::parse("國\t国", Some("国\t國"))?, Config::default())?;
    let d = Dictionary::parse("[DATA]\na 甲\na 乙\na 丙\na 丁\na 戊\na 己\na 庚\na 辛\nab 明\nmk 天\nanmk 𨳨", "漢字\t倉頡碼\t標註", "國\t1000")?;
    s.add("cangjie", "zh", Chinese::new(d, "明天\t58948", "...\n明天\tm\n明天\tn")?);
    s.add("english", "en", English::parse("hello 9000\nworld 7000")?);
    Ok(s)
}

fn key(v: &str) -> Option<Key> {
    use Key::*;
    Some(match v {
        "Space" => Space, "Esc" => Esc, "Enter" => Enter, "Tab" => Tab,
        "Left" => Left, "Right" => Right, "Up" => Up, "Down" => Down,
        "Backspace" => Backspace, "Shift" => Shift,
        _ => match v.as_bytes() {
            [c] if c.is_ascii_alphabetic() => Letter(*c as char),
            [c @ b'1'..=b'5'] => Number((c-b'0') as usize),
            _ => return None,
        }
    })
}

#[derive(Default)]
struct Client { ready: bool, last: u64 }

struct Engine {
    session: Session,
    spacing: Spacing,
    generation: u64,
    clients: [Client; 2],
    owner: Option<(u64,u64,u64)>,
    epoch: u64,
    pending: Option<(u64, Instant)>,
    snapshot: u64,
}

fn number(s: &str) -> Option<u64> {
    if s.starts_with('0') || !s.bytes().all(|b| b.is_ascii_digit()) { return None; }
    s.parse().ok()
}

impl Engine {
    fn reset(&mut self) {
        self.session.abort_edit();
        self.spacing.key(&mut self.session, Key::Blur, None);
        self.owner = None;
        self.pending = None;
        self.snapshot = 0;
    }

    fn process(&mut self, msg: &str) -> Option<String> {
        let fields: Vec<_> = msg.split('\t').collect();
        let [op, id, rest @ ..] = fields.as_slice() else { return None };
        let id = number(id)?;
        let client = self.clients.get_mut(usize::try_from(id-1).ok()?)?;
        if *op == "Hello" {
            let ["1", minor, "shift-v2"] = rest else { return None };
            minor.parse::<u16>().ok()?;
            if client.ready { return None; }
            client.ready = true;
            return Some(format!("Ready\t{id}\t1\t0\tshift-v2\t{}\t1",self.generation));
        }
        let [gen_id, ctx, epoch, req, "1", args @ ..] = rest else { return None };
        let (ctx, epoch, req) = (number(ctx)?, number(epoch)?, number(req)?);
        if !client.ready || number(gen_id)? != self.generation || req <= client.last { return None; }
        client.last = req;
        let tag = format!("{id}\t{gen_id}\t{ctx}\t{epoch}\t{req}\t1");
        let lease = (id,ctx,epoch);
        if self.pending.is_some_and(|(_,t)| t.elapsed() >= Duration::from_millis(250)) {
            self.reset();
        }
        if (*op,args) == ("Focus", &[][..]) && epoch > self.epoch {
            self.reset();
            self.epoch = epoch;
            self.owner = Some(lease);
            return Some(format!("Ok\t{tag}"));
        }
        if self.owner != Some(lease) { return None; }
        match (*op,args) {
            ("Blur"|"Reset"|"Cancel"|"Close", []) => {
                self.reset();
                if *op == "Close" { self.clients[id as usize-1].ready = false; }
                return Some(format!("Ok\t{tag}"));
            }
            ("Applied"|"Aborted", [edit]) if self.pending?.0 == number(edit)? => {
                self.pending = None;
                if *op == "Aborted" {
                    self.reset();
                    return Some(format!("Ok\t{tag}"));
                }
                if !self.session.confirm_edit(number(edit)?) { self.reset(); return None; }
                let mut reply = format!("Ok\t{tag}");
                if let Some(view) = self.session.prediction_snapshot() {
                    let (words, _) = self.session.overlay()?;
                    let mask = (1..=view.slots).fold(0u8, |bits, n| {
                        bits | ((view.permits_number(n) as u8) << (n - 1))
                    });
                    reply.push_str(&format!("\tPrediction\t{edit}\t{}\t{}\t{mask}", view.revision, view.tab as u8));
                    for word in words.iter().take(5) {
                        reply.push('\t');
                        reply.push_str(word);
                    }
                }
                return Some(reply);
            }
            _ if self.pending.is_some() => return None,
            _ => (),
        }
        let s = &mut self.session;
        let printable = matches!((*op,args), ("Key", [v]) if v.len()==1 &&
            (v.as_bytes()[0].is_ascii_punctuation() || matches!(v.as_bytes()[0], b'0'|b'6'..=b'9')));
        let k = match (*op,args) {
            _ if printable => Key::Enter,
            ("Predict", [rev, version, source, slot]) if number(rev)? == self.snapshot => {
                let view = s.prediction_snapshot()?;
                let n = usize::try_from(number(slot)?).ok()?;
                match *source {
                    "Tab" if n == 1 && view.tab => (),
                    "Shift" if view.permits_number(n) => (),
                    _ => return None,
                }
                s.prediction_key(number(version)?, n)?
            }
            ("Key", ["Tab"]) if s.input().is_empty() && s.overlay().is_some() => return None,
            ("Key", [v]) => key(v)?,
            ("Select", [rev, candidate]) if number(rev)? == self.snapshot && s.overlay().is_none() => {
                let slot = usize::try_from(number(candidate)?-1).ok()?;
                s.click_key(s.revision(),slot)?
            }
            _ => return None,
        };
        if matches!(k,Key::Letter(_)) && s.input().len()+s.selected().len() >= 128 {
            self.reset();
            return None;
        }
        let event = s.prepare_edit(req, |s| {
            if printable {
                self.spacing.punctuation(s, args[0].as_bytes()[0] as char, None).0
            } else {
                self.spacing.key(s, k, None)
            }
        })?;
        self.snapshot = req;
        self.pending = Some((req,Instant::now()));
        let start = s.highlight()/5*5;
        let cursor = s.selected().encode_utf16().count()+s.cursor();
        let mut out = format!("Frame\t{tag}\t{}\t{}{}\t{cursor}\t{}\t{}\t{}\t{req}\t{req}\t{}",
            if event.pass {"pass"} else {"handled"}, s.selected(),s.input(),
            s.results().items.len(), start, s.highlight(),event.commit);
        for (i,c) in s.results().items.iter().skip(start).take(5).enumerate() {
            out.push_str(&format!("\t{}\t{}",i+1,c.primary.text));
        }
        out.push_str(if s.config().english_first { "\tEN" } else { "\tZH" });
        Some(out)
    }
}

fn run() -> io::Result<()> {
    let invalid = io::ErrorKind::InvalidInput;
    let mut session = match env::args().nth(1).as_deref() {
        Some("--fixture") => fixture(),
        Some("--public") if env::var_os("KEYBOARD_NO_ASPELL").is_some() => {
            let dir = std::path::PathBuf::from(env::args_os().nth(2).ok_or(invalid)?);
            for line in include_str!("../../../../research/sources.tsv").lines() {
                let (name, _) = line.split_once('\t').ok_or(invalid)?;
                if !dir.join(name).is_file() { return Err(invalid.into()); }
            }
            Session::load_desktop(&dir, Config::default())
        }
        _ => return Err(invalid.into()),
    }.map_err(|_| invalid)?;
    let policy = env::current_exe()?.with_file_name("prediction.conf");
    if policy.try_exists()? {
        session.configure_prediction(&std::fs::read_to_string(policy)?).map_err(|_| invalid)?;
    }
    if !env::args().any(|arg| arg == "--memory-off") {
        let essay = if env::args().nth(1).as_deref() == Some("--public") {
            let dir = std::path::PathBuf::from(env::args_os().nth(2).ok_or(invalid)?);
            keyboard::checked(&dir, keyboard::FREQ).map_err(|_| invalid)?
        } else { "明天\t58000".to_owned() };
        session.enable_session_recent(&essay);
    }
    use std::hash::{BuildHasher, RandomState};
    // Correlation only; this is not an authentication credential.
    let generation = RandomState::new().hash_one(std::process::id()).max(1);
    let mut engine = Engine { session, spacing: Spacing::default(), generation, clients: Default::default(), owner: None,
        epoch: 0, pending: None, snapshot: 0 };
    #[cfg(feature = "tsf-pipe")]
    if env::args().any(|arg| arg == "--pipe") { pipe::serve(&mut engine); }
    // Only this thread owns Session. A blocked peer cannot hold a pending edit alive.
    let (tx, input) = mpsc::sync_channel(1);
    let (output, rx) = mpsc::sync_channel::<String>(1);
    thread::spawn(move || {
        let mut src = io::stdin().lock();
        while let Ok(msg) = wire::read(&mut src) {
            if tx.send(msg).is_err() { break; }
        }
    });
    thread::spawn(move || {
        let mut dst = io::stdout().lock();
        for reply in rx {
            if wire::send(&mut dst, &reply).is_err() { std::process::exit(1); }
        }
    });
    loop {
        let wait = engine.pending.map_or(Duration::from_secs(60), |(_,t)|
            Duration::from_millis(250).saturating_sub(t.elapsed()));
        match input.recv_timeout(wait) {
            Ok(msg) => {
                let reply = engine.process(&msg).unwrap_or_else(|| "Reject".into());
                output.try_send(reply).map_err(|_| io::ErrorKind::BrokenPipe)?;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if engine.pending.is_some() { engine.reset(); }
            }
            _ => return Err(io::ErrorKind::BrokenPipe.into()),
        }
    }
}
fn main() {
    if run().is_err() { std::process::exit(1); }
}
