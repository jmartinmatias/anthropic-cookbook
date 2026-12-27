//! The state that a ledger describes. `apply` is a pure function of the state
//! and one input: it reads no clock, file or process. That is what lets anyone
//! replay a history and get the same verdicts, failures included.
use crate::export;
use crate::json::{Json, obj};
use crate::kernel::{Added, Context, DataDecl, Env, Failure, Gap, Kind, Local, Node, Path, SHOWN_GOALS, Term};
use crate::shelf::{Imported, Obstacle, Shelf};
use crate::signature;
use crate::syntax::{self, Known, LeftOut, Parsed, Reader, SyntaxError};
use std::collections::BTreeMap;
use std::rc::Rc;

pub const DEFAULT_BUDGET: u64 = 1_000_000;
/// The stack is sized for this many nested steps. See `main.rs`.
pub const MAX_BUDGET: u64 = 1_000_000;
const LOG_TAIL: usize = 4_000;

#[derive(Clone, Default)]
pub struct Engine {
    pub(crate) env: Env,
    /// What was read from a library.
    pub shelf: Shelf,
    pub(crate) sealed: bool,
    /// The record of the first seal.
    pub(crate) sealed_at: Option<u64>,
    /// The hash of the seal's record, set by the ledger. Signatures name it, so
    /// they count under this policy only.
    pub(crate) policy: String,
    /// Goes up when something is admitted: a retry can then end differently.
    generation: u64,
    seq: u64,
    names: BTreeMap<String, Name>,
    /// For a type that came by `with`: the first type of that declaration.
    first: BTreeMap<String, String>,
    /// The arguments that are left out where a name is used.
    pub(crate) left_out: BTreeMap<Rc<str>, LeftOut>,
    /// Source of each failed try, with its generation and record number.
    tried: BTreeMap<String, (u64, u64)>,
}

#[derive(Clone, Default)]
struct Name {
    goal: Option<(Vec<Rc<str>>, Term)>,
    evidence: Option<Evidence>,
    /// The record that admitted it, and its text.
    admitted: Option<(u64, String)>,
    /// The record that declared this goal or evidence, and its text.
    declared: Option<(u64, String)>,
    failures: u64,
    last_failure: Option<(u64, String)>,
}

#[derive(Clone)]
struct Evidence {
    ty: Term,
    /// What establishes it: a passing run, or the signature of a key's holder.
    source: Source,
    /// Path and SHA-256 of each pinned file, as it was when declared.
    pins: Vec<(String, String)>,
    /// The files that it is about.
    about: Vec<String>,
    /// How these and the pinned ones were when it passed.
    stamp: Vec<(String, String)>,
    /// The file whose change ended the last pass.
    expired: Option<String>,
    /// How often it has expired. In the signed text, so that an old signature
    /// can't bring back an old version.
    round: u64,
    failed_runs: u64,
    last_run: Option<Json>,
}

#[derive(Clone)]
enum Source {
    Command(String),
    Key(String),
}

/// Cuts a log to its end, where errors usually are.
pub fn tail(log: &str) -> String {
    let skip = log.chars().count().saturating_sub(LOG_TAIL);
    log.chars().skip(skip).collect()
}

fn verdict(v: &str, name: &str) -> Json {
    obj([("verdict", v.into()), ("name", name.into())])
}

fn refuse(name: &str, code: &str, message: impl Into<String>, next: &str) -> Json {
    verdict("rejected", name)
        .with("code", code)
        .with("message", message.into())
        .with("next", next)
}

impl Engine {
    pub fn seq(&self) -> u64 {
        self.seq
    }

    /// What the text has to know about a name in force.
    pub fn known(&self, name: &str) -> Option<Known> {
        let levels = self.env.get(name)?.levels.len();
        Some(Known { levels, left_out: self.left_out.get(name).cloned().unwrap_or_default() })
    }

    /// The statement of a name, with braces around what is left out for it.
    fn statement(&self, name: &str, ty: &Term) -> String {
        let left_out = self.left_out.get(name).cloned().unwrap_or_default();
        syntax::show_type(ty, &vec![], &left_out, &|n| self.known(n))
    }
    /// In an explanation, where what a term says counts more than its wording.
    fn show_in(&self, t: &Term, ctx: &Context) -> String {
        syntax::show(&self.env.tidy(t), ctx, &|n| self.known(n))
    }

    pub fn command(&self, name: &str) -> Option<&str> {
        match &self.names.get(name)?.evidence.as_ref()?.source {
            Source::Command(c) => Some(c),
            Source::Key(_) => None,
        }
    }

    /// What the seal freezes: each axiom, evidence, approval and goal, as it was written.
    pub fn frozen(&self) -> Json {
        let assumed = |name: &str| self.env.get(name).is_some_and(|d| d.kind == Kind::Axiom);
        let line = |(name, n): (&String, &'_ Name)| n.declared.clone().or(n.admitted.clone().filter(|_| assumed(name)));
        let mut all: Vec<(u64, String)> = self.names.iter().filter_map(line).collect();
        all.sort();
        Json::List(all.into_iter().map(|(_, text)| text.into()).collect())
    }

    /// The text that the holder of the key signs. It says what is approved, under
    /// which policy, and for which exact files.
    pub fn request(&self, name: &str, about: &[(String, String)]) -> Result<String, Json> {
        self.request_in(name, about, 0)
    }

    /// The same for a round that is given, if it isn't over yet.
    fn request_in(&self, name: &str, about: &[(String, String)], round: u64) -> Result<String, Json> {
        let ev = self.names.get(name).and_then(|n| n.evidence.as_ref());
        let Some(ev) = ev.filter(|e| matches!(e.source, Source::Key(_))) else {
            return Err(refuse(name, "unknown-approval", "no such approval is declared", "Declare it before the seal."));
        };
        if !self.sealed {
            return Err(refuse(name, "not-sealed", "the policy can still change, so there is nothing firm to approve", "Seal it first."));
        }
        if self.env.get(name).is_some() {
            return Err(refuse(name, "already-established", "it is approved already", "Use the fact by its name."));
        }
        let mut text = format!(
            "Lunna 0 approval\npolicy: {}\nname: {name}\nstatement: {}\nround: {}\n",
            self.policy,
            self.statement(name, &ev.ty),
            ev.round.max(round),
        );
        for path in &ev.about {
            let hash = hash_of(about, path);
            if hash.is_empty() {
                return Err(subject_missing(name, path));
            }
            text += &format!("file: {hash} {path}\n");
        }
        Ok(text)
    }

    pub fn pins(&self, name: &str) -> &[(String, String)] {
        self.names.get(name).and_then(|n| n.evidence.as_ref()).map_or(&[], |e| &e.pins)
    }

    pub fn about(&self, name: &str) -> &[String] {
        self.names.get(name).and_then(|n| n.evidence.as_ref()).map_or(&[], |e| &e.about)
    }

    /// Every fact in force that a change of files can end, with those files.
    pub fn perishable(&self) -> Vec<(String, Vec<(String, String)>)> {
        let live = |n: &&Name| n.admitted.is_some();
        self.names
            .iter()
            .filter(|(_, n)| live(n))
            .filter_map(|(name, n)| Some((name.clone(), n.evidence.as_ref()?.stamp.clone())))
            .filter(|(_, stamp)| !stamp.is_empty())
            .collect()
    }

    /// Everything in force, for another checker. See `export.rs`.
    pub fn export(&self) -> Result<Vec<String>, String> {
        let mut all: Vec<_> = self.names.iter().filter_map(|(name, n)| Some((name, n.admitted.as_ref()?))).collect();
        // One record may bring several, so this goes by when the kernel took them in.
        all.sort_by_key(|(name, _)| self.env.get(name).map(|d| d.age()));
        let line = |source: &str| -> Option<String> {
            let mut p = syntax::parse(source).ok()?;
            let known = |n: &str| self.known(n);
            if let Some((eq, _)) = p.equality() {
                return export::quotient(&self.env, &p.name, eq);
            }
            if p.module.is_some() {
                return Some(format!("import {} {}", p.name, self.shelf.module_of(&p.name)?.called));
            }
            if p.keyword == "data" {
                let types = p.resolve_data(&known).ok()?;
                return export::data(&self.env, &DataDecl { levels: &p.levels, params: p.params, types: &types });
            }
            let (ty, value) = p.resolve(&known).ok()?;
            let (ty, value) = self.solve(&p, &ty, value.as_ref(), MAX_BUDGET).ok()?;
            let word = match p.keyword.as_str() {
                "shortcut" => "theorem",
                word if p.has_value => word,
                _ => "axiom",
            };
            Some(export::declaration(word, &p.name, &p.levels, &ty, value.as_ref()))
        };
        all.iter()
            .map(|(_, (record, source))| line(source).ok_or(format!("record {record} can't be exported")))
            .collect()
    }

    /// Finds what was left out, and runs the steps of proofs.
    pub fn solve(&self, p: &Parsed, ty: &Term, value: Option<&Term>, budget: u64) -> Result<(Term, Option<Term>), Failure> {
        let author = Reader { parsed: p, known: &|n| self.known(n) };
        self.env.solve_steps(&p.levels, ty, value, budget, (&author, p.next.clone()))
    }

    /// Is this exact declaration already in force? Then there is nothing to record.
    pub fn in_force(&self, source: &str) -> Option<String> {
        let name = syntax::parse(source).ok()?.name;
        let n = self.names.get(&name)?;
        let same = n.admitted.as_ref().is_some_and(|(_, s)| s == source)
            || n.declared.as_ref().is_some_and(|(_, s)| s == source);
        same.then_some(name)
    }

    /// Applies one input and returns its result. An `Err` means that the input
    /// is malformed, which only a damaged ledger can cause.
    pub fn apply(&mut self, input: &Json) -> Result<Json, String> {
        crate::kernel::forget();
        self.seq += 1;
        let need = |k: &str| input.str(k).ok_or(format!("the input has no `{k}`"));
        match need("op")? {
            "declare" => {
                let budget = input.num("budget").unwrap_or(0);
                if budget < 1 || budget as u64 > MAX_BUDGET {
                    return Err(format!("the budget must be from 1 to {MAX_BUDGET}"));
                }
                let key = if input.get("modules").is_some() { "modules" } else { "files" };
                self.declare(need("source")?, budget as u64, &hashes(input, key))
            }
            "run" => {
                let exit = input.num("exit").ok_or("the input has no `exit`")?;
                need("log_sha256")?;
                let seen = Seen {
                    pins: hashes(input, "files"),
                    before: hashes(input, "about"),
                    after: hashes(input, "about_after"),
                };
                Ok(self.run(need("name")?, need("command")?, exit, need("log_tail")?, seen))
            }
            "approve" => {
                let round = input.num("round").map_or(0, |n| n.max(0) as u64);
                self.approve(need("name")?, &hashes(input, "about"), need("signature")?, round)
            }
            "expire" => Ok(self.expire(need("name")?, &hashes(input, "about"))),
            "seal" => {
                self.sealed = true;
                self.sealed_at = self.sealed_at.or(Some(self.seq));
                Ok(obj([("verdict", "sealed".into())]))
            }
            op => Err(format!("unknown op `{op}`")),
        }
    }

    // ---- runs

    fn run(&mut self, name: &str, command: &str, exit: i64, log: &str, seen: Seen) -> Json {
        let seq = self.seq;
        let Some(ev) = self.names.get_mut(name).and_then(|n| n.evidence.as_mut()) else {
            return refuse(name, "unknown-evidence", "no such evidence is declared", "Declare it before the seal.");
        };
        if !matches!(&ev.source, Source::Command(c) if c == command) {
            return refuse(name, "wrong-command", "this is not the declared command", "Use `lunna run NAME`.");
        }
        if self.env.get(name).is_some() {
            return refuse(name, "already-established", "an earlier run passed", "Use the fact by its name.");
        }
        // Before the exit code: a changed test says nothing, passed or not.
        for (path, pinned) in &ev.pins {
            let now = hash_of(&seen.pins, path);
            if now != pinned {
                let what = if now.is_empty() { "is gone" } else { "has changed" };
                return refuse(
                    name,
                    "pinned-file-changed",
                    format!("`{path}` {what} since the policy was declared, so its result does not count"),
                    "Put the file back as it was, and fix the program instead.",
                )
                .with("file_changed", path.as_str())
                .with("expected", pinned.as_str())
                .with("found", now);
            }
        }
        for path in &ev.about {
            let (before, after) = (hash_of(&seen.before, path), hash_of(&seen.after, path));
            if before.is_empty() {
                return subject_missing(name, path);
            }
            if before != after {
                return refuse(name, "subject-changed", format!("`{path}` changed during the run, so it is unclear what was tested"), "Run it again while nothing else edits the file. If the command itself writes there, let it write elsewhere.");
            }
        }
        if exit != 0 {
            ev.failed_runs += 1;
            ev.last_run = Some(obj([("record", seq.into()), ("exit", exit.into()), ("log_tail", log.into())]));
            return verdict("run-failed", name)
                .with("code", "command-failed")
                .with("exit", exit)
                .with("failed_runs", ev.failed_runs)
                .with("next", "Read the log and fix its cause. The fact stays unavailable until a run passes.");
        }
        let failed = ev.failed_runs;
        self.establish(name, &seen.after, "attested").with("failed_runs", failed)
    }

    /// Makes a declared fact usable, for these files as they are.
    fn establish(&mut self, name: &str, about: &[(String, String)], word: &str) -> Json {
        let n = self.names.get_mut(name).unwrap();
        let ev = n.evidence.as_mut().unwrap();
        if self.env.add(name, Kind::Attested, &[], &ev.ty, None, MAX_BUDGET).is_err() {
            return refuse(name, "internal", "the declared statement no longer checks", "Report this as a bug in Lunna.");
        }
        ev.stamp = ev.about.iter().map(|p| (p.clone(), hash_of(about, p).into())).chain(ev.pins.clone()).collect();
        ev.expired = None;
        n.admitted = Some((self.seq, n.declared.clone().unwrap_or_default().1));
        self.generation += 1;
        verdict(word, name).with("statement", self.statement(name, &self.env.get(name).unwrap().ty))
    }

    /// The signature is checked here, so every replay checks it again. It may be for a later round
    /// than this ledger's: a new ledger, as in a CI job, hasn't seen the rounds before it.
    fn approve(&mut self, name: &str, about: &[(String, String)], sig: &str, round: u64) -> Result<Json, String> {
        let text = match self.request_in(name, about, round) {
            Ok(t) => t,
            Err(refusal) => return Ok(refusal),
        };
        let Some(Source::Key(key)) = self.names[name].evidence.as_ref().map(|e| &e.source) else {
            unreachable!("`request` has checked this");
        };
        if !signature::verify(key, &text, sig)? {
            return Ok(refuse(
                name,
                "bad-signature",
                "this is not the key holder's signature on the current request",
                &format!("The files, policy or round may have changed since it was signed. Make a new one with `lunna request {name}`."),
            ));
        }
        let ev = self.names.get_mut(name).and_then(|n| n.evidence.as_mut()).unwrap();
        ev.round = ev.round.max(round);
        Ok(self.establish(name, about, "approved"))
    }

    fn how_to_get(&self, name: &str) -> String {
        match self.command(name) {
            Some(_) => format!("Run `lunna run {name}`"),
            None => format!("Run `lunna request {name}`, have the key's holder sign it, and run `lunna approve {name}`"),
        }
    }

    /// Ends a pass whose subject has changed, and all that was built on it.
    fn expire(&mut self, name: &str, now: &[(String, String)]) -> Json {
        let live = self.env.get(name).is_some();
        let ev = self.names.get_mut(name).and_then(|n| n.evidence.as_mut()).filter(|_| live);
        let changed = ev.and_then(|ev| {
            let (path, _) = ev.stamp.iter().find(|(p, h)| hash_of(now, p) != h)?.clone();
            ev.stamp.clear();
            ev.last_run = None;
            ev.round += 1;
            ev.expired = Some(path.clone());
            Some(path)
        });
        let Some(path) = changed else {
            return refuse(name, "still-valid", "nothing that this evidence is about has changed", "Go on.");
        };
        let gone = self.env.revoke(name);
        for g in &gone {
            // The parts of a data type have no entry of their own.
            if let Some(n) = self.names.get_mut(&**g) {
                n.admitted = None;
                n.last_failure = Some((self.seq, "expired".into()));
            }
        }
        self.generation += 1;
        let pinned = self.pins(name).iter().any(|(p, _)| *p == path) && !self.about(name).contains(&path);
        let first = if pinned { format!("Put `{path}` back as it was. ") } else { String::new() };
        let others = gone.iter().filter(|g| &***g != name && self.names.contains_key(&***g)).map(|g| (&**g).into());
        verdict("expired", name)
            .with("message", format!("`{path}` has changed since this was established"))
            .with("file_changed", path)
            .with("taken_back", others.collect::<Vec<Json>>())
            .with("next", format!("{first}{}, and then check the proofs again.", self.how_to_get(name)))
    }

    // ---- declarations

    pub(crate) fn declare(&mut self, source: &str, budget: u64, files: &[(String, String)]) -> Result<Json, String> {
        let repeat = self.tried.get(source).filter(|(g, _)| *g == self.generation).map(|t| t.1);
        let parsed = syntax::parse(source);
        let name = match &parsed {
            Ok(p) => p.name.clone(),
            Err(_) => second_word(source),
        };
        let mut result = match parsed {
            Err(e) => self.syntax_error(&name, e),
            Ok(Parsed { module: Some(module), .. }) => self.judge_import(&name, &module, source, files)?,
            Ok(mut p) => self.judge(&mut p, source, budget, files).unwrap_or_else(|failure| failure),
        };
        let v = result.str("verdict").unwrap_or("").to_string();
        if matches!(v.as_str(), "admitted" | "declared") {
            self.generation += 1;
            return Ok(result);
        }
        if let Some(first) = repeat {
            result = result.with("repeat_of", first);
        } else if !matches!(result.str("code"), Some("pinned-file-missing" | "module-missing")) {
            self.tried.insert(source.into(), (self.generation, self.seq));
        }
        if !name.is_empty() {
            let n = self.names.entry(name).or_default();
            n.failures += 1;
            n.last_failure = Some((self.seq, result.str("code").unwrap_or(&v).into()));
        }
        Ok(result)
    }

    /// The record that brought this name, if it is in force.
    pub(crate) fn admitted_at(&self, name: &str) -> Option<u64> {
        let first = self.first.get(name).map_or(name, String::as_str);
        Some(self.names.get(first)?.admitted.as_ref()?.0)
    }

    /// Something in force has this name, or something declared.
    pub(crate) fn is_taken(&self, name: &str) -> bool {
        let own = |n: &Name| n.admitted.is_some() || n.declared.is_some();
        self.names.get(name).is_some_and(own) || self.env.get(name).is_some() && !self.shelf.fates.contains_key(name)
    }

    fn judge_import(&mut self, name: &str, module: &str, source: &str, modules: &[(String, String)]) -> Result<Json, String> {
        if let Some((missing, _)) = modules.iter().find(|(_, hash)| hash.is_empty()) {
            return Ok(refuse(name, "module-missing", format!("there is no module `{missing}`"), "Check its name, and say where the library is, with `--library FOLDERS` or in the variable LUNNA_LIBRARY."));
        }
        if self.is_taken(name) {
            return Ok(refuse(name, "name-taken", format!("`{name}` is already declared"), "Choose another name. Records are never replaced."));
        }
        let obstacle = match self.import(name, modules)? {
            Ok(Imported { new, steps }) => {
                self.names.entry(name.into()).or_default().admitted = Some((self.seq, source.into()));
                let d = self.env.get(name).unwrap();
                return Ok(verdict("admitted", name)
                    .with("kind", "import")
                    .with("statement", self.statement(name, &d.ty))
                    .with("checked", new as u64)
                    .with("steps", steps)
                    .with("rests_on", self.rests_on(name)));
            }
            Err(obstacle) => obstacle,
        };
        Ok(match obstacle {
            Obstacle::Unknown(n) if *n == *name => refuse(name, "unknown-name", format!("neither `{module}` nor what it imports has a `{name}`"), "Look for it with `lunna find MODULE WORD...`."),
            Obstacle::Unknown(n) => refuse(name, "unknown-name", format!("it needs `{n}`, which is in none of the modules"), "The files don't belong together. Take all of them from one version of the library."),
            Obstacle::Unsafe(n) => refuse(name, "unsafe", format!("`{n}` is marked as unsafe in the library: it may break the rules of the logic"), "Use another fact."),
            Obstacle::Sealed => refuse(name, "sealed", "the policy is sealed, so no new axiom can be added", "Find a fact that rests on less, or ask the policy's owner."),
            Obstacle::Taken(n) => refuse(name, "name-taken", format!("it needs the library's `{n}`, and this ledger has a `{n}` of its own"), "Import first and declare after that, or give your own another name."),
            Obstacle::Axioms(all) => {
                let lines: Vec<Json> = all.iter().map(|(a, m)| format!("import {a} from {m}").into()).collect();
                let next = if self.sealed { "Find a fact that rests on less, or ask the policy's owner." } else { "If you want to take them on trust, say so: put these lines first." };
                refuse(name, "axiom-needed", "it rests on axioms that this ledger has not taken on", next).with("axioms", lines)
            }
            Obstacle::Refused(n, code) => refuse(name, code, format!("the kernel refuses `{n}`, which is part of it"), "Use another fact."),
        })
    }

    fn judge(
        &mut self,
        p: &mut Parsed,
        source: &str,
        budget: u64,
        files: &[(String, String)],
    ) -> Result<Json, Json> {
        let name = &*p.name.clone();
        let entry = self.names.get(name);
        let proof = p.has_value;
        // These assume nothing, so they are as harmless as a definition.
        let brings = matches!(p.keyword.as_str(), "data" | "quotient");
        if self.sealed && !proof && !brings {
            return Err(refuse(
                name,
                "sealed",
                format!("the policy is sealed, so no new {} can be added", p.keyword),
                "Prove it with `theorem` or `def` from what is there, or ask the policy's owner.",
            ));
        }
        let goal = entry.and_then(|n| n.goal.clone());
        let taken = |name: &str| {
            self.env.get(name).is_some()
                || self.names.get(name).is_some_and(|n| n.admitted.is_some() || n.declared.is_some())
        };
        if brings {
            self.first.extend(p.others().map(|t| (t.to_string(), name.to_string())));
            let all = self.env.names().chain(self.names.keys().map(|n| n.as_str()));
            if let Some(part) = all.filter(|n| p.brings(n) && taken(n)).min() {
                return Err(refuse(name, "name-taken", format!("`{part}` is already declared"), "Choose another name. Records are never replaced."));
            }
        } else if taken(name) && !(proof && goal.is_some() && entry.unwrap().admitted.is_none()) {
            return Err(refuse(name, "name-taken", format!("`{name}` is already declared"), "Choose another name. Records are never replaced."));
        }

        if brings {
            let added = if let Some((eq, pos)) = p.equality() {
                if self.known(eq).is_none() {
                    return Err(self.syntax_error(name, SyntaxError::unknown(eq, pos)));
                }
                self.env.add_quotient(name, eq, budget)
            } else {
                let types = p.resolve_data(&|n| self.known(n)).map_err(|e| self.syntax_error(name, e))?;
                self.env.add_data(&DataDecl { levels: &p.levels, params: p.params, types: &types }, budget)
            };
            let Added { steps, names } = added.map_err(|f| self.report(p, f, budget))?;
            let seq = self.seq;
            self.names.entry(name.into()).or_default().admitted = Some((seq, source.into()));
            self.left_out.extend(p.brings_left_out());
            let show = |n: &str| self.statement(n, &self.env.get(n).unwrap().ty);
            let part = |n: &Rc<str>| -> Json {
                let levels = &self.env.get(n).unwrap().levels;
                let levels = if levels.is_empty() { String::new() } else { format!(" {{{}}}", levels.join(", ")) };
                format!("{n}{levels} : {}", show(n)).into()
            };
            return Ok(verdict("admitted", name)
                .with("kind", p.keyword.as_str())
                .with("statement", show(name))
                .with("gives", names[1..].iter().map(part).collect::<Vec<Json>>())
                .with("steps", steps)
                .with("rests_on", self.rests_on(name)));
        }
        let (ty, value) = p.resolve(&|n| self.known(n)).map_err(|e| self.syntax_error(name, e))?;
        let p = &*p;
        let fail = |f| self.report(p, f, budget);
        let levels = &p.levels;
        // Its result is only a proposal. All that follows checks it.
        let (ty, value) = self.solve(p, &ty, value.as_ref(), budget).map_err(fail)?;

        if let Some((goal_levels, goal)) = &goal {
            if goal_levels != levels {
                let named = |l: &[Rc<str>]| if l.is_empty() { "no levels".into() } else { format!("the levels {{{}}}", l.join(", ")) };
                return Err(refuse(name, "goal-changed", format!("the goal has {}, and this has {}", named(goal_levels), named(levels)), "Copy the goal's levels and statement."));
            }
            self.env.check_same(levels, &ty, goal, budget).map_err(fail)?;
        }
        // The policy must outlive any single run, so it can't be built on one.
        if !proof && self.env.uses_evidence(&ty) {
            return Err(refuse(name, "policy-rests-on-evidence", "an axiom, evidence or goal can't mention a fact that may expire", "State it for any proof instead: (t : Tested b) -> ..."));
        }
        let mut pins = vec![];
        for path in &p.files {
            match files.iter().find(|(f, h)| f == path && !h.is_empty()) {
                Some(pin) => pins.push(pin.clone()),
                None => {
                    return Err(refuse(name, "pinned-file-missing", format!("`{path}` can't be read, so it can't be pinned"), "Check the path. It counts from the ledger's folder."));
                }
            }
        }
        let left_out = p.brings_left_out();
        let shown = syntax::show_type(&ty, &vec![], &left_out[0].1, &|n| self.known(n));
        let kind = match p.keyword.as_str() {
            "axiom" => Kind::Axiom,
            "def" => Kind::Def,
            "theorem" | "shortcut" => Kind::Theorem,
            // Goals and evidence state something without making it usable yet.
            _ => {
                let by = match (&p.command, &p.key) {
                    (Some(c), _) => Some(Source::Command(c.clone())),
                    (_, Some(k)) => Some(Source::Key(k.clone())),
                    _ => None,
                };
                let prop_only = by.is_some();
                self.env.check_statement(levels, &ty, prop_only, budget).map_err(fail)?;
                let n = self.names.entry(name.into()).or_default();
                n.declared = Some((self.seq, source.into()));
                self.left_out.extend(left_out);
                match by {
                    Some(source) => {
                        n.evidence =
                            Some(Evidence {
                                ty,
                                source,
                                pins,
                                about: p.about.clone(),
                                stamp: vec![],
                                expired: None,
                                round: 0,
                                failed_runs: 0,
                                last_run: None,
                            })
                    }
                    None => n.goal = Some((levels.clone(), ty)),
                }
                return Ok(verdict("declared", name).with("kind", p.keyword.as_str()).with("statement", shown));
            }
        };
        let steps = match &value {
            Some(proof) if p.keyword == "shortcut" => self.env.add_shortcut(name, levels, &ty, proof, budget),
            _ => self.env.add(name, kind, levels, &ty, value.as_ref(), budget),
        };
        let steps = steps.map_err(|f| self.report(p, f, budget))?;
        let seq = self.seq;
        self.names.entry(name.into()).or_default().admitted = Some((seq, source.into()));
        self.left_out.extend(left_out);
        let mut result = verdict("admitted", name).with("kind", p.keyword.as_str()).with("statement", shown);
        if let Some(op) = self.env.get(name).and_then(|d| d.fast()) {
            result = result.with("computes_as", op);
        }
        if let Some(of) = self.env.get(name).and_then(|d| d.shortcut_for()) {
            let way = self.env.get(of).and_then(|d| d.fast()).map_or_else(|| self.right_side(&ty), String::from);
            result = result.with("from_now_on", obj([("name", of.into()), ("computes_as", way.into())]));
        }
        Ok(result
            .with("closes_goal", goal.is_some())
            .with("steps", steps)
            .with("rests_on", self.rests_on(name)))
    }

    /// b, for the statement `(x : A) -> Eq a b`.
    fn right_side(&self, statement: &Term) -> String {
        let (mut t, mut ctx) = (statement, vec![]);
        while let Node::Pi(x, a, b) = t.node() {
            ctx.push(Local { name: x.clone(), ty: a.clone(), value: None });
            t = b;
        }
        let Node::App(_, right) = t.node() else { return String::new() };
        syntax::show(right, &ctx, &|n| self.known(n))
    }

    /// What a declaration takes on trust. An attested fact names its record.
    fn rests_on(&self, name: &str) -> Json {
        let (mut assumed, mut attested) = (vec![], vec![]);
        for a in self.env.get(name).iter().flat_map(|d| &d.assumptions) {
            if self.env.get(a).is_some_and(|d| d.kind == Kind::Attested) {
                let record = self.names[&**a].admitted.as_ref().unwrap().0;
                let mut j = obj([("name", (&**a).into()), ("record", record.into())]);
                if self.command(a).is_none() {
                    j = j.with("signed", true);
                }
                attested.push(j);
            } else {
                assumed.push((&**a).into());
            }
        }
        obj([("axioms", assumed.into()), ("evidence", attested.into())])
    }

    /// A missing name often has a cause elsewhere. Points at it, so that a
    /// failure downstream isn't treated as a new problem.
    fn syntax_error(&self, name: &str, e: SyntaxError) -> Json {
        let at = |j: Json| j.with("line", e.pos.0 as u64).with("column", e.pos.1 as u64);
        let Some(missing) = &e.name else {
            return at(refuse(name, e.code, e.message, "Fix the text at this position. The other declarations were still checked."));
        };
        if missing == name {
            return at(refuse(name, "self-reference", format!("`{name}` is what is being declared, so it can't be used here"), "Build it from other declarations. Only the constructors of a data type may use the type itself. To recurse over data, use its recursor, such as `Nat.rec`."));
        }
        // A part such as `Nat.succ` is missing because of `Nat`, and a type that
        // came by `with` because of the first one.
        let mut missing = missing.as_str();
        if !self.names.contains_key(missing) {
            let whole = if self.first.contains_key(missing) { missing } else { missing.rsplit_once('.').map_or(missing, |(w, _)| w) };
            let cause = self.first.get(whole).filter(|_| !self.names.contains_key(whole)).map_or(whole, |f| f);
            if self.names.contains_key(cause) && self.env.get(cause).is_none() {
                missing = cause;
            }
        }
        let Some(n) = self.names.get(missing) else {
            let next = match syntax::elsewhere(missing) {
                Some(step) => format!("If this is meant as a step of a proof: here, that is `{step}`."),
                None => "Check the spelling, declare it earlier in the file, or import it. `lunna find MODULE WORD...` looks for it in a library.".into(),
            };
            return at(refuse(name, "unknown-name", e.message, &next));
        };
        if let Some(ev) = &n.evidence {
            let how = format!("{}.", self.how_to_get(missing));
            let Source::Command(command) = &ev.source else {
                let why = match &ev.expired {
                    Some(f) => format!("`{missing}` needs a new signature, since `{f}` has changed"),
                    None => format!("`{missing}` needs its key holder's signature first"),
                };
                return at(refuse(name, "approval-missing", why, &how));
            };
            return at(refuse(
                name,
                "evidence-missing",
                match &ev.expired {
                    Some(f) => format!("`{missing}` needs a new passing run, since `{f}` has changed"),
                    None => format!("`{missing}` needs a passing run of its command first"),
                },
                &how,
            ))
            .with("command", command.as_str())
            .with("last_run", ev.last_run.clone().unwrap_or(Json::Null));
        }
        if let Some((record, code)) = &n.last_failure {
            return at(refuse(
                name,
                "blocked",
                format!("`{missing}` was not admitted"),
                &format!("Fix `{missing}` first. This declaration was not judged."),
            ))
            .with("root", missing)
            .with("root_code", code.as_str())
            .with("root_record", *record);
        }
        at(refuse(name, "goal-open", format!("`{missing}` is a goal with no proof yet"), &format!("Prove `{missing}` first.")))
    }

    // ---- overview

    /// Everything an agent needs to go on, without reading the history.
    pub fn status(&self) -> Json {
        let (mut goals, mut evidence, mut failing) = (vec![], vec![], vec![]);
        let mut done = self.sealed;
        for (name, n) in &self.names {
            let failure = |j: Json| match &n.last_failure {
                Some((r, c)) => j.with("failures", n.failures).with("last_code", c.as_str()).with("last_record", *r),
                None => j.with("failures", 0u64),
            };
            if let Some((_, goal)) = &n.goal {
                let closed = n.admitted.is_some();
                done &= closed;
                let mut j = obj([
                    ("name", name.as_str().into()),
                    ("statement", self.statement(name, goal).into()),
                    ("closed", closed.into()),
                ]);
                if closed {
                    j = j.with("rests_on", self.rests_on(name));
                }
                goals.push(failure(j));
            } else if let Some(ev) = &n.evidence {
                let (kind, source) = match &ev.source {
                    Source::Command(c) => ("command", c),
                    Source::Key(k) => ("signed_by", k),
                };
                evidence.push(obj([
                    ("name", name.as_str().into()),
                    ("statement", self.statement(name, &ev.ty).into()),
                    (kind, source.as_str().into()),
                    ("pins", ev.pins.iter().map(|(p, _)| p.as_str().into()).collect::<Vec<Json>>().into()),
                    ("about", ev.about.iter().map(|p| p.as_str().into()).collect::<Vec<Json>>().into()),
                    ("passed", n.admitted.is_some().into()),
                    ("failed_runs", ev.failed_runs.into()),
                ]));
            } else if n.admitted.is_none() {
                failing.push(failure(obj([("name", name.as_str().into())])));
            }
        }
        done &= !goals.is_empty();
        obj([
            ("done", done.into()),
            ("sealed", self.sealed.into()),
            ("records", self.seq.into()),
            ("goals", goals.into()),
            ("evidence", evidence.into()),
            ("failing", failing.into()),
        ])
    }
}

/// The files of an input, as path and SHA-256. An unreadable file has no hash.
fn hashes(input: &Json, key: &str) -> Vec<(String, String)> {
    let Some(Json::List(l)) = input.get(key) else { return vec![] };
    l.iter()
        .map(|f| (f.str("path").unwrap_or("").into(), f.str("sha256").unwrap_or("").into()))
        .collect()
}

fn subject_missing(name: &str, path: &str) -> Json {
    refuse(name, "subject-missing", format!("`{path}` can't be read, and this is about it"), "Check the path. It counts from the ledger's folder. A folder may hold only files, folders and links.")
}

fn hash_of<'a>(files: &'a [(String, String)], path: &str) -> &'a str {
    files.iter().find(|(p, _)| p == path).map_or("", |(_, h)| h)
}

/// The files around a run, as path and SHA-256.
struct Seen {
    pins: Vec<(String, String)>,
    before: Vec<(String, String)>,
    after: Vec<(String, String)>,
}

fn second_word(source: &str) -> String {
    let w = source.split_whitespace().nth(1).unwrap_or("");
    let name: String = w.chars().take_while(|c| c.is_alphanumeric() || "_'.".contains(*c)).collect();
    // Never blame a syntax error on a keyword.
    if syntax::KEYWORDS.contains(&name.as_str()) { String::new() } else { name }
}

// ------------------------------------------------------ kernel failures

impl Engine {
    fn report(&self, p: &Parsed, failure: Failure, budget: u64) -> Json {
        let name = p.name.as_str();
        match failure {
            Failure::Limit => verdict("limit", name)
                .with("code", "budget-spent")
                .with("budget", budget)
                .with("message", "the check ran out of steps, which says nothing about whether the text is right")
                .with("next", "Split it into smaller theorems, whose proofs stay closed. If this used a small --budget, raise it."),
            Failure::Incomplete(goals) => {
                let any = |gap: Gap| goals.iter().any(|g| g.gap == gap);
                let next = if any(Gap::Open) || any(Gap::NotFound) || any(Gap::Spent) {
                    "Each goal needs a proof from what it has under `have`. Go to it with `| NAME` at the end of the steps, and go on from there. Where `auto` found nothing, that says nothing about whether the goal holds: split a variable, rewrite with an equation, or name facts that help, as in `auto f g`. The steps from `skipped` on were not run, since no other goal was left for them."
                } else if any(Gap::LeftOut) {
                    "The rest doesn't say what `left_out` is. Write it: the type of a variable as in `fun (x : A) => ...`, and an argument after `@`, which lets you write all arguments of a name, as in `@f A x`. A `_` there is worked out."
                } else {
                    "Replace each hole by a term of the wanted type."
                };
                let mut all: Vec<Json> = vec![];
                let more = goals.len().saturating_sub(SHOWN_GOALS);
                for g in goals.into_iter().take(SHOWN_GOALS) {
                    let kind = match g.gap {
                        Gap::Hole => "hole",
                        Gap::LeftOut => "left_out",
                        _ => "goal",
                    };
                    let mut j = obj([
                        (kind, (&*g.name).into()),
                        ("wanted", self.show_in(&g.ty, &g.context).into()),
                        ("have", self.context(&g.context)),
                    ]);
                    match g.gap {
                        Gap::NotFound => j = j.with("auto", "found nothing"),
                        Gap::Spent => j = j.with("auto", "ran out of steps"),
                        _ => {}
                    }
                    let mut j = place(j, &g.path, p);
                    if let Some(step) = &g.skipped {
                        j = j.with("skipped", place(obj([]), &vec![*step], p));
                    }
                    // What was worked out may repeat a hole.
                    if !all.contains(&j) {
                        all.push(j);
                    }
                }
                let j = verdict("incomplete", name).with("goals", all);
                let j = if more > 0 { j.with("more_goals", more as u64) } else { j };
                j.with("next", next)
            }
            Failure::Rejected(r) => {
                let (message, next) = explain(r.code);
                let mut j = refuse(name, r.code, message, next);
                if let Some(t) = &r.expected {
                    j = j.with("expected", self.show_in(t, &r.context));
                }
                if let Some(t) = &r.found {
                    j = j.with("found", self.show_in(t, &r.context));
                }
                if let Some((want, got)) = &r.inside {
                    j = j
                        .with("differs_at", obj([
                            ("expected", self.show_in(want, &r.context).into()),
                            ("found", self.show_in(got, &r.context).into()),
                        ]));
                }
                if !r.open.is_empty() {
                    j = j.with("open_goals", r.open.iter().map(|g| (&**g).into()).collect::<Vec<Json>>());
                }
                place(j.with("have", self.context(&r.context)), &r.path, p)
            }
            Failure::Unreadable => match p.unread.take() {
                Some(e) => self.syntax_error(name, e),
                None => refuse(name, "internal", "a step can't be read", "Report this as a bug in Lunna."),
            },
        }
    }

    fn context(&self, ctx: &Context) -> Json {
        let names = syntax::context_names(ctx);
        let row = |i: usize| -> Json {
            let outer = ctx[..i].to_vec();
            let value = ctx[i].value.as_ref().map_or(String::new(), |v| format!(" := {}", self.show_in(v, &outer)));
            format!("{} : {}{value}", names[i], self.show_in(&ctx[i].ty, &outer)).into()
        };
        Json::List((0..ctx.len()).map(row).collect())
    }
}

fn place(j: Json, path: &Path, p: &Parsed) -> Json {
    match p.position(path) {
        Some((line, column)) => j.with("line", line as u64).with("column", column as u64),
        None => j,
    }
}

fn explain(code: &str) -> (&'static str, &'static str) {
    match code {
        "type-mismatch" => (
            "this term has another type than its place needs",
            "Compare `expected` with `found`; `differs_at`, if present, is the computed part that is off. If a step is missing, put a hole such as ?gap here to see its goal.",
        ),
        "not-a-function" => ("this is applied to an argument, but its type is not a function type", "Remove an argument, or check the parentheses."),
        "not-a-type" => ("a type is needed here", "Use a term whose own type is Prop or Type."),
        "not-a-proposition" => ("a theorem or evidence must state a Prop", "Use `def` for data, or state a Prop."),
        "hole-without-type" => ("nothing says what type this hole has", "Put the hole where a type is expected, such as an argument."),
        "goal-changed" => ("this does not state what the goal states", "Copy the goal's statement, shown in `expected`."),
        "nothing-to-take" => ("this goal has no input to take", "`expected` is the goal. Take only as many names as it has inputs, such as x in `(x : A) -> B`."),
        "nothing-to-split" => ("only a value of a data type can be split", "`found` is the type of this one. Split a variable or a proof whose type was declared with `data`."),
        "cannot-split" => ("the goal makes no sense for all forms that this value can have", "Its type has a fixed index that the goal depends on. Use the recursor, such as `Nat.rec`, and write its motive."),
        "not-an-equation" => ("rewriting needs a proof of an equation", "`found` is what this proves. An equation is a statement `Eq a b`."),
        "nothing-to-rewrite" => ("the goal holds nothing like `found`", "`expected` is the goal. `rewrite <- h` goes from right to left. If the two sides only compute to the same, state the form that you need with `have`."),
        "cannot-rewrite" => ("after this rewriting the goal would make no sense, since the type of something in it depends on what is replaced", "Rewrite before such a value comes in, or use `Eq.rec` and write its motive."),
        "no-such-goal" => ("no goal of this name is open", "`open_goals` has the names. A goal is named after the constructor or the input that it is for."),
        "nothing-left" => ("no goal is left, so there is nothing for this step to do", "Remove this step and what comes after it. If it is for a `_` in an earlier step, write `?name` there, since only that becomes a goal."),
        "not-a-shortcut" => ("this is no way to compute", "State `Eq (f x y) b` for all numbers x and y, where `def` declares f, and b is a number or a value such as yes or no. For division, use the statement in the manual. Anything else that is true can be a `theorem`."),
        "shortcut-on-trust" => ("this rests on an axiom or on evidence, and the kernel only computes with what is proved", "Prove it without them, or declare it as a `theorem`."),
        "shortcut-too-slow" => ("with this shortcut, small numbers already take too many steps", "It may lead back to where it starts, as `Eq (f x y) (f y x)` does. The right side has to be quicker to compute than the left one."),
        "already-fast" => ("the kernel computes this function at once already", "Leave the shortcut out, or declare it as a `theorem`."),
        "goes-in-circles" => ("this would prove the goal by itself", "Give another proof."),
        "level-unknown" => ("a universe level is left out here, and nothing says what it is", "Write it, such as `Type 0` or `name {1}`."),
        "unknown-level" => ("this universe level is not declared", "Name it after the declaration's own name, as in `def id {u}`."),
        "no-numbers" => ("numbers need a `Nat` with exactly the constructors `zero : Nat` and `succ : Nat -> Nat`, in this order", "Declare it like that, or count with your own constructors."),
        "no-texts" => (
            "a text in quotes needs `Char`, `String`, `List` and `Nat` of a fixed shape",
            "Declare `data Nat : Type` with `| zero : Nat` and `| succ : Nat -> Nat`, `data List {u} (A : Type u) : Type u` with `| nil : List A` and `| cons : A -> List A -> List A`, `data Char : Type` with `| ofNat : Nat -> Char`, and `data String : Type` with `| ofList : List Char -> String`.",
        ),
        "not-an-equality" => (
            "a quotient is made with an equality, and this is none",
            "Declare `data Eq {u} (A : Sort u) (a : A) : A -> Prop` with the one constructor `| refl : Eq A a a`, and use that.",
        ),
        "not-a-data-type" => ("a data type must end in a universe", "End its type in Type, Prop or `Type u`."),
        "not-a-record" => ("only a record has numbered parts: a data type with one constructor and no indices", "Use the recursor `T.rec`, or take the parts of another value."),
        "wrong-record" => ("this value is not of the type whose part is asked for", "`found` is its type. Write `T.1 p`, where T is the name of p's type."),
        "no-such-part" => ("this record has fewer parts", "Parts are counted from 1, in the order of the constructor's fields after the parameters."),
        "hidden-part" => ("a proof doesn't give out data, such as the witness of an `Exists`", "Prove a statement from it with the recursor, or use a data type in `Type` that keeps the value."),
        "wrong-result" => ("a constructor must build the type itself, with the parameters as declared", "End it in the type shown in `expected`, followed by its indices if it has any. Write this out, since a constructor's type is not computed."),
        "not-positive" => ("this type is used where it could take itself as an input, which would allow proofs of anything", "The type may only stand at the end of a field, or in the parameters of another data type there: `A -> T` and `List T` are fine, `T -> A` is not. Write `List T` out, since it isn't computed."),
        "held-by-variable" => ("another data type holds this one, and is given one of the constructor's own fields", "Only the parameters may be used there: with a field n, `Vec T n` is fine if n is an index, and not if it is a parameter."),
        "universe-mismatch" => ("types that are declared together, or that hold each other, must be in the same universe", "Compare `expected` with `found`, and raise the smaller one."),
        "universe-too-small" => ("this field is too big for the universe of its data type", "Raise the universe of the data type to the one shown in `found`."),
        _ => ("the kernel refused this", "Report this as a bug in Lunna."),
    }
}
