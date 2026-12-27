use lunna::engine::{DEFAULT_BUDGET, MAX_BUDGET, tail};
use lunna::json::{Json, obj};
use lunna::ledger::{self, Ledger};
use lunna::library::{Fate, Loader};
use lunna::shelf::Search;
use lunna::{sha256, signature, syntax};
use std::ffi::OsString;
use std::fmt::Display;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, exit};

const USAGE: &str = "\
lunna check FILE    judge every declaration of FILE and record the results
lunna run NAME      run the command of a declared evidence and record its outcome
lunna request NAME  write the text that an approval's key holder has to sign
lunna approve NAME  check the signature on it and record the approval
lunna seal          freeze the policy: no new assumption or goal after this. Again later:
                    show what is frozen, and the anchor
lunna ask RULE VALUE...
                    does this rule of the sealed policy hold for these values? Options go
                    before `ask`, since all that follows is data. Only exit 0 means yes
lunna status        goals, evidence and failures so far (exit 0 when done)
lunna replay        re-judge the whole history from its inputs
lunna repair        take away a last record that a crash or a full disk cut off, and
                    keep a copy of the file
lunna carry OLD     judge the ledger OLD of another version again, and write a new one
lunna export        print what is in force, for a second checker (see referee/)
lunna library FOLDERS MODULE...
                    judge modules of a Lean library, such as Init or Mathlib.Order.Basic,
                    with all that they import, from the .olean files in these
                    folders, with `:` between them

lunna find MODULE WORD...
                    the facts with all these words in their name, among all that this
                    module of the library knows, for a line such as
                    `import Nat.add_comm from Init`

lunna help          this text
lunna --version     the version

--ledger PATH   the history file (default: lunna.ledger)
--library FOLDERS   where the library's .olean files are, with `:` between folders
                (default: what the variable LUNNA_LIBRARY says)
--actor NAME    who is acting (default: unknown; recorded, not authenticated)
--budget N      the most steps for one declaration (check) or question (ask)
--anchor HASH   replay, ask: also require that the history contains this hash

Exit: 0 yes, 1 rejected or not done, 2 wrong call, 3 limit, 4 holes left, 5 the ledger can't
be used, or the answer can't be written, 70 a mistake in lunna itself";

/// Prints a line of the answer. If nobody reads on, as with `| head`, the work still goes on.
fn say(line: impl Display) {
    match writeln!(std::io::stdout(), "{line}") {
        Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => {
            let _ = writeln!(std::io::stderr(), "could not write the answer: {e}");
            exit(5)
        }
        _ => {}
    }
}

/// What is the same for all commands.
struct Call {
    /// The ledger.
    path: String,
    actor: String,
    /// The folders of the library.
    library: Vec<PathBuf>,
}

impl Call {
    fn open(&self, create: bool) -> Result<Ledger, String> {
        Ledger::open_with(&self.path, create, &self.library)
    }
}

fn main() {
    // The kernel recurses at most once a step, so the stack is sized to the
    // budget. It is reserved, and only used as far as a term needs it.
    let worker = std::thread::Builder::new().stack_size(1 << 30).spawn(run);
    exit(worker.expect("no room for the checker's stack").join().unwrap_or(70));
}

fn run() -> i32 {
    let mut words = vec![];
    let (mut path, mut actor) = ("lunna.ledger".to_string(), "unknown".to_string());
    let (mut budget, mut anchor, mut folders) = (DEFAULT_BUDGET, None, None);
    let mut args = vec![];
    for a in std::env::args_os().skip(1) {
        match a.into_string() {
            Ok(a) => args.push(a),
            Err(a) => return usage(&format!("this is not UTF-8: {}", a.display())),
        }
    }
    let mut args = args.into_iter();
    while let Some(a) = args.next() {
        // A value may look like an option, such as a file called `--version`. It must not become one.
        if words.first().is_some_and(|w| w == "ask") {
            words.push(a);
            continue;
        }
        match a.as_str() {
            "--version" => {
                say(concat!("lunna ", env!("CARGO_PKG_VERSION")));
                return 0;
            }
            "--help" | "-h" => return help(),
            _ => {}
        }
        if !a.starts_with("--") {
            words.push(a);
            continue;
        }
        let Some(v) = args.next() else { return usage(&format!("{a} needs a value")) };
        match a.as_str() {
            "--ledger" => path = v,
            "--actor" => actor = v,
            "--anchor" => anchor = Some(v),
            "--library" => folders = Some(v),
            "--budget" => match v.parse() {
                Ok(n) if (1..=MAX_BUDGET).contains(&n) => budget = n,
                _ => return usage(&format!("--budget goes from 1 to {MAX_BUDGET}")),
            },
            _ => return usage(&format!("unknown option {a}")),
        }
    }
    let folders = folders.map_or_else(|| std::env::var_os("LUNNA_LIBRARY").unwrap_or_default(), OsString::from);
    let folders = std::env::split_paths(&folders).filter(|p| !p.as_os_str().is_empty()).collect();
    let call = Call { path, actor, library: folders };
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let done = match words[..] {
        ["check", file] => check(file, &call, budget),
        ["run", name] => run_evidence(name, &call),
        ["request", name] => request(name, &call),
        ["approve", name] => approve(name, &call),
        ["seal"] => call.open(false).and_then(|mut l| {
            let r = match l.anchor() {
                None => l.append(&call.actor, obj([("op", "seal".into())]))?,
                Some(_) => obj([("verdict", "unchanged".into())]),
            };
            say(r.with("freezes", l.engine.frozen()).with("anchor", l.anchor().unwrap_or("")));
            Ok(0)
        }),
        ["status"] => open_fresh(&call, false).map(|l| {
            let s = l.engine.status();
            say(&s);
            (s.get("done") != Some(&Json::Bool(true))) as i32
        }),
        ["ask", rule, ref values @ ..] => open_fresh(&call, false).and_then(|mut l| {
            anchored(&l, &anchor)?;
            let r = l.engine.ask(rule, values, budget)?;
            let asked: Vec<Json> = values.iter().map(|v| (*v).into()).collect();
            say(r.clone().with("rule", rule).with("values", asked).with("head", l.head()));
            Ok(match (r.str("answer"), r.str("code")) {
                (Some("yes"), _) => 0,
                (_, Some("not-shown")) => 1,
                (_, Some("budget-spent")) => 3,
                _ => 2,
            })
        }),
        ["replay"] => call.open(false).and_then(|l| {
            anchored(&l, &anchor)?;
            say(obj([("verdict", "replayed".into()), ("records", l.engine.seq().into()), ("head", l.head().into())]));
            Ok(0)
        }),
        ["repair"] => ledger::repair(&call.path).map(|r| {
            say(r);
            0
        }),
        ["carry", old] => carry(old, &call),
        ["help"] => return help(),
        ["find", module, ref words @ ..] if !words.is_empty() => find(&call, module, words),
        ["library", folders, ref modules @ ..] if !modules.is_empty() => library(folders, modules),
        ["export"] => open_fresh(&call, false).and_then(|l| {
            l.engine.export()?.iter().for_each(|line| say(line));
            Ok(0)
        }),
        _ => return usage("expected a command"),
    };
    done.unwrap_or_else(|e| {
        say(obj([("verdict", "error".into()), ("message", e.into())]));
        5
    })
}

/// Checks modules of Lean, with all that they import. One line for each name that did not get
/// in, one for each module, and one for all of it.
fn library(folders: &str, modules: &[&str]) -> Result<i32, String> {
    let mut loader = Loader::new(std::env::split_paths(folders).collect());
    let (mut all, mut read) = ([0u64; 4], 0u64);
    const COUNTED: [&str; 4] = ["admitted", "refused", "blocked", "unsafe"];
    let count = |what: Json, counts: &[u64; 4]| {
        COUNTED.iter().zip(counts).fold(what, |line, (name, n)| line.with(name, *n))
    };
    for module in modules {
        loader.load(module, &mut |loader, module, names| {
            let mut counts = [0u64; 4];
            for name in names {
                let kind = match loader.fates.get(name) {
                    Some(Fate::Admitted) => 0,
                    Some(Fate::Refused(code)) => {
                        say(obj([("refused", (&**name).into()), ("code", (*code).into())]));
                        1
                    }
                    Some(Fate::Blocked(by)) => {
                        say(obj([("blocked", (&**name).into()), ("by", (&**by).into())]));
                        2
                    }
                    Some(Fate::Skipped) | None => 3,
                };
                counts[kind] += 1;
                all[kind] += 1;
            }
            read += 1;
            say(count(obj([("module", module.into())]), &counts));
        })?;
    }
    let good = all[1] + all[2] == 0;
    let verdict = obj([("verdict", if good { "admitted" } else { "rejected" }.into()), ("modules", read.into())]);
    let axioms = loader.axioms_in_use().into_iter().fold(obj([]), |all, (name, n)| all.with(name, n));
    say(count(verdict, &all).with("steps", loader.steps).with("rest_on", axioms));
    Ok(!good as i32)
}

/// Shows what the library says, unchecked: an import checks it.
fn find(call: &Call, module: &str, words: &[&str]) -> Result<i32, String> {
    const SHOWN: usize = 50;
    if call.library.is_empty() {
        return Ok(no_library());
    }
    let all = Search::new(call.library.clone()).find(module, words)?;
    for (name, module, statement) in all.iter().take(SHOWN) {
        say(obj([("name", name.as_str().into()), ("module", module.as_str().into()), ("statement", statement.as_str().into())]));
    }
    if all.len() > SHOWN {
        say(obj([("not_shown", ((all.len() - SHOWN) as u64).into()), ("next", "Give one more word.".into())]));
    }
    Ok(all.is_empty() as i32)
}

fn carry(old: &str, call: &Call) -> Result<i32, String> {
    let new = &call.path;
    if Path::new(new).exists() {
        return Ok(usage(&format!("{new} is there already, and carry only writes a new file. If it is the old ledger, rename it first, and carry it from its new name")));
    }
    let done = ledger::carry(old, new, &call.library, |line| say(line))?;
    say(&done);
    Ok((done.num("differ") != Some(0)) as i32)
}

fn anchored(ledger: &Ledger, anchor: &Option<String>) -> Result<(), String> {
    match anchor {
        Some(a) if !ledger.hashes.contains(a) => Err("the history does not contain the anchor, so it is not the one you sealed".into()),
        _ => Ok(()),
    }
}

fn help() -> i32 {
    say(USAGE);
    0
}

fn no_library() -> i32 {
    let _ = writeln!(std::io::stderr(), "This needs the .olean files of Lean's library. Say where they are, with --library FOLDERS or in the variable LUNNA_LIBRARY.");
    2
}

fn usage(problem: &str) -> i32 {
    let _ = writeln!(std::io::stderr(), "{problem}\n\n{USAGE}");
    2
}

fn check(file: &str, call: &Call, budget: u64) -> Result<i32, String> {
    let text = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) => return Ok(usage(&format!("{file}: {e}"))),
    };
    let imports = |source: &str| syntax::parse(source).is_ok_and(|p| p.module.is_some());
    if call.library.is_empty() && syntax::split(&text).iter().any(|(_, source)| imports(source)) {
        return Ok(no_library());
    }
    let mut ledger = open_fresh(call, true)?;
    let mut search = Search::new(call.library.clone());
    let mut code = 0;
    for (line, source) in syntax::split(&text) {
        if let Some(name) = ledger.engine.in_force(&source) {
            say(obj([("verdict", "unchanged".into()), ("name", name.into())]));
            continue;
        }
        let parsed = syntax::parse(&source).ok();
        let import = parsed.as_ref().and_then(|p| Some((p.name.clone(), p.module.clone()?)));
        let files = parsed.map(|p| p.files).unwrap_or_default();
        let mut input = obj([
            ("op", "declare".into()),
            ("source", source.into()),
            ("budget", budget.into()),
        ]);
        if !files.is_empty() {
            input = input.with("files", fingerprints(&call.path, files.iter()));
        }
        if let Some((name, module)) = import {
            input = input.with("modules", as_json(&search.modules_for(&ledger.engine, &name, &module)?));
        }
        let r = ledger.append(&call.actor, input)?;
        // Positions in a record count from its declaration. This gives the file's.
        say(r.clone().with("file", file).with("starts_at_line", line as u64));
        code = match (r.str("verdict"), code) {
            (Some("admitted" | "declared"), c) => c,
            (Some("limit"), 0) => 3,
            (Some("incomplete"), 0) => 4,
            (Some("limit" | "incomplete"), c) => c,
            _ => 1,
        };
    }
    Ok(code)
}

/// Opens the ledger and first ends every pass whose files have changed since.
fn open_fresh(call: &Call, create: bool) -> Result<Ledger, String> {
    let mut ledger = call.open(create)?;
    for (name, stamp) in ledger.engine.perishable() {
        let now = fingerprints(&call.path, stamp.iter().map(|(p, _)| p));
        if now != as_json(&stamp) {
            let input =
                obj([("op", "expire".into()), ("name", name.into()), ("about", now)]);
            say(ledger.append(&call.actor, input)?);
        }
    }
    Ok(ledger)
}

fn run_evidence(name: &str, call: &Call) -> Result<i32, String> {
    // The lock is not held during the command, so other agents can go on.
    let (command, pins, about) = {
        let l = open_fresh(call, false)?;
        let e = &l.engine;
        (e.command(name).map(String::from), e.pins(name).to_vec(), e.about(name).to_vec())
    };
    let Some(command) = command else {
        return Ok(usage(&format!("no evidence `{name}` with a command is declared")));
    };
    let read_pins = || fingerprints(&call.path, pins.iter().map(|(p, _)| p));
    let read_about = || fingerprints(&call.path, about.iter());
    let (pinned, before) = (read_pins(), read_about());
    // A changed test is not even run. The engine refuses it and names the file.
    let (exit, log, pinned, after) = if pinned != as_json(&pins) {
        (-1, vec![], pinned, before.clone())
    } else {
        let out = Command::new("sh")
            .args(["-c", &command])
            .current_dir(folder(&call.path))
            .output()
            .map_err(|e| e.to_string())?;
        // No code means killed by a signal, and surely no pass. The files are
        // read again, in case the command or another agent changed them.
        let exit = out.status.code().unwrap_or(-1) as i64;
        (exit, [out.stdout, out.stderr].concat(), read_pins(), read_about())
    };
    let log_tail = tail(&String::from_utf8_lossy(&log));
    let input = obj([
        ("op", "run".into()),
        ("name", name.into()),
        ("command", command.into()),
        ("exit", exit.into()),
        ("log_sha256", sha256::hex(&log).into()),
        ("log_tail", log_tail.as_str().into()),
        ("files", pinned),
        ("about", before),
        ("about_after", after),
    ]);
    let r = call.open(false)?.append(&call.actor, input)?;
    let failed = r.str("verdict") == Some("run-failed");
    // `next` says to read the log. The record has it in its input.
    say(if failed { r.clone().with("log_tail", log_tail) } else { r.clone() });
    Ok((r.str("verdict") != Some("attested")) as i32)
}

fn read_about(ledger: &Ledger, name: &str, path: &str) -> Json {
    fingerprints(path, ledger.engine.about(name).iter())
}

fn request(name: &str, call: &Call) -> Result<i32, String> {
    let ledger = open_fresh(call, false)?;
    let text = match ledger.engine.request(name, &from_json(&read_about(&ledger, name, &call.path))) {
        Ok(t) => t,
        Err(refusal) => {
            say(refusal);
            return Ok(1);
        }
    };
    let file = folder(&call.path).join(format!("{name}.request"));
    // A new file, so that nothing is written through a link that somebody has put there.
    let _ = std::fs::remove_file(&file);
    std::fs::File::create_new(&file).and_then(|mut f| f.write_all(text.as_bytes())).map_err(|e| format!("{}: {e}", file.display()))?;
    let file = file.display().to_string();
    say(obj([
        ("verdict", "requested".into()),
        ("name", name.into()),
        ("text", text.into()),
        ("sign_with", format!("ssh-keygen -Y sign -n {} -f YOUR_KEY '{file}'", signature::PURPOSE).into()),
        ("next", format!("Put the signature at {file}.sig, and run `lunna approve {name}`.").into()),
    ]));
    Ok(0)
}

fn approve(name: &str, call: &Call) -> Result<i32, String> {
    let request = folder(&call.path).join(format!("{name}.request"));
    let file = folder(&call.path).join(format!("{name}.request.sig"));
    let sig = match std::fs::read_to_string(&file) {
        Ok(s) if s.len() <= 20_000 => s,
        Ok(_) => return Ok(usage(&format!("{}: too long for a signature", file.display()))),
        Err(e) => return Ok(usage(&format!("{}: {e}", file.display()))),
    };
    // Only the round is taken from the request. The rest of the signed text is made anew.
    let round = std::fs::read_to_string(&request).ok();
    let round = round.iter().flat_map(|text| text.lines()).find_map(|line| line.strip_prefix("round: ")?.parse::<i64>().ok());
    let mut ledger = open_fresh(call, false)?;
    let about = read_about(&ledger, name, &call.path);
    let input = obj([
        ("op", "approve".into()),
        ("name", name.into()),
        ("round", round.unwrap_or(0).into()),
        ("about", about),
        ("signature", sig.into()),
    ]);
    let r = ledger.append(&call.actor, input)?;
    say(&r);
    Ok((r.str("verdict") != Some("approved")) as i32)
}

/// Commands and file names count from the ledger's folder, so that lunna gives
/// the same answer wherever it is called from.
fn folder(ledger: &str) -> &Path {
    match Path::new(ledger).parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    }
}

fn as_json(files: &[(String, String)]) -> Json {
    let one = |(p, h): &(String, String)| {
        obj([("path", p.as_str().into()), ("sha256", h.as_str().into())])
    };
    Json::List(files.iter().map(one).collect())
}

fn from_json(files: &Json) -> Vec<(String, String)> {
    let Json::List(l) = files else { return vec![] };
    let get = |f: &Json, k: &str| f.str(k).unwrap_or("").to_string();
    l.iter().map(|f| (get(f, "path"), get(f, "sha256"))).collect()
}

fn fingerprints<'a>(ledger: &str, paths: impl Iterator<Item = &'a String>) -> Json {
    let read = |p: &String| fingerprint(&folder(ledger).join(p)).unwrap_or_default();
    as_json(&paths.map(|p| (p.clone(), read(p))).collect::<Vec<_>>())
}

/// Of a file, its SHA-256. Of a folder, a hash of all names and fingerprints in it, so a new or
/// removed file shows too. The word `folder` keeps the two apart: a file can hold any text, also
/// the one that a folder's hash is made of.
fn fingerprint(path: &Path) -> std::io::Result<String> {
    let kind = std::fs::metadata(path)?;
    if kind.is_file() {
        return Ok(sha256::hex(&std::fs::read(path)?));
    }
    if !kind.is_dir() {
        // Such as a pipe, where reading could take forever.
        return Err(std::io::Error::other("neither a file nor a folder"));
    }
    let mut rows = vec![];
    for entry in std::fs::read_dir(path)? {
        let entry = entry?;
        // A name can be any bytes but 0, and so can the target of a link.
        let mut row = entry.file_name().into_encoded_bytes();
        row.push(0);
        if entry.file_type()?.is_symlink() {
            // Not followed, since links can form a loop.
            row.extend(b"link to ");
            row.extend(std::fs::read_link(entry.path())?.into_os_string().into_encoded_bytes());
        } else {
            row.extend(fingerprint(&entry.path())?.into_bytes());
        }
        row.push(0);
        rows.push(row);
    }
    rows.sort();
    Ok(format!("folder-{}", sha256::hex(&rows.concat())))
}
