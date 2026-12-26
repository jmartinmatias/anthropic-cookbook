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

    assert_eq!(d.lunna(&["run", "tested"]).0, 1);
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
