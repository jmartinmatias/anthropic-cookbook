use lunna::engine::{DEFAULT_BUDGET, MAX_BUDGET, tail};
use lunna::json::{Json, obj};
use lunna::ledger::Ledger;
use lunna::{sha256, syntax};
use std::process::{Command, exit};

const USAGE: &str = "\
lunna check FILE    judge every declaration of FILE and record the results
lunna run NAME      run the command of a declared evidence and record its outcome
lunna seal          freeze the policy: no new axiom, evidence or goal after this
lunna status        goals, evidence and failures so far (exit 0 when done)
lunna replay        re-judge the whole history from its inputs

--ledger PATH   the history file (default: lunna.ledger)
--actor NAME    who is acting (default: unknown; recorded, not authenticated)
--budget N      the most steps for one declaration (check)
--anchor HASH   replay: also require that the history contains this hash

Exit: 0 yes, 1 rejected or not done, 2 wrong call, 3 limit, 4 holes left, 5 bad ledger";

fn main() {
    // The kernel recurses at most once a step, so the stack is sized to the
    // budget. It is reserved, and only used as far as a term needs it.
    let worker = std::thread::Builder::new().stack_size(1 << 30).spawn(run);
    exit(worker.expect("no room for the checker's stack").join().unwrap_or(70));
}

fn run() -> i32 {
    let mut words = vec![];
    let (mut path, mut actor) = ("lunna.ledger".to_string(), "unknown".to_string());
    let (mut budget, mut anchor) = (DEFAULT_BUDGET, None);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if !a.starts_with("--") {
            words.push(a);
            continue;
        }
        let Some(v) = args.next() else { return usage(&format!("{a} needs a value")) };
        match a.as_str() {
            "--ledger" => path = v,
            "--actor" => actor = v,
            "--anchor" => anchor = Some(v),
            "--budget" => match v.parse() {
                Ok(n) if (1..=MAX_BUDGET).contains(&n) => budget = n,
                _ => return usage(&format!("--budget goes from 1 to {MAX_BUDGET}")),
            },
            _ => return usage(&format!("unknown option {a}")),
        }
    }
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let done = match words[..] {
        ["check", file] => check(file, &path, &actor, budget),
        ["run", name] => run_evidence(name, &path, &actor),
        ["seal"] => Ledger::open(&path, false).and_then(|mut l| {
            println!("{}", l.append(&actor, obj([("op", "seal".into())]))?.with("anchor", l.head()));
            Ok(0)
        }),
        ["status"] => Ledger::open(&path, false).map(|l| {
            let s = l.engine.status();
            println!("{s}");
            (s.get("done") != Some(&Json::Bool(true))) as i32
        }),
        ["replay"] => Ledger::open(&path, false).and_then(|l| {
            if anchor.as_ref().is_some_and(|a| !l.hashes.contains(a)) {
                return Err("the history does not contain the anchor, so it is not the one you sealed".into());
            }
            println!("{}", obj([("verdict", "replayed".into()), ("records", l.engine.seq().into()), ("head", l.head().into())]));
            Ok(0)
        }),
        _ => return usage("expected a command"),
    };
    done.unwrap_or_else(|e| {
        println!("{}", obj([("verdict", "error".into()), ("message", e.into())]));
        5
    })
}

fn usage(problem: &str) -> i32 {
    eprintln!("{problem}\n\n{USAGE}");
    2
}

fn check(file: &str, path: &str, actor: &str, budget: u64) -> Result<i32, String> {
    let text = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) => return Ok(usage(&format!("{file}: {e}"))),
    };
    let mut ledger = Ledger::open(path, true)?;
    let mut code = 0;
    for (line, source) in syntax::split(&text) {
        if let Some(name) = ledger.engine.in_force(&source) {
            println!("{}", obj([("verdict", "unchanged".into()), ("name", name.into())]));
            continue;
        }
        let input = obj([
            ("op", "declare".into()),
            ("source", source.into()),
            ("budget", budget.into()),
        ]);
        let r = ledger.append(actor, input)?;
        // Positions in a record count from its declaration. This gives the file's.
        println!("{}", r.clone().with("file", file).with("starts_at_line", line as u64));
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

fn run_evidence(name: &str, path: &str, actor: &str) -> Result<i32, String> {
    // The lock is not held during the command, so other agents can go on.
    let command = Ledger::open(path, false)?.engine.command(name).map(String::from);
    let Some(command) = command else {
        return Ok(usage(&format!("no evidence `{name}` is declared")));
    };
    let out = Command::new("sh").args(["-c", &command]).output().map_err(|e| e.to_string())?;
    let log = [out.stdout, out.stderr].concat();
    let input = obj([
        ("op", "run".into()),
        ("name", name.into()),
        ("command", command.into()),
        // Killed by a signal: no exit code, and surely no pass.
        ("exit", (out.status.code().unwrap_or(-1) as i64).into()),
        ("log_sha256", sha256::hex(&log).into()),
        ("log_tail", tail(&String::from_utf8_lossy(&log)).into()),
    ]);
    let r = Ledger::open(path, false)?.append(actor, input)?;
    println!("{r}");
    Ok((r.str("verdict") != Some("attested")) as i32)
}
