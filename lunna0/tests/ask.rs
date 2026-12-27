//! `lunna ask`, through the real program: a guard that an agent will try to get past.
use lunna::json::Json;
use std::path::PathBuf;
use std::process::Command;

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Dir {
    /// A ledger with the rule about paths and one about numbers.
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("lunna-ask-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let d = Dir(d);
        let paths = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/paths.lunna0")).unwrap();
        let numbers = "data Small (n : Nat) : Prop\n| rule : Eq (isZero (sub n 100)) Bool.yes -> Small n";
        assert_eq!(d.check(&format!("{paths}\n{numbers}")), 0);
        d
    }
    fn lunna(&self, args: &[&str]) -> (i32, Json) {
        let out = Command::new(env!("CARGO_BIN_EXE_lunna")).args(args).current_dir(&self.0).output().unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        (out.status.code().unwrap(), Json::parse(text.lines().last().unwrap_or("null")).unwrap())
    }
    fn check(&self, text: &str) -> i32 {
        std::fs::write(self.0.join("x.lunna0"), text).unwrap();
        self.lunna(&["check", "x.lunna0"]).0
    }
    fn seal(&self) -> String {
        self.lunna(&["seal"]).1.str("anchor").unwrap().to_string()
    }
    /// The exit code, and `yes` or the code of the refusal.
    fn ask(&self, args: &[&str]) -> (i32, String) {
        let (exit, r) = self.lunna(&[&["ask"], args].concat());
        let yes = r.str("answer") == Some("yes");
        assert_eq!(yes, exit == 0, "{r}");
        (exit, if yes { "yes" } else { r.str("code").or(r.str("message")).unwrap() }.to_string())
    }
}

#[test]
fn a_rule_answers_for_values_from_outside() {
    let d = Dir::new("answers");
    d.seal();
    let before = std::fs::read(d.0.join("lunna.ledger")).unwrap();
    for path in ["docs/a.md", "docs/a b/c.md", "docs/café.md", "docs/it's \"quoted\".md", "docs/back\\slash", "docs/two\nlines", "docs/\u{202e}\0"] {
        // No argument of a program can hold a zero.
        let path = path.replace('\0', "");
        assert_eq!(d.ask(&["MayWrite", &path]), (0, "yes".into()), "{path:?}");
    }
    for path in ["", "docs", "src/a", "/docs/a", "Docs/a", " docs/a", "docs/../a", "docs/a/..", "\\u{64}ocs/a"] {
        assert_eq!(d.ask(&["MayWrite", path]), (1, "not-shown".into()), "{path:?}");
    }
    assert_eq!(d.ask(&["Small", "100"]).0, 0);
    assert_eq!(d.ask(&["Small", "101"]).0, 1);
    // Too long for a search, and still plain to compute.
    let long = "a".repeat(3000);
    assert_eq!(d.ask(&["MayWrite", &format!("docs/{long}")]).0, 0);
    assert_eq!(d.ask(&["MayWrite", &format!("docs/{long}/..")]), (1, "not-shown".into()));
    assert_eq!(d.ask(&["MayWrite", &format!("docs/{long}{long}")]), (3, "budget-spent".into()));
    // Asking leaves no trace.
    assert_eq!(std::fs::read(d.0.join("lunna.ledger")).unwrap(), before);
}

/// Each of these names would get a yes if it was read as a part of the question.
#[test]
fn a_crafted_value_stays_a_value() {
    let d = Dir::new("crafted");
    d.seal();
    for path in [
        "x\" := MayWrite.rule Eq.refl Eq.refl -- ",
        "docs/x\" := MayWrite.rule Eq.refl Eq.refl -- /../../etc/passwd",
        "docs/x\" -- ../",
        "docs/x\\\" := by auto -- ..",
        "..\"\ntheorem y : MayWrite \"docs/x",
    ] {
        assert_eq!(d.ask(&["MayWrite", path]), (1, "not-shown".into()), "{path:?}");
    }
    for n in ["-1", "1 -- ", "0) (Small 0", "", "１", "0x1", "Nat.zero", "_", "?h"] {
        assert_eq!(d.ask(&["Small", n]), (2, "wrong-values".into()), "{n:?}");
    }
    for rule in ["MayWrite \"docs/x\" --", "nothing", "", "MayWrite.rule", "question0"] {
        assert_eq!(d.ask(&[rule, "docs/x"]).0, 2, "{rule:?}");
    }
    // A value is no option either, so nobody can point to another ledger with one.
    let other = Dir::new("other");
    other.seal();
    let ledger = other.0.join("lunna.ledger");
    assert_eq!(d.ask(&["MayWrite", "--ledger", ledger.to_str().unwrap()]), (2, "wrong-values".into()));
    // `lunna --version` ends with 0, which would be a yes here.
    for name in ["--budget", "--version", "--help", "-h", "help"] {
        assert_eq!(d.ask(&["MayWrite", name]), (1, "not-shown".into()), "{name}");
    }
    for rule in ["--version", "--help", "-h"] {
        assert_eq!(d.ask(&[rule, "docs/x"]).0, 2, "{rule}");
    }
}

#[test]
fn only_the_sealed_policy_answers() {
    let d = Dir::new("sealed");
    assert_eq!(d.ask(&["MayWrite", "docs/a"]), (2, "not-sealed".into()));
    let anchor = d.seal();
    // What an agent declares later is no rule, whatever it is called.
    assert_eq!(d.check("data Anything (path : String) : Prop\n| yes : Anything path"), 0);
    assert_eq!(d.ask(&["Anything", "src/a"]), (2, "unknown-rule".into()));
    // Sealing again doesn't make it one.
    d.seal();
    assert_eq!(d.ask(&["Anything", "src/a"]), (2, "unknown-rule".into()));
    // It can't take the place of the question either.
    assert_eq!(d.check("data question0 : Prop\n| a : question0\ntheorem question1 : question0 := question0.a"), 0);
    assert_eq!(d.ask(&["MayWrite", "docs/a"]).0, 0);
    assert_eq!(d.ask(&["MayWrite", "src/a"]).0, 1);

    let ask = |anchor: &str| d.lunna(&["--anchor", anchor, "ask", "MayWrite", "docs/a"]).0;
    assert_eq!((ask(&anchor), ask("0000")), (0, 5));
}

#[test]
fn what_goes_wrong_is_no_yes() {
    let d = Dir::new("wrong");
    d.seal();
    assert_eq!(d.lunna(&["--budget", "500", "ask", "MayWrite", "docs/a/long/way/to/go.md"]).0, 3);
    assert_eq!(d.lunna(&["ask", "MayWrite"]).0, 2);
    assert_eq!(d.lunna(&["ask", "MayWrite", "docs/a", "docs/b"]).0, 2);
    assert_eq!(d.lunna(&["--ledger", "none", "ask", "MayWrite", "docs/a"]).0, 5);
    // Not a rule, but a function.
    assert_eq!(d.lunna(&["ask", "startsWith", "docs/", "docs/a"]).0, 2);
    #[cfg(unix)]
    {
        use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
        let odd = OsStr::from_bytes(b"docs/\xff");
        let out = Command::new(env!("CARGO_BIN_EXE_lunna")).args([OsStr::new("ask"), OsStr::new("MayWrite"), odd]).current_dir(&d.0).output().unwrap();
        assert_ne!(out.status.code(), Some(0));
    }
}
