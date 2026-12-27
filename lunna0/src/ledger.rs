//! The history on disk: one JSON record a line, each naming the hash of the one
//! before. Opening it replays everything, so stored verdicts are never trusted.
use crate::VERSION;
use crate::engine::Engine;
use crate::json::{Json, obj};
use crate::sha256;
use std::fs::{File, OpenOptions, TryLockError};
use std::io::{Error, Read, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// How long to wait for another program that holds the ledger. Whoever asks gets an answer.
const WAIT: Duration = Duration::from_secs(60);

/// One line of the file. Its number and hashes come from its place in the chain.
struct Record {
    version: String,
    actor: String,
    input: Json,
    result: Json,
}

impl Record {
    fn parse(line: &str) -> Result<Record, String> {
        let json = Json::parse(line)?;
        let get = |k: &str| json.get(k).cloned().ok_or(format!("no `{k}`"));
        Ok(Record {
            version: json.str("version").unwrap_or("none").into(),
            actor: json.str("actor").ok_or("no `actor`")?.into(),
            input: get("input")?,
            result: get("result")?,
        })
    }

    /// The only text that it can have at this place, and its hash.
    fn seal(&self, seq: u64, prev: &str) -> (String, String) {
        let body = obj([
            ("seq", seq.into()),
            ("prev", prev.into()),
            ("version", self.version.as_str().into()),
            ("actor", self.actor.as_str().into()),
            ("input", self.input.clone()),
            ("result", self.result.clone()),
        ]);
        let hash = sha256::hex(body.to_string().as_bytes());
        (body.with("hash", hash.as_str()).to_string(), hash)
    }

    /// Compares the whole line, so nothing can hide in extra fields.
    fn fits(&self, line: &str, seq: u64, prev: &str) -> Result<String, String> {
        let (text, hash) = self.seal(seq, prev);
        if text == line { Ok(hash) } else { Err("its text, order or hash does not fit the chain".into()) }
    }

    fn is_seal(&self) -> bool {
        self.result.str("verdict") == Some("sealed")
    }
}

/// Locks a ledger until the file is dropped, and reads it. `lock` says how.
fn read_locked(file: &mut File, lock: fn(&File) -> Result<(), TryLockError>) -> std::io::Result<Vec<u8>> {
    // Reading a pipe could take forever.
    if !file.metadata()?.is_file() {
        return Err(Error::other("this is no file"));
    }
    let start = Instant::now();
    while let Err(e) = lock(file) {
        match e {
            TryLockError::Error(e) => return Err(e),
            TryLockError::WouldBlock if start.elapsed() > WAIT => {
                return Err(Error::other("another program has kept it locked for a minute. Try again when that one is done"));
            }
            TryLockError::WouldBlock => std::thread::sleep(Duration::from_millis(10)),
        }
    }
    let mut bytes = vec![];
    file.read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Makes a new file with the rights of another one. It never opens what is there already, not
/// even through a link that somebody has put there.
fn new_file(path: &str, like: &File) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    // Logs can hold secrets, so whoever couldn't read the old one can't read this one.
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let file = options.open(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = like.metadata()?.permissions().mode();
        file.set_permissions(std::fs::Permissions::from_mode(mode | 0o200))?;
    }
    Ok(file)
}

/// The text of a ledger. The end comes first: a crash can cut a record off even within a
/// character, and that is no edit.
fn whole(path: &str, bytes: Vec<u8>) -> Result<String, String> {
    if bytes.last().is_some_and(|b| *b != b'\n') {
        return Err(format!("{path}: the last record is cut off. `lunna repair --ledger '{path}'` takes it away, and keeps a copy of the file"));
    }
    String::from_utf8(bytes).map_err(|e| format!("{path}: {e}"))
}

/// All records with their hashes, if each fits the chain in the version that it names itself.
/// Their verdicts are not judged here.
fn chain(path: &str, text: &str) -> Result<Vec<(Record, String)>, String> {
    let mut all: Vec<(Record, String)> = vec![];
    for (i, line) in text.split_terminator('\n').enumerate() {
        let prev = all.last().map_or("", |(_, hash)| hash);
        let one = Record::parse(line).and_then(|r| r.fits(line, i as u64 + 1, prev).map(|hash| (r, hash)));
        all.push(one.map_err(|e| format!("{path}, record {}: {e}", i + 1))?);
    }
    Ok(all)
}

pub struct Ledger {
    file: File,
    pub engine: Engine,
    pub hashes: Vec<String>,
}

impl Ledger {
    pub fn open(path: &str, create: bool) -> Result<Ledger, String> {
        Ledger::open_with(path, create, &[])
    }

    /// Opens and replays. Holds a lock until dropped, so agents can share a file. `library` is
    /// where the modules are that it has imported from.
    pub fn open_with(path: &str, create: bool, library: &[PathBuf]) -> Result<Ledger, String> {
        let io = |e| format!("{path}: {e}");
        let mut file =
            OpenOptions::new().read(true).append(true).create(create).open(path).map_err(io)?;
        let text = whole(path, read_locked(&mut file, File::try_lock).map_err(io)?)?;
        let mut ledger = Ledger { file, engine: Engine::default(), hashes: vec![] };
        ledger.engine.shelf.folders = library.to_vec();
        for (i, line) in text.split_terminator('\n').enumerate() {
            ledger.replay(line).map_err(|e| format!("{path}, record {}: {e}", i + 1))?;
        }
        Ok(ledger)
    }

    /// The hash of the first seal, once there is one.
    pub fn anchor(&self) -> Option<&str> {
        Some(self.engine.policy.as_str()).filter(|hash| !hash.is_empty())
    }

    pub fn head(&self) -> &str {
        self.hashes.last().map_or("", String::as_str)
    }

    fn replay(&mut self, line: &str) -> Result<(), String> {
        let record = Record::parse(line)?;
        if record.version != VERSION {
            return Err(format!("written by {}, and this is {VERSION}. Rename the file, and `lunna carry NEW_NAME` makes a ledger of this version from it", record.version));
        }
        if self.engine.apply(&record.input)? != record.result {
            return Err("replaying it gives another result than the one recorded".into());
        }
        let hash = record.fits(line, self.engine.seq(), self.head())?;
        self.push(hash, record.is_seal());
        Ok(())
    }

    fn push(&mut self, hash: String, is_seal: bool) {
        // The first seal is the policy's name. Sealing again changes nothing.
        if is_seal && self.engine.policy.is_empty() {
            self.engine.policy = hash.clone();
        }
        self.hashes.push(hash);
    }

    /// Judges an input and records it, whatever the verdict.
    pub fn append(&mut self, actor: &str, input: Json) -> Result<Json, String> {
        let result = self.engine.apply(&input)?;
        let record = Record { version: VERSION.into(), actor: actor.into(), input, result };
        let (line, hash) = record.seal(self.engine.seq(), self.head());
        self.file
            .write_all(format!("{line}\n").as_bytes())
            .and_then(|_| self.file.sync_data())
            .map_err(|e| format!("could not write the ledger: {e}"))?;
        self.push(hash, record.is_seal());
        Ok(record.result.with("record", self.engine.seq()))
    }
}

/// Takes away a last record that was cut off, and keeps a copy of the file as it was. A record that
/// lacks nothing but the end of its line stays.
pub fn repair(path: &str) -> Result<Json, String> {
    let io = |e| format!("{path}: {e}");
    let mut file = OpenOptions::new().read(true).append(true).open(path).map_err(io)?;
    let mut bytes = read_locked(&mut file, File::try_lock).map_err(io)?;
    let size = bytes.len();
    let last = bytes.split_off(bytes.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1));
    if last.is_empty() {
        return Ok(obj([
            ("verdict", "unchanged".into()),
            ("message", "The last record is not cut off, so there is nothing to repair.".into()),
        ]));
    }
    let mut keep = bytes.len();
    let all = chain(path, &whole(path, bytes)?)?;
    let (seq, prev) = (all.len() as u64 + 1, all.last().map_or("", |(_, hash)| hash));
    // A power cut can leave zeros where the text should be.
    let last = &last[..last.iter().rposition(|b| *b != 0).map_or(0, |i| i + 1)];
    let complete = std::str::from_utf8(last).is_ok_and(|l| Record::parse(l).and_then(|r| r.fits(l, seq, prev)).is_ok());
    if complete {
        keep += last.len();
    } else {
        // Nothing may go but the first part of the one record that can stand here. Its hash is
        // the end of a record, and a quote within its texts always has a backslash.
        let start = format!("{{\"seq\":{seq},\"prev\":\"{prev}\",");
        let (start, end) = (start.as_bytes(), b"\"hash\":\"");
        let ended = last.windows(end.len()).position(|w| w == end).is_some_and(|i| i + end.len() + 65 < last.len());
        if ended || !(last.starts_with(start) || start.starts_with(last)) {
            return Err(format!("{path}: what stands after record {} is no record that was cut off, so nothing was changed", seq - 1));
        }
    }
    let copy = format!("{path}.cut");
    // It has to be on the disk before anything goes.
    let mut saved = new_file(&copy, &file).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => format!("{copy} is there already, from an earlier repair. Move it away first"),
        _ => format!("could not write {copy}, so nothing was changed: {e}"),
    })?;
    File::open(path).and_then(|mut old| std::io::copy(&mut old, &mut saved)).and_then(|_| saved.sync_all()).map_err(|e| {
        let _ = std::fs::remove_file(&copy);
        format!("could not write {copy}, so nothing was changed: {e}")
    })?;
    file.set_len(keep as u64).map_err(io)?;
    if complete {
        file.write_all(b"\n").map_err(io)?;
    }
    file.sync_all().map_err(io)?;
    let next = match complete {
        true => "The last record lacked only the end of its line, so it stays. Go on.",
        false => "What was going on when it was cut off is not recorded. Do it again.",
    };
    Ok(obj([
        ("verdict", "repaired".into()),
        ("records", (all.len() as u64 + complete as u64).into()),
        ("dropped_bytes", ((size - keep) as u64).into()),
        ("copy", copy.into()),
        ("next", next.into()),
    ]))
}

/// What counts when two versions judge the same input. The wording doesn't.
fn outcome(result: &Json) -> String {
    let verdict = result.str("verdict").unwrap_or("none");
    result.str("code").map_or(verdict.into(), |code| format!("{verdict}: {code}"))
}

/// Makes the ledger `new` from one of another version, and leaves that one as it is. Judges each
/// input again, but runs no command and reads no file again. `tell` gets each verdict that differs.
pub fn carry(old: &str, new: &str, library: &[PathBuf], mut tell: impl FnMut(Json)) -> Result<Json, String> {
    let io = |e| format!("{old}: {e}");
    // Held to the end, so that nobody adds to it meanwhile.
    let mut source = File::open(old).map_err(io)?;
    let bytes = read_locked(&mut source, File::try_lock_shared).map_err(io)?;
    let records = chain(old, &whole(old, bytes)?)?;

    let part = format!("{new}.part");
    let io = |e| format!("{part}: {e}");
    let file = new_file(&part, &source).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => format!("{part} is there already. If no other `lunna carry` is running, it is left from one that was interrupted: remove it first"),
        _ => io(e),
    })?;
    let mut ledger = Ledger { file, engine: Engine::default(), hashes: vec![] };
    ledger.engine.shelf.folders = library.to_vec();
    let mut differ = 0u64;
    let mut judge_all = || {
        for (i, (record, _)) in records.iter().enumerate() {
            let now = ledger.append(&record.actor, record.input.clone()).map_err(|e| format!("{old}, record {}: {e}", i + 1))?;
            let (was, now, name) = (outcome(&record.result), outcome(&now), now.str("name").unwrap_or(""));
            if was != now {
                differ += 1;
                tell(obj([("record", (i as u64 + 1).into()), ("name", name.into()), ("was", was.into()), ("now", now.into())]));
            }
        }
        // It may have come up meanwhile.
        if std::fs::symlink_metadata(new).is_ok() {
            return Err(format!("{new} is there already"));
        }
        std::fs::rename(&part, new).map_err(io)
    };
    judge_all().inspect_err(|_| {
        let _ = std::fs::remove_file(&part);
    })?;
    let anchor = |hash: Option<&str>| hash.map_or(Json::Null, Json::from);
    Ok(obj([
        ("verdict", "carried".into()),
        ("records", (records.len() as u64).into()),
        ("differ", differ.into()),
        ("from", records.first().map_or("", |(r, _)| &r.version).into()),
        ("old_anchor", anchor(records.iter().find(|(r, _)| r.is_seal()).map(|(_, hash)| hash.as_str()))),
        ("anchor", anchor(ledger.anchor())),
    ]))
}
