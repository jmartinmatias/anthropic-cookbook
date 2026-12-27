//! Keeping a ledger through a crash and through a new version, with the real program.
use lunna::json::{Json, obj};
use lunna::ledger::Ledger;
use std::path::PathBuf;
use std::process::Command;
mod common;

struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("lunna-u-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }
    /// Three records, and the last one has a character of two bytes.
    fn with_ledger(name: &str) -> (Dir, Vec<u8>) {
        let d = Dir::new(name);
        d.put("x.lunna0", "axiom A : Prop\naxiom B : Prop\nevidence e : A by \"echo é\"");
        assert_eq!(d.lunna(&["check", "x.lunna0"]).0, 0);
        let ledger = d.read("lunna.ledger");
        (d, ledger)
    }
    fn put(&self, file: &str, bytes: impl AsRef<[u8]>) {
        std::fs::write(self.0.join(file), bytes).unwrap();
    }
    fn read(&self, file: &str) -> Vec<u8> {
        std::fs::read(self.0.join(file)).unwrap()
    }
    fn has(&self, file: &str) -> bool {
        self.0.join(file).exists()
    }
    fn plain(&self, args: &[&str]) -> (i32, String, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_lunna")).args(args).current_dir(&self.0).output().unwrap();
        let text = |bytes| String::from_utf8(bytes).unwrap();
        (out.status.code().unwrap(), text(out.stdout), text(out.stderr))
    }
    fn lunna(&self, args: &[&str]) -> (i32, Vec<Json>) {
        let (code, out, _) = self.plain(args);
        (code, out.lines().map(|l| Json::parse(l).unwrap()).collect())
    }
    /// Runs this and expects that the ledger is refused, with this in the message.
    #[track_caller]
    fn refused(&self, args: &[&str], why: &str) {
        let (code, r) = self.lunna(args);
        let message = r.last().unwrap().str("message").unwrap();
        assert_eq!(code, 5, "{message}");
        assert!(message.contains(why), "{message}");
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Changes something in a ledger and works out all hashes anew, as anyone with the source can.
fn forge(ledger: &[u8], from: &str, to: &str) -> String {
    let (mut all, mut prev) = (String::new(), String::new());
    for line in std::str::from_utf8(ledger).unwrap().replace(from, to).lines() {
        let old = Json::parse(line).unwrap();
        let get = |k: &str| old.get(k).unwrap().clone();
        let body = obj([
            ("seq", get("seq")),
            ("prev", prev.into()),
            ("version", get("version")),
            ("actor", get("actor")),
            ("input", get("input")),
            ("result", get("result")),
        ]);
        prev = lunna::sha256::hex(body.to_string().as_bytes());
        all += &format!("{}\n", body.with("hash", prev.as_str()));
    }
    assert_ne!(all.as_bytes(), ledger);
    all
}

#[test]
fn it_says_its_version_and_how_to_use_it() {
    let d = Dir::new("help");
    let version = concat!("lunna ", env!("CARGO_PKG_VERSION"), "\n");
    assert_eq!(d.plain(&["--version"]), (0, version.into(), "".into()));
    for ask in ["help", "--help", "-h"] {
        let (code, out, err) = d.plain(&[ask]);
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(out.contains("lunna carry OLD"), "{out}");
    }
    let (code, out, err) = d.plain(&[]);
    assert_eq!((code, out.as_str()), (2, ""));
    assert!(err.contains("lunna carry OLD"), "{err}");
}

#[test]
fn a_record_that_was_cut_off_can_be_taken_away() {
    let (d, good) = Dir::with_ledger("cut");
    let ends: Vec<usize> = (0..good.len()).filter(|i| good[*i] == b'\n').map(|i| i + 1).collect();
    let within_a_character = good.windows(2).rposition(|w| w == "é".as_bytes()).unwrap() + 1;
    let zeros = [&good[..ends[1] + 20], &[0; 300]].concat();
    for (cut, records) in [
        (&good[..ends[1] + 50], 2),
        (&good[..within_a_character], 2),
        (&good[..good.len() - 2], 2), // all but one character
        (&zeros, 2),                  // as after a power cut
        (&good[..ends[0] - 9], 0),    // the first and only one
    ] {
        d.put("lunna.ledger", cut);
        d.refused(&["replay"], "lunna repair");
        let (code, r) = d.lunna(&["repair"]);
        assert_eq!((code, r[0].str("verdict"), r[0].num("records")), (0, Some("repaired"), Some(records)));
        let left = if records == 0 { &[][..] } else { &good[..ends[1]] };
        assert_eq!(r[0].num("dropped_bytes"), Some((cut.len() - left.len()) as i64));
        assert_eq!(d.read("lunna.ledger"), left);
        assert_eq!(d.read(r[0].str("copy").unwrap()), cut);
        // Going on from there gives what an undisturbed history has.
        assert_eq!(d.lunna(&["check", "x.lunna0"]).0, 0);
        assert_eq!(d.read("lunna.ledger"), good);
        std::fs::remove_file(d.0.join("lunna.ledger.cut")).unwrap();
    }
}

#[test]
fn a_record_that_lacks_only_its_line_end_stays() {
    let (d, good) = Dir::with_ledger("line");
    let whole = &good[..good.len() - 1];
    for cut in [whole.to_vec(), [whole, &[0; 40]].concat()] {
        d.put("lunna.ledger", &cut);
        let (code, r) = d.lunna(&["repair"]);
        assert_eq!((code, r[0].num("records")), (0, Some(3)));
        assert!(d.read("lunna.ledger") == good && d.read("lunna.ledger.cut") == cut);
        std::fs::remove_file(d.0.join("lunna.ledger.cut")).unwrap();
    }
}

#[test]
fn a_repair_refuses_what_is_no_cut_off_record() {
    let (d, good) = Dir::with_ledger("other");
    let good = String::from_utf8(good).unwrap();
    let last = good.trim_end().rfind('\n').unwrap() + 1;
    for text in [
        good.replace('\n', " "),                                             // all in one line
        good.trim_end().replace("echo é", "echo e"),                         // edited, and its line end is gone
        format!("{}{}", &good[..last], &good[..90]),                         // the start of another record
        format!("{good}and more"),
        r#"{"port":8080,"key":"k"}"#.into(),
    ] {
        d.put("lunna.ledger", &text);
        d.refused(&["repair"], "no record that was cut off");
        assert!(d.read("lunna.ledger") == text.as_bytes() && !d.has("lunna.ledger.cut"));
    }
}

/// Who can write in the folder could put a link there, to a file that only its owner can write.
#[test]
fn nothing_is_written_through_a_link() {
    let (d, good) = Dir::with_ledger("link");
    d.put("diary", "dear diary");
    let link = |target: &str, name: &str| std::os::unix::fs::symlink(target, d.0.join(name)).unwrap();
    link("diary", "new.part");
    link("nowhere", "cut.cut");
    d.refused(&["carry", "lunna.ledger", "--ledger", "new"], "new.part is there already");
    d.put("cut", &good[..good.len() - 9]);
    d.refused(&["repair", "--ledger", "cut"], "cut.cut is there already");
    assert!(d.read("diary") == b"dear diary" && !d.has("new") && !d.has("nowhere"));
    assert_eq!(d.read("cut"), &good[..good.len() - 9]);
}

#[test]
fn a_repair_touches_nothing_else() {
    let (d, good) = Dir::with_ledger("careful");
    let (code, r) = d.lunna(&["repair"]);
    assert_eq!((code, r[0].str("verdict")), (0, Some("unchanged")));
    assert!(d.read("lunna.ledger") == good && !d.has("lunna.ledger.cut"));

    // Someone edits a record, and hopes that the repair makes it good.
    let cut = &good[..good.len() - 30];
    let edited = String::from_utf8_lossy(cut).replacen("unknown", "someone", 1);
    d.put("lunna.ledger", &edited);
    d.refused(&["repair"], "record 1: its text, order or hash");
    assert!(d.read("lunna.ledger") == edited.as_bytes() && !d.has("lunna.ledger.cut"));

    // The copy of an earlier repair is not written over.
    d.put("lunna.ledger", cut);
    d.put("lunna.ledger.cut", "earlier");
    d.refused(&["repair"], "Move it away first");
    assert!(d.read("lunna.ledger") == cut && d.read("lunna.ledger.cut") == b"earlier");
}

#[test]
fn a_repair_does_not_make_a_forged_verdict_good() {
    let (d, good) = Dir::with_ledger("forged");
    let forged = forge(&good, "\"steps\":4", "\"steps\":1");
    d.put("lunna.ledger", format!("{forged}{{\"seq\":4,"));
    assert_eq!(d.lunna(&["repair"]).0, 0); // the chain fits, and repair judges nothing
    d.refused(&["status"], "record 1: replaying it gives another result");
}

#[test]
fn carrying_a_ledger_of_this_version_changes_nothing() {
    let (d, good) = Dir::with_ledger("same");
    let (code, r) = d.lunna(&["carry", "lunna.ledger", "--ledger", "new.ledger"]);
    assert_eq!((code, r.len(), r[0].num("differ")), (0, 1, Some(0)));
    assert_eq!(r[0].get("anchor"), Some(&Json::Null)); // never sealed
    assert!(d.read("new.ledger") == good && !d.has("new.ledger.part"));
}

/// The old one was made by Lunna 0.18.0. Its approval names the policy by a hash that has the
/// version in it, and version 0.18.0 had no imports.
#[test]
fn an_older_ledger_is_judged_again() {
    let d = Dir::new("old");
    let old = include_bytes!("lunna-0.18.0.jsonl");
    d.put("old", old);
    d.refused(&["status", "--ledger", "old"], "lunna carry");
    let (code, r) = d.lunna(&["carry", "old"]);
    let differ: Vec<String> = r[..r.len() - 1].iter().map(Json::to_string).collect();
    assert_eq!(differ, [
        r#"{"record":9,"name":"Nat.add_comm","was":"rejected: syntax","now":"rejected: unknown-name"}"#,
        r#"{"record":12,"name":"boss_ok","was":"approved","now":"rejected: bad-signature"}"#,
        r#"{"record":14,"name":"shipped","was":"admitted","now":"rejected: approval-missing"}"#,
    ]);
    let last = r.last().unwrap();
    assert_eq!((code, last.str("verdict"), last.str("from")), (1, Some("carried"), Some("lunna-0.18.0")));
    assert_eq!((last.num("records"), last.num("differ")), (Some(14), Some(3)));
    assert!(String::from_utf8_lossy(old).contains(last.str("old_anchor").unwrap()));
    assert_eq!(d.lunna(&["replay", "--anchor", last.str("anchor").unwrap()]).0, 0);
    assert_eq!(d.read("old"), old);
    assert!(!d.has("lunna.ledger.part"));
}

#[test]
fn a_carry_that_fails_leaves_no_ledger() {
    let (d, good) = Dir::with_ledger("fails");
    assert_eq!(d.plain(&["carry", "lunna.ledger"]).0, 2); // the target is there already
    let edited = String::from_utf8_lossy(&good).replacen("unknown", "someone", 1);
    for (old, why) in [
        (&good[..good.len() - 1], "lunna repair"),
        (edited.as_bytes(), "record 1: its text, order or hash"),
        (forge(&good, "\"budget\":1000000", "\"budget\":0").as_bytes(), "record 1: the budget"),
    ] {
        d.put("old", old);
        d.refused(&["carry", "old", "--ledger", "new"], why);
        assert!(d.read("old") == old && !d.has("new") && !d.has("new.part"));
    }
    assert_eq!(d.read("lunna.ledger"), good);
}

/// How long opening takes. To measure it:
/// `cargo test --release --test upkeep opening_time -- --ignored --nocapture`
#[test]
#[ignore]
fn opening_time() {
    for records in [100, 1_000, 10_000] {
        let d = Dir::new(&format!("time-{records}"));
        let path = d.0.join("lunna.ledger").to_str().unwrap().to_string();
        common::with_stack(move || fill(&path, records));
        let start = std::time::Instant::now();
        let (code, r) = d.lunna(&["replay"]);
        let time = start.elapsed().as_secs_f64();
        assert_eq!((code, r[0].num("records")), (0, Some(records)));
        println!("{records} records, {} KB: {time:.3} s", d.read("lunna.ledger").len() / 1000);
    }
}

/// In turn an admitted theorem, a refused one, and a failed run with a long log.
fn fill(path: &str, records: i64) {
    let mut ledger = Ledger::open(path, true).unwrap();
    let mut add = |input| ledger.append("agent", input).unwrap().str("verdict").unwrap().to_string();
    let declare = |source: String| obj([("op", "declare".into()), ("source", source.into()), ("budget", 1_000_000u64.into())]);
    for line in ["axiom P : Prop", "axiom Q : Prop", "evidence e : P by \"false\""] {
        assert_ne!(add(declare(line.into())), "rejected");
    }
    for i in 3..records {
        let (input, expected) = match i % 3 {
            0 => (declare(format!("theorem t{i} (h : P) : (Q -> P) := fun q => h")), "admitted"),
            1 => (declare(format!("theorem t{i} (h : P) : (P -> Q) := fun p => h")), "rejected"),
            _ => {
                let log = format!("{i:0>4000}");
                let run = [("op", "run".into()), ("name", "e".into()), ("command", "false".into()), ("exit", 1u64.into())];
                (obj(run).with("log_sha256", lunna::sha256::hex(log.as_bytes())).with("log_tail", log), "run-failed")
            }
        };
        assert_eq!(add(input), expected);
    }
}
