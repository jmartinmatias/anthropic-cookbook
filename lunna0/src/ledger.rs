//! The history on disk: one JSON record a line, each naming the hash of the one
//! before. Opening it replays everything, so stored verdicts are never trusted.
use crate::VERSION;
use crate::engine::Engine;
use crate::json::{Json, obj};
use crate::sha256;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::PathBuf;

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
        file.lock().map_err(io)?;
        let mut text = String::new();
        file.read_to_string(&mut text).map_err(io)?;
        if !text.is_empty() && !text.ends_with('\n') {
            return Err(format!("{path}: the last record is cut off"));
        }
        let mut ledger = Ledger { file, engine: Engine::default(), hashes: vec![] };
        ledger.engine.shelf.folders = library.to_vec();
        for (i, line) in text.lines().enumerate() {
            ledger.replay(line).map_err(|e| format!("{path}, record {}: {e}", i + 1))?;
        }
        Ok(ledger)
    }

    pub fn head(&self) -> &str {
        self.hashes.last().map_or("", String::as_str)
    }

    fn replay(&mut self, line: &str) -> Result<(), String> {
        let record = Json::parse(line)?;
        let version = record.str("version").unwrap_or("none");
        if version != VERSION {
            return Err(format!("written by {version}, and this is {VERSION}"));
        }
        let get = |k: &str| record.get(k).cloned().ok_or(format!("no `{k}`"));
        let actor = record.str("actor").ok_or("no `actor`")?;
        let input = get("input")?;
        let result = self.engine.apply(&input)?;
        if result != get("result")? {
            return Err("replaying it gives another result than the one recorded".into());
        }
        let is_seal = result.str("verdict") == Some("sealed");
        let (text, hash) = self.seal_record(actor, input, result);
        // Compares the whole line, so nothing can hide in extra fields.
        if text != line {
            return Err("its text, order or hash does not fit the chain".into());
        }
        self.push(hash, is_seal);
        Ok(())
    }

    fn push(&mut self, hash: String, is_seal: bool) {
        // The first seal is the policy's name. Sealing again changes nothing.
        if is_seal && self.engine.policy.is_empty() {
            self.engine.policy = hash.clone();
        }
        self.hashes.push(hash);
    }

    fn seal_record(&self, actor: &str, input: Json, result: Json) -> (String, String) {
        let body = obj([
            ("seq", self.engine.seq().into()),
            ("prev", self.head().into()),
            ("version", VERSION.into()),
            ("actor", actor.into()),
            ("input", input),
            ("result", result),
        ]);
        let hash = sha256::hex(body.to_string().as_bytes());
        (body.with("hash", hash.as_str()).to_string(), hash)
    }

    /// Judges an input and records it, whatever the verdict.
    pub fn append(&mut self, actor: &str, input: Json) -> Result<Json, String> {
        let result = self.engine.apply(&input)?;
        let (line, hash) = self.seal_record(actor, input, result.clone());
        self.file
            .write_all(format!("{line}\n").as_bytes())
            .and_then(|_| self.file.sync_data())
            .map_err(|e| format!("could not write the ledger: {e}"))?;
        self.push(hash, result.str("verdict") == Some("sealed"));
        Ok(result.with("record", self.engine.seq()))
    }
}
