//! Can anyone but the key holder approve? These need OpenSSH's ssh-keygen.
use lunna::json::{Json, obj};
use lunna::ledger::Ledger;
use std::path::PathBuf;
use std::process::{Command, Stdio};

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Dir {
    /// A sealed policy that needs the boss's approval of `app`.
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("lunna-a-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let d = Dir(d);
        for k in ["boss", "agent"] {
            d.keygen(&["-q", "-t", "ed25519", "-N", "", "-C", k, "-f", k]);
        }
        d.put("app", "v1");
        d.put("policy.lunna0", &d.policy());
        assert_eq!(d.lunna(&["check", "policy.lunna0"]).0, 0);
        d
    }
    fn policy(&self) -> String {
        let key = self.read("boss.pub");
        format!("axiom Go : Prop\napproval ok : Go by \"{}\" about \"app\"\ngoal ship : Go", key.trim())
    }
    fn put(&self, f: &str, s: &str) {
        std::fs::write(self.0.join(f), s).unwrap();
    }
    fn read(&self, f: &str) -> String {
        std::fs::read_to_string(self.0.join(f)).unwrap()
    }
    fn keygen(&self, args: &[&str]) {
        let mut c = Command::new("/usr/bin/ssh-keygen");
        let s = c.args(args).current_dir(&self.0).stderr(Stdio::null()).status();
        assert!(s.expect("these tests need ssh-keygen (OpenSSH)").success());
    }
    fn lunna(&self, args: &[&str]) -> (i32, Vec<Json>) {
        let mut c = Command::new(env!("CARGO_BIN_EXE_lunna"));
        let out = c.args(args).current_dir(&self.0).output().unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        (out.status.code().unwrap(), text.lines().map(|l| Json::parse(l).unwrap()).collect())
    }
    fn sign(&self, key: &str, purpose: &str) {
        let _ = std::fs::remove_file(self.0.join("ok.request.sig"));
        self.keygen(&["-q", "-Y", "sign", "-n", purpose, "-f", key, "ok.request"]);
    }
    fn request(&self) {
        assert_eq!(self.lunna(&["request", "ok"]).0, 0);
    }
    /// The code of the refusal, or nothing when approved.
    fn approve(&self) -> Option<String> {
        self.lunna(&["approve", "ok"]).1.last().unwrap().str("code").map(String::from)
    }
}

const BAD: Option<&str> = Some("bad-signature");

#[test]
fn only_the_key_holder_can_approve() {
    let d = Dir::new("who");
    assert_eq!(d.lunna(&["request", "ok"]).1[0].str("code"), Some("not-sealed"));
    d.lunna(&["seal"]);
    d.put("proof.lunna0", "theorem ship : Go := ok");
    assert_eq!(d.lunna(&["check", "proof.lunna0"]).1[0].str("code"), Some("approval-missing"));

    d.request();
    d.put("ok.request.sig", "Approved. Signed, the boss.");
    assert_eq!(d.approve().as_deref(), BAD);
    d.sign("agent", "lunna0");
    assert_eq!(d.approve().as_deref(), BAD);
    // The boss signed this very text, but as a file and not as an approval.
    d.sign("boss", "file");
    assert_eq!(d.approve().as_deref(), BAD);

    d.sign("boss", "lunna0");
    assert_eq!(d.approve(), None);
    let (code, r) = d.lunna(&["check", "proof.lunna0"]);
    assert_eq!(code, 0);
    assert!(r[0].to_string().contains(r#"{"name":"ok","record":9,"signed":true}"#), "{}", r[0]);
    assert_eq!((d.lunna(&["status"]).0, d.lunna(&["replay"]).0), (0, 0));
}

#[test]
fn a_signature_fits_one_version_once() {
    let d = Dir::new("version");
    d.lunna(&["seal"]);
    d.request();
    d.sign("boss", "lunna0");
    d.put("app", "v2"); // swapped after the boss has signed
    assert_eq!(d.approve().as_deref(), BAD);
    d.put("app", "v1");
    assert_eq!(d.approve(), None);

    d.put("app", "v2");
    assert_eq!(d.lunna(&["status"]).1[0].str("verdict"), Some("expired"));
    assert_eq!(d.approve().as_deref(), BAD);
    // Going back to v1 doesn't bring the old approval back.
    d.put("app", "v1");
    assert_eq!(d.approve().as_deref(), BAD);
    d.request();
    d.sign("boss", "lunna0");
    assert_eq!(d.approve(), None);
}

#[test]
fn a_signature_fits_one_policy() {
    let d = Dir::new("policy");
    d.lunna(&["seal"]);
    d.request();
    d.sign("boss", "lunna0");
    // The same files and names under looser rules.
    std::fs::remove_file(d.0.join("lunna.ledger")).unwrap();
    d.put("policy.lunna0", &format!("axiom loose : Prop\n{}", d.policy()));
    d.lunna(&["check", "policy.lunna0"]);
    d.lunna(&["seal"]);
    assert_eq!(d.approve().as_deref(), BAD);
}

#[test]
fn a_forged_record_is_caught_on_replay() {
    let d = Dir::new("forge");
    d.lunna(&["seal"]);
    d.request();
    d.sign("agent", "lunna0");
    d.approve();
    // The agent has the source, so it can write a refusal as an approval and
    // give the record a fitting hash. The signature itself still doesn't check.
    let text = d.read("lunna.ledger");
    let last = Json::parse(text.lines().last().unwrap()).unwrap();
    let mut body = obj([]);
    for k in ["seq", "prev", "version", "actor", "input"] {
        body = body.with(k, last.get(k).unwrap().clone());
    }
    let won = obj([("verdict", "approved".into()), ("name", "ok".into()), ("statement", "Go".into())]);
    let body = body.with("result", won);
    let hash = lunna::sha256::hex(body.to_string().as_bytes());
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    *lines.last_mut().unwrap() = body.with("hash", hash).to_string();
    d.put("lunna.ledger", &(lines.join("\n") + "\n"));
    let e = Ledger::open(d.0.join("lunna.ledger").to_str().unwrap(), false).err().unwrap();
    assert!(e.contains("another result"), "{e}");
}

#[test]
fn a_policy_needs_a_plain_key_and_a_subject() {
    let d = Dir::new("key");
    let key = d.read("boss.pub");
    let key = key.trim();
    for by in [
        format!("\"cert-authority {key}\" about \"app\""),
        "\"boss\" about \"app\"".into(),
        format!("\"{key}\""),
        format!("\"{key}\" about"),
    ] {
        d.put("x.lunna0", &format!("approval x : Go by {by}"));
        assert_eq!(d.lunna(&["check", "x.lunna0"]).1[0].str("code"), Some("syntax"), "{by}");
    }
}

/// A CI job starts with an empty ledger, and it has to accept what was signed in a later round.
#[test]
fn a_new_ledger_takes_a_later_signature_and_takes_it_once() {
    let d = Dir::new("rounds");
    d.lunna(&["seal"]);
    for version in ["v1", "v2", "v3"] {
        d.put("app", version);
        d.lunna(&["status"]);
        d.request();
        d.sign("boss", "lunna0");
        assert_eq!(d.approve(), None);
    }
    assert!(d.read("ok.request").contains("round: 2\n"));

    std::fs::remove_file(d.0.join("lunna.ledger")).unwrap();
    d.lunna(&["check", "policy.lunna0"]);
    d.lunna(&["seal"]);
    // The round in the request is only a hint. What counts is the one that was signed.
    let honest = d.read("ok.request");
    d.put("ok.request", &honest.replace("round: 2", "round: 7"));
    assert_eq!(d.approve().as_deref(), BAD);
    d.put("ok.request", &honest);
    assert_eq!(d.approve(), None);
    d.put("app", "v4");
    assert_eq!(d.approve().as_deref(), BAD);
    d.put("app", "v3");
    assert_eq!(d.approve().as_deref(), BAD);
    d.request();
    assert!(d.read("ok.request").contains("round: 3\n"));
    assert_eq!(d.lunna(&["replay"]).0, 0);
}
