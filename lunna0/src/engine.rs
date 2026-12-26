//! The state that a ledger describes. `apply` is a pure function of the state
//! and one input: it reads no clock, file or process. That is what lets anyone
//! replay a history and get the same verdicts, failures included.
use crate::json::{Json, obj};
use crate::kernel::{Context, Env, Failure, Kind, Path, Term};
use crate::syntax::{self, Parsed, SyntaxError};
use std::collections::BTreeMap;

pub const DEFAULT_BUDGET: u64 = 1_000_000;
/// The stack is sized for this many nested steps. See `main.rs`.
pub const MAX_BUDGET: u64 = 1_000_000;
const LOG_TAIL: usize = 4_000;

#[derive(Default)]
pub struct Engine {
    env: Env,
    sealed: bool,
    /// Goes up when something is admitted: a retry can then end differently.
    generation: u64,
    seq: u64,
    names: BTreeMap<String, Name>,
    /// Source of each failed try, with its generation and record number.
    tried: BTreeMap<String, (u64, u64)>,
}

#[derive(Default)]
struct Name {
    goal: Option<Term>,
    evidence: Option<Evidence>,
    /// The record that admitted it, and its text.
    admitted: Option<(u64, String)>,
    /// The text of the goal or evidence declaration.
    declared: Option<String>,
    failures: u64,
    last_failure: Option<(u64, String)>,
}

struct Evidence {
    ty: Term,
    command: String,
    /// Path and SHA-256 of each pinned file, as it was when declared.
    pins: Vec<(String, String)>,
    /// The files that it is about, and how they were when it passed.
    about: Vec<String>,
    stamp: Vec<(String, String)>,
    /// The file whose change ended the last pass.
    expired: Option<String>,
    failed_runs: u64,
    last_run: Option<Json>,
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

    pub fn command(&self, name: &str) -> Option<&str> {
        Some(&self.names.get(name)?.evidence.as_ref()?.command)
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

    /// Is this exact declaration already in force? Then there is nothing to record.
    pub fn in_force(&self, source: &str) -> Option<String> {
        let name = syntax::parse(source).ok()?.name;
        let n = self.names.get(&name)?;
        let same = n.admitted.as_ref().is_some_and(|(_, s)| s == source)
            || n.declared.as_deref() == Some(source);
        same.then_some(name)
    }

    /// Applies one input and returns its result. An `Err` means that the input
    /// is malformed, which only a damaged ledger can cause.
    pub fn apply(&mut self, input: &Json) -> Result<Json, String> {
        self.seq += 1;
        let need = |k: &str| input.str(k).ok_or(format!("the input has no `{k}`"));
        match need("op")? {
            "declare" => {
                let budget = input.num("budget").unwrap_or(0);
                if budget < 1 || budget as u64 > MAX_BUDGET {
                    return Err(format!("the budget must be from 1 to {MAX_BUDGET}"));
                }
                Ok(self.declare(need("source")?, budget as u64, &hashes(input, "files")))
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
            "expire" => Ok(self.expire(need("name")?, &hashes(input, "about"))),
            "seal" => {
                self.sealed = true;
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
        if ev.command != command {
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
                return refuse(name, "subject-missing", format!("`{path}` can't be read, and this evidence is about it"), "Check the path. It counts from the ledger's folder.");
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
        let ty = ev.ty.clone();
        let failed = ev.failed_runs;
        ev.stamp = ev.about.iter().map(|p| (p.clone(), hash_of(&seen.after, p).into())).collect();
        ev.expired = None;
        if self.env.add(name, Kind::Attested, &ty, None, MAX_BUDGET).is_err() {
            return refuse(name, "internal", "the declared statement no longer checks", "Report this as a bug in Lunna.");
        }
        self.generation += 1;
        let n = self.names.get_mut(name).unwrap();
        n.admitted = Some((seq, n.declared.clone().unwrap_or_default()));
        verdict("attested", name)
            .with("statement", syntax::show(&ty, &vec![]))
            .with("failed_runs", failed)
    }

    /// Ends a pass whose subject has changed, and all that was built on it.
    fn expire(&mut self, name: &str, now: &[(String, String)]) -> Json {
        let live = self.env.get(name).is_some();
        let ev = self.names.get_mut(name).and_then(|n| n.evidence.as_mut()).filter(|_| live);
        let changed = ev.and_then(|ev| {
            let (path, _) = ev.stamp.iter().find(|(p, h)| hash_of(now, p) != h)?.clone();
            ev.stamp.clear();
            ev.last_run = None;
            ev.expired = Some(path.clone());
            Some(path)
        });
        let Some(path) = changed else {
            return refuse(name, "still-valid", "nothing that this evidence is about has changed", "Go on.");
        };
        let gone = self.env.revoke(name);
        for g in &gone {
            let n = self.names.get_mut(&**g).unwrap();
            n.admitted = None;
            n.last_failure = Some((self.seq, "expired".into()));
        }
        self.generation += 1;
        let others = gone.iter().filter(|g| &***g != name).map(|g| (&**g).into());
        verdict("expired", name)
            .with("message", format!("`{path}` has changed since this passed"))
            .with("file_changed", path)
            .with("taken_back", others.collect::<Vec<Json>>())
            .with("next", format!("Run `lunna run {name}`, and then check the proofs again."))
    }

    // ---- declarations

    fn declare(&mut self, source: &str, budget: u64, files: &[(String, String)]) -> Json {
        let repeat = self.tried.get(source).filter(|(g, _)| *g == self.generation).map(|t| t.1);
        let parsed = syntax::parse(source);
        let name = match &parsed {
            Ok(p) => p.name.clone(),
            Err(_) => second_word(source),
        };
        let mut result = match parsed {
            Err(e) => self.syntax_error(&name, e),
            Ok(p) => self.judge(&p, source, budget, files).unwrap_or_else(|failure| failure),
        };
        let v = result.str("verdict").unwrap_or("").to_string();
        if matches!(v.as_str(), "admitted" | "declared") {
            self.generation += 1;
            return result;
        }
        if let Some(first) = repeat {
            result = result.with("repeat_of", first);
        } else if result.str("code") != Some("pinned-file-missing") {
            self.tried.insert(source.into(), (self.generation, self.seq));
        }
        if !name.is_empty() {
            let n = self.names.entry(name).or_default();
            n.failures += 1;
            n.last_failure = Some((self.seq, result.str("code").unwrap_or(&v).into()));
        }
        result
    }

    fn judge(
        &mut self,
        p: &Parsed,
        source: &str,
        budget: u64,
        files: &[(String, String)],
    ) -> Result<Json, Json> {
        let name = p.name.as_str();
        let entry = self.names.get(name);
        let proof = p.has_value;
        if self.sealed && !proof {
            return Err(refuse(
                name,
                "sealed",
                format!("the policy is sealed, so no new {} can be added", p.keyword),
                "Prove it with `theorem` or `def` from what is there, or ask the policy's owner.",
            ));
        }
        let goal = entry.and_then(|n| n.goal.clone());
        let taken = entry.is_some_and(|n| n.admitted.is_some() || n.declared.is_some());
        if taken && !(proof && goal.is_some() && entry.unwrap().admitted.is_none()) {
            return Err(refuse(name, "name-taken", format!("`{name}` is already declared"), "Choose another name. Records are never replaced."));
        }

        let known = |n: &str| self.env.get(n).is_some();
        let (ty, value) = p.resolve(&known).map_err(|e| self.syntax_error(name, e))?;
        let fail = |f| report(p, f, budget);

        if let Some(goal) = &goal {
            self.env.check_same(&ty, goal, budget).map_err(fail)?;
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
        let shown = syntax::show(&ty, &vec![]);
        let kind = match p.keyword.as_str() {
            "axiom" => Kind::Axiom,
            "def" => Kind::Def,
            "theorem" => Kind::Theorem,
            // Goals and evidence state something without making it usable yet.
            _ => {
                let prop_only = p.command.is_some();
                self.env.check_statement(&ty, prop_only, budget).map_err(fail)?;
                let n = self.names.entry(name.into()).or_default();
                n.declared = Some(source.into());
                match &p.command {
                    Some(c) => {
                        n.evidence =
                            Some(Evidence {
                                ty,
                                command: c.clone(),
                                pins,
                                about: p.about.clone(),
                                stamp: vec![],
                                expired: None,
                                failed_runs: 0,
                                last_run: None,
                            })
                    }
                    None => n.goal = Some(ty),
                }
                return Ok(verdict("declared", name).with("kind", p.keyword.as_str()).with("statement", shown));
            }
        };
        let steps = self.env.add(name, kind, &ty, value.as_ref(), budget).map_err(fail)?;
        let seq = self.seq;
        self.names.entry(name.into()).or_default().admitted = Some((seq, source.into()));
        Ok(verdict("admitted", name)
            .with("kind", p.keyword.as_str())
            .with("statement", shown)
            .with("closes_goal", goal.is_some())
            .with("steps", steps)
            .with("rests_on", self.rests_on(name)))
    }

    /// What a declaration takes on trust. An attested fact names its record.
    fn rests_on(&self, name: &str) -> Json {
        let (mut assumed, mut attested) = (vec![], vec![]);
        for a in self.env.get(name).iter().flat_map(|d| &d.assumptions) {
            if self.env.get(a).is_some_and(|d| d.kind == Kind::Attested) {
                let record = self.names[&**a].admitted.as_ref().unwrap().0;
                attested.push(obj([("name", (&**a).into()), ("record", record.into())]));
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
            return at(refuse(name, "self-reference", format!("`{name}` can't be used in its own proof"), "Build it from other declarations. Lunna 0 has no recursion."));
        }
        let Some(n) = self.names.get(missing) else {
            return at(refuse(name, "unknown-name", e.message, "Check the spelling, or declare it earlier in the file."));
        };
        if let Some(ev) = &n.evidence {
            return at(refuse(
                name,
                "evidence-missing",
                match &ev.expired {
                    Some(f) => format!("`{missing}` needs a new passing run, since `{f}` has changed"),
                    None => format!("`{missing}` needs a passing run of its command first"),
                },
                &format!("Run `lunna run {missing}`."),
            ))
            .with("command", ev.command.as_str())
            .with("last_run", ev.last_run.clone().unwrap_or(Json::Null));
        }
        if let Some((record, code)) = &n.last_failure {
            return at(refuse(
                name,
                "blocked",
                format!("`{missing}` was not admitted"),
                &format!("Fix `{missing}` first. This declaration was not judged."),
            ))
            .with("root", missing.as_str())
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
            if let Some(goal) = &n.goal {
                let closed = n.admitted.is_some();
                done &= closed;
                let mut j = obj([
                    ("name", name.as_str().into()),
                    ("statement", syntax::show(goal, &vec![]).into()),
                    ("closed", closed.into()),
                ]);
                if closed {
                    j = j.with("rests_on", self.rests_on(name));
                }
                goals.push(failure(j));
            } else if let Some(ev) = &n.evidence {
                evidence.push(obj([
                    ("name", name.as_str().into()),
                    ("statement", syntax::show(&ev.ty, &vec![]).into()),
                    ("command", ev.command.as_str().into()),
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

fn report(p: &Parsed, failure: Failure, budget: u64) -> Json {
    let name = p.name.as_str();
    match failure {
        Failure::Limit => verdict("limit", name)
            .with("code", "budget-spent")
            .with("budget", budget)
            .with("message", "the check ran out of steps, which says nothing about whether the text is right")
            .with("next", "Split it into smaller theorems, whose proofs are never unfolded. If this used a small --budget, raise it."),
        Failure::Incomplete(goals) => {
            let goals: Vec<Json> = goals
                .into_iter()
                .map(|g| {
                    let j = obj([
                        ("hole", (&*g.name).into()),
                        ("wanted", syntax::show(&g.ty, &g.context).into()),
                        ("have", context(&g.context)),
                    ]);
                    place(j, &g.path, p)
                })
                .collect();
            verdict("incomplete", name)
                .with("goals", goals)
                .with("next", "Replace each hole by a term of the wanted type.")
        }
        Failure::Rejected(r) => {
            let (message, next) = explain(r.code);
            let mut j = refuse(name, r.code, message, next);
            if let Some(t) = &r.expected {
                j = j.with("expected", syntax::show(t, &r.context));
            }
            if let Some(t) = &r.found {
                j = j.with("found", syntax::show(t, &r.context));
            }
            place(j.with("have", context(&r.context)), &r.path, p)
        }
    }
}

fn context(ctx: &Context) -> Json {
    let names = syntax::context_names(ctx);
    let row = |i: usize| -> Json {
        format!("{} : {}", names[i], syntax::show(&ctx[i].1, &ctx[..i].to_vec())).into()
    };
    Json::List((0..ctx.len()).map(row).collect())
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
            "Compare `expected` with `found`. If a step is missing, put a hole such as ?gap here to see its goal.",
        ),
        "not-a-function" => ("this is applied to an argument, but its type is not a function type", "Remove an argument, or check the parentheses."),
        "not-a-type" => ("a type is needed here", "Use a term whose own type is Prop or Type."),
        "not-a-proposition" => ("a theorem or evidence must state a Prop", "Use `def` for data, or state a Prop."),
        "hole-without-type" => ("nothing says what type this hole has", "Put the hole where a type is expected, such as an argument."),
        "goal-changed" => ("this does not state what the goal states", "Copy the goal's statement, shown in `expected`."),
        _ => ("the kernel refused this", "Report this as a bug in Lunna."),
    }
}
