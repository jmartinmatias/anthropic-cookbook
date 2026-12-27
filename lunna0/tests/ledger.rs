//! The agent side, through the real program.
use lunna::json::Json;
use std::path::PathBuf;
use std::process::Command;

struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("lunna-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }
    fn lunna(&self, args: &[&str]) -> (i32, Vec<Json>) {
        let out =
            Command::new(env!("CARGO_BIN_EXE_lunna")).args(args).current_dir(&self.0).output().unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        (out.status.code().unwrap(), text.lines().map(|l| Json::parse(l).unwrap()).collect())
    }
    fn check(&self, text: &str) -> (i32, Vec<Json>) {
        std::fs::write(self.0.join("x.lunna0"), text).unwrap();
        self.lunna(&["check", "x.lunna0"])
    }
    fn ledger(&self) -> String {
        std::fs::read_to_string(self.0.join("lunna.ledger")).unwrap()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const POLICY: &str = "axiom Safe : Prop\naxiom Tested : Prop\naxiom rule : Tested -> Safe\n\
    evidence tested : Tested by \"cat log; test -e fixed\"\ngoal safe : Safe";

fn sealed(name: &str) -> (Dir, String) {
    let d = Dir::new(name);
    std::fs::write(d.0.join("log"), "boom at line 7\n").unwrap();
    assert_eq!(d.check(POLICY).0, 0);
    let (_, r) = d.lunna(&["seal"]);
    let anchor = r[0].str("anchor").unwrap().to_string();
    (d, anchor)
}

#[test]
fn a_failed_run_explains_the_failed_proof_and_a_passed_one_unlocks_it() {
    let (d, anchor) = sealed("flow");
    let proof = "theorem safe : Safe := rule tested";

    let (code, r) = d.check(proof);
    assert_eq!((code, r[0].str("code")), (1, Some("evidence-missing")));

    let (code, r) = d.lunna(&["run", "tested"]);
    assert_eq!((code, r[0].str("log_tail")), (1, Some("boom at line 7\n")));
    let (_, r) = d.check(proof);
    let run = r[0].get("last_run").unwrap();
    assert_eq!((run.num("exit"), run.str("log_tail")), (Some(1), Some("boom at line 7\n")));
    assert_eq!(d.lunna(&["status"]).0, 1);

    std::fs::write(d.0.join("fixed"), "").unwrap();
    assert_eq!(d.lunna(&["run", "tested"]).0, 0);
    let (code, r) = d.check(proof);
    assert_eq!(code, 0);
    // The failed run stays visible, and the proof names the run it rests on.
    assert_eq!(
        r[0].get("rests_on").unwrap().to_string(),
        r#"{"axioms":["Safe","Tested","rule"],"evidence":[{"name":"tested","record":10}]}"#
    );
    assert_eq!(d.lunna(&["status"]).0, 0);
    assert_eq!(d.lunna(&["replay", "--anchor", &anchor]).0, 0);
    assert_eq!(d.lunna(&["run", "tested"]).0, 1); // established once
}

#[test]
fn an_agent_cannot_move_the_goalposts() {
    let (d, _) = sealed("cheat");
    for (text, code) in [
        ("theorem other : Safe := safe", "goal-open"),
        ("axiom trust_me : Safe", "sealed"),
        ("evidence easy : Safe by \"true\"", "sealed"),
        ("goal other : Prop", "sealed"),
        ("axiom safe : Safe", "sealed"),
        ("theorem safe : Safe -> Safe := fun (s : Safe) => s", "goal-changed"),
        ("theorem safe : Safe := safe", "self-reference"),
        ("theorem tested : Tested := tested", "name-taken"),
        ("def Safe : Prop := (P : Prop) -> P -> P", "name-taken"),
    ] {
        let (exit, r) = d.check(text);
        assert_eq!((exit, r[0].str("code")), (1, Some(code)), "{text}");
    }
    assert_eq!(d.lunna(&["status"]).0, 1);
}

#[test]
fn repeated_failures_are_recognized() {
    let d = Dir::new("repeat");
    let bad = "theorem t : Prop -> Prop := fun (P : Prop) => P";
    let first = d.check(bad).1[0].num("record");
    assert_eq!(d.check(bad).1[0].num("repeat_of"), first);
    // Something new was admitted, so trying again is reasonable.
    d.check("axiom A : Type");
    assert_eq!(d.check(bad).1[0].num("repeat_of"), None);
}

#[test]
fn an_unchanged_file_adds_no_records() {
    let d = Dir::new("again");
    d.check(POLICY);
    let before = d.ledger();
    let (code, r) = d.check(POLICY);
    assert_eq!(code, 0);
    assert!(r.iter().all(|r| r.str("verdict") == Some("unchanged")));
    assert_eq!(d.ledger(), before);
}

#[test]
fn any_edit_of_the_history_is_caught() {
    let (d, anchor) = sealed("tamper");
    d.lunna(&["run", "tested"]);
    let good = d.ledger();
    let path = d.0.join("lunna.ledger");
    let lines: Vec<&str> = good.lines().collect();
    let mut bad = vec![
        good.replace("boom", "fine"),
        good.replace("\"exit\":1", "\"exit\":0"),
        good.replace("\"actor\":\"unknown\"", "\"actor\":\"boss\""),
        good.replace("\"seq\":2", "\"seq\": 2"),
        good.trim_end().to_string(),
        lines[1..].join("\n") + "\n",
        [&lines[..2], &lines[3..]].concat().join("\n") + "\n",
        good.replace("{\"seq\":1,", "{\"note\":1,\"seq\":1,"),
        good.replace('\n', "\r\n"),
    ];
    bad.push(good.clone() + "x\n");
    for b in bad {
        assert_ne!(b, good);
        std::fs::write(&path, b).unwrap();
        assert_eq!(d.lunna(&["replay"]).0, 5);
    }
    // A shorter or rebuilt history is consistent in itself. Only the anchor,
    // kept elsewhere, shows that it is another one.
    std::fs::write(&path, lines[..3].join("\n") + "\n").unwrap();
    assert_eq!(d.lunna(&["replay"]).0, 0);
    assert_eq!(d.lunna(&["replay", "--anchor", &anchor]).0, 5);
}

#[test]
fn agents_can_share_a_ledger() {
    let d = Dir::new("shared");
    d.check("axiom A : Type");
    let children: Vec<_> = (0..8)
        .map(|i| {
            std::fs::write(d.0.join(format!("{i}.lunna0")), format!("axiom a{i} : A")).unwrap();
            Command::new(env!("CARGO_BIN_EXE_lunna"))
                .args(["check", &format!("{i}.lunna0")])
                .current_dir(&d.0)
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap()
        })
        .collect();
    for mut c in children {
        assert!(c.wait().unwrap().success());
    }
    assert_eq!(d.lunna(&["replay"]).1[0].num("records"), Some(9));
}

#[test]
fn a_pinned_test_cannot_be_rewritten() {
    let d = Dir::new("pins");
    let test = d.0.join("t.sh");
    let put = |s: &str| std::fs::write(&test, s).unwrap();
    let policy = "axiom Ok : Prop\nevidence e : Ok by \"sh t.sh\" using \"t.sh\"";

    assert_eq!(d.check(policy).1[1].str("code"), Some("pinned-file-missing"));
    let honest = "test -e fixed || exit 1";
    put(honest);
    assert_eq!(d.check(policy).0, 0);
    d.lunna(&["seal"]);
    let code = || d.lunna(&["run", "e"]).1[0].str("code").map(String::from);
    assert_eq!(code().as_deref(), Some("command-failed"));

    put("touch ran; exit 0"); // say yes
    assert_eq!(code().as_deref(), Some("pinned-file-changed"));
    assert!(!d.0.join("ran").exists());
    put(""); // erase the questions
    assert_eq!(code().as_deref(), Some("pinned-file-changed"));
    std::fs::remove_file(&test).unwrap(); // tear up the paper
    assert_eq!(code().as_deref(), Some("pinned-file-changed"));

    put(honest);
    std::fs::write(d.0.join("fixed"), "").unwrap();
    assert_eq!(code(), None);
    assert_eq!(d.lunna(&["replay"]).0, 0);
}

#[test]
fn a_command_cannot_change_its_own_pinned_file() {
    let d = Dir::new("selfedit");
    std::fs::write(d.0.join("t.sh"), "echo exit 0 > t.sh").unwrap();
    d.check("axiom Ok : Prop\nevidence e : Ok by \"sh t.sh\" using \"t.sh\"");
    assert_eq!(d.lunna(&["run", "e"]).1[0].str("code"), Some("pinned-file-changed"));
}

#[test]
fn changing_the_app_takes_back_what_was_built_on_its_test() {
    let d = Dir::new("about");
    let app = d.0.join("app");
    std::fs::create_dir(&app).unwrap();
    let put = |s: &str| std::fs::write(app.join("main"), s).unwrap();
    put("good");
    d.check(
        "axiom Ok : Prop\naxiom Fine : Prop\naxiom Safe : Prop\naxiom r : Ok -> Safe\n\
         evidence e : Ok by \"grep -q good app/main\" about \"app\"\n\
         evidence other : Fine by \"true\"\ngoal safe : Safe",
    );
    d.lunna(&["seal"]);
    let proofs = "theorem lemma : Ok := e\ntheorem safe : Safe := r lemma\ntheorem apart : Fine := other";
    let run = |n: &str| d.lunna(&["run", n]).0;
    assert_eq!((run("e"), run("other"), d.check(proofs).0, d.lunna(&["status"]).0), (0, 0, 0, 0));
    let quiet = d.ledger();
    d.lunna(&["status"]);
    assert_eq!(d.ledger(), quiet); // unchanged files cost no records

    put("good, but edited"); // it would still pass, yet nobody has tested it
    let (code, r) = d.lunna(&["status"]);
    assert_eq!((code, r[0].str("verdict")), (1, Some("expired")));
    assert_eq!(r[0].get("taken_back").unwrap().to_string(), r#"["lemma","safe"]"#);
    let (_, r) = d.check(proofs);
    let codes: Vec<_> = r.iter().map(|r| r.str("code").or(r.str("verdict")).unwrap()).collect();
    assert_eq!(codes, ["evidence-missing", "blocked", "unchanged"]);
    assert!(r[0].str("message").unwrap().contains("`app` has changed"));

    assert_eq!((run("e"), d.check(proofs).0, d.lunna(&["status"]).0), (0, 0, 0));
    // A new file in the folder counts as a change. `check` and `run` notice too.
    std::fs::write(app.join("extra"), "").unwrap();
    assert_eq!(d.check("theorem more : Ok := e").1[0].str("verdict"), Some("expired"));
    put("bad");
    assert_eq!((run("e"), d.lunna(&["replay"]).0), (1, 0));
}

#[test]
fn a_run_that_changes_or_lacks_its_subject_does_not_count() {
    let d = Dir::new("subject");
    d.check(
        "axiom Ok : Prop\nevidence e : Ok by \"echo >> app\" about \"app\"\n\
         evidence f : Ok by \"true\" about \"none\"",
    );
    std::fs::write(d.0.join("app"), "x").unwrap();
    assert_eq!(d.lunna(&["run", "e"]).1[0].str("code"), Some("subject-changed"));
    assert_eq!(d.lunna(&["run", "f"]).1[0].str("code"), Some("subject-missing"));
}

#[test]
fn the_policy_cannot_rest_on_a_run() {
    let d = Dir::new("policy");
    d.check("axiom Ok : Prop\naxiom Q : Ok -> Prop\nevidence e : Ok by \"true\"");
    d.lunna(&["run", "e"]);
    for t in ["axiom a : Q e", "goal g : Q e", "evidence x : Q e by \"true\""] {
        assert_eq!(d.check(t).1[0].str("code"), Some("policy-rests-on-evidence"), "{t}");
    }
    d.check("def q : Prop := Q e");
    assert_eq!(d.check("axiom a : q").1[0].str("code"), Some("policy-rests-on-evidence"));
}

#[test]
fn the_folder_it_is_called_from_does_not_matter() {
    let d = Dir::new("cwd");
    std::fs::write(d.0.join("app"), "x").unwrap();
    d.check("axiom Ok : Prop\nevidence e : Ok by \"test -e app\" using \"app\" about \"app\"\ngoal g : Ok");
    d.lunna(&["seal"]);
    let ledger = d.0.join("lunna.ledger");
    let away = |args: &[&str]| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_lunna"));
        c.args(args).arg("--ledger").arg(&ledger).current_dir("/").output().unwrap().status.code()
    };
    assert_eq!(away(&["run", "e"]), Some(0));
    d.check("theorem g : Ok := e");
    assert_eq!(away(&["status"]), Some(0));
}

/// What a folder's fingerprint is made of can be written into a file.
#[test]
fn a_folder_and_a_file_are_never_taken_for_each_other() {
    let d = Dir::new("swap");
    let put = |path: &str, bytes: &[u8]| std::fs::write(d.0.join(path), bytes).unwrap();
    let make = |path: &str| {
        std::fs::create_dir_all(d.0.join(path)).unwrap();
        put(&format!("{path}/a.sh"), b"exit 1");
    };
    make("test/cases");
    make("app/lib");
    d.check(
        "axiom Ok : Prop\naxiom Fine : Prop\n\
         evidence e : Ok by \"test -f test/cases || sh test/cases/a.sh\" using \"test\"\n\
         evidence f : Fine by \"true\" about \"app\"",
    );
    d.lunna(&["seal"]);
    assert_eq!(d.lunna(&["run", "e"]).1[0].str("code"), Some("command-failed"));
    assert_eq!(d.lunna(&["run", "f"]).0, 0);

    let hash = lunna::sha256::hex(b"exit 1");
    let swap = |path: &str, text: &[u8]| {
        std::fs::remove_dir_all(d.0.join(path)).unwrap();
        put(path, text);
    };
    // The text that made the hash of a folder up to 0.19.0, and the one that does now.
    let old = format!(r#"[{{"path":"a.sh","sha256":"{hash}"}}]"#);
    for text in [old, format!("a.sh\0{hash}\0")] {
        swap("test/cases", text.as_bytes());
        assert_eq!(d.lunna(&["run", "e"]).1.last().unwrap().str("code"), Some("pinned-file-changed"));
        std::fs::remove_file(d.0.join("test/cases")).unwrap();
        make("test/cases");
    }
    swap("app/lib", format!("a.sh\0{hash}\0").as_bytes());
    assert_eq!(d.lunna(&["status"]).1[0].str("verdict"), Some("expired"));
}

#[cfg(target_os = "linux")]
#[test]
fn names_that_only_look_the_same_differ() {
    use std::os::unix::ffi::OsStrExt;
    let d = Dir::new("names");
    std::fs::create_dir(d.0.join("app")).unwrap();
    let file = |byte: u8| d.0.join("app").join(std::ffi::OsStr::from_bytes(&[b'x', byte]));
    std::fs::write(file(0xfe), "one").unwrap();
    d.check("axiom Ok : Prop\nevidence e : Ok by \"true\" about \"app\"");
    assert_eq!(d.lunna(&["run", "e"]).0, 0);
    std::fs::rename(file(0xfe), file(0xff)).unwrap();
    assert_eq!(d.lunna(&["status"]).1[0].str("verdict"), Some("expired"));
}

/// Reading a pipe would never end.
#[test]
fn a_pipe_among_the_files_keeps_nobody_waiting() {
    let d = Dir::new("pipe");
    std::fs::create_dir(d.0.join("app")).unwrap();
    d.check("axiom Ok : Prop\nevidence e : Ok by \"true\" about \"app\"");
    assert_eq!(d.lunna(&["run", "e"]).0, 0);
    assert!(Command::new("mkfifo").arg(d.0.join("app/pipe")).status().unwrap().success());
    assert_eq!(d.lunna(&["status"]).1[0].str("verdict"), Some("expired"));
    assert_eq!(d.lunna(&["run", "e"]).1[0].str("code"), Some("subject-missing"));
}

#[test]
fn a_test_that_is_changed_after_the_pass_ends_it() {
    let d = Dir::new("later");
    let put = |s: &str| std::fs::write(d.0.join("t.sh"), s).unwrap();
    put("exit 0");
    d.check("axiom Ok : Prop\nevidence e : Ok by \"sh t.sh\" using \"t.sh\"\ngoal g : Ok");
    d.lunna(&["seal"]);
    let finish = || (d.lunna(&["run", "e"]).0, d.check("theorem g : Ok := e").0, d.lunna(&["status"]).0);
    assert_eq!(finish(), (0, 0, 0));
    put("true");
    let (code, r) = d.lunna(&["status"]);
    assert_eq!((code, r[0].str("verdict"), r[0].str("file_changed")), (1, Some("expired"), Some("t.sh")));
    assert_eq!(finish(), (1, 1, 1));
    put("exit 0");
    assert_eq!(finish(), (0, 0, 0));
}

/// What was in the ledger before the person came is frozen too, so `seal` shows it.
#[test]
fn a_seal_shows_what_it_freezes_and_comes_only_once() {
    let d = Dir::new("shown");
    d.check("axiom Safe : Prop\naxiom Nat : Safe\ntheorem t : Safe := Nat");
    d.check(POLICY);
    let (code, first) = d.lunna(&["seal"]);
    assert_eq!((code, first[0].str("verdict")), (0, Some("sealed")));
    assert_eq!(
        first[0].get("freezes").unwrap().to_string(),
        "[\"axiom Safe : Prop\",\"axiom Nat : Safe\",\"axiom Tested : Prop\",\"axiom rule : Tested -> Safe\",\
         \"evidence tested : Tested by \\\"cat log; test -e fixed\\\"\",\"goal safe : Safe\"]"
    );
    d.check("theorem more : Safe := Nat");
    let ledger = d.ledger();
    let (code, again) = d.lunna(&["seal"]);
    assert_eq!((code, again[0].str("verdict")), (0, Some("unchanged")));
    for key in ["anchor", "freezes"] {
        assert_eq!(again[0].get(key), first[0].get(key));
    }
    assert_eq!(d.ledger(), ledger);
}

/// As with `lunna check FILE | head`: who reads the answers doesn't decide what is recorded.
#[test]
fn an_answer_that_nobody_reads_changes_nothing() {
    let d = Dir::new("unread");
    std::fs::write(d.0.join("x.lunna0"), POLICY).unwrap();
    let call = |args: &[&str]| {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let out = Command::new(env!("CARGO_BIN_EXE_lunna")).args(args).current_dir(&d.0).stdout(writer).output().unwrap();
        (out.status.code(), String::from_utf8(out.stderr).unwrap())
    };
    for args in [&["check", "x.lunna0"][..], &["seal"], &["replay"], &["help"]] {
        assert_eq!(call(args), (Some(0), String::new()), "{args:?}");
    }
    assert_eq!(d.ledger().lines().count(), 6);
}

#[test]
fn what_it_cannot_read_is_a_wrong_call() {
    use std::os::unix::ffi::OsStrExt;
    let d = Dir::new("wrong");
    std::fs::write(d.0.join("x.lunna0"), "import Nat.add_comm from Init").unwrap();
    for (args, why) in [(&[&b"check"[..], b"\xff.lunna0"][..], "not UTF-8"), (&[b"check", b"x.lunna0"], "--library FOLDERS"), (&[b"find", b"Init", b"add"], "--library FOLDERS")] {
        let mut c = Command::new(env!("CARGO_BIN_EXE_lunna"));
        let args = args.iter().map(|a| std::ffi::OsStr::from_bytes(a));
        let out = c.args(args).env_remove("LUNNA_LIBRARY").current_dir(&d.0).output().unwrap();
        assert_eq!((out.status.code(), out.stdout), (Some(2), vec![]));
        assert!(String::from_utf8_lossy(&out.stderr).contains(why));
    }
    assert!(!d.0.join("lunna.ledger").exists());
}
