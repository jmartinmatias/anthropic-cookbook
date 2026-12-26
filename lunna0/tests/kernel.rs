//! What must be accepted, and above all what must not.
use lunna::engine::{DEFAULT_BUDGET, Engine};
use lunna::json::{Json, obj};
use lunna::kernel::{Env, Failure, Kind, Node, Term};
use lunna::{sha256, syntax};

const LOGIC: &str = include_str!("../examples/logic.lunna0");

fn declare(e: &mut Engine, source: &str, budget: u64) -> Json {
    e.apply(&obj([
        ("op", "declare".into()),
        ("source", source.into()),
        ("budget", budget.into()),
    ]))
    .unwrap()
}

/// Judges a text and returns the last result.
fn last(text: &str) -> Json {
    let mut e = Engine::default();
    let all: Vec<Json> =
        syntax::split(text).iter().map(|(_, s)| declare(&mut e, s, DEFAULT_BUDGET)).collect();
    all.last().unwrap().clone()
}

#[track_caller]
fn accept(text: &str) {
    let r = last(text);
    assert_eq!(r.str("verdict"), Some("admitted"), "{r}");
}

#[track_caller]
fn reject(code: &str, text: &str) {
    let r = last(text);
    assert_eq!((r.str("verdict"), r.str("code")), (Some("rejected"), Some(code)), "{r}");
}

#[test]
fn the_logic_example_needs_no_axiom() {
    let mut e = Engine::default();
    for (_, s) in syntax::split(LOGIC) {
        let r = declare(&mut e, &s, DEFAULT_BUDGET);
        assert_eq!(r.str("verdict"), Some("admitted"), "{r}");
        assert_eq!(r.get("rests_on").unwrap().to_string(), r#"{"axioms":[],"evidence":[]}"#);
    }
}

#[test]
fn universes_are_layered() {
    accept("def T : Type 1 := Type");
    accept("def T : Type := Prop");
    reject("type-mismatch", "def T : Type := Type");
    reject("type-mismatch", "def T : Type 1 := Type 1");
    // A Prop may speak about all Props. A Type may not speak about all Types.
    accept("def F : Prop := (P : Prop) -> P");
    reject("type-mismatch", "def F : Type := (A : Type) -> A");
    accept("def F : Type 1 := (A : Type) -> A");
}

#[test]
fn false_has_no_easy_proof() {
    let f = "def False : Prop := (P : Prop) -> P\n";
    reject("self-reference", &format!("{f}theorem bad : False := bad"));
    reject("type-mismatch", &format!("{f}theorem bad : False := fun (P : Prop) => P"));
    reject("type-mismatch", &format!("{f}theorem bad : False := False"));
    reject("not-a-function", &format!("{f}theorem bad : False := False False"));
    reject("type-mismatch", &format!("{f}theorem bad : False := fun (P : False) => P"));
    // Russell-style self-application has no type.
    reject("not-a-function", "def w : Prop := fun (x : Prop) => x x");
}

#[test]
fn substitution_does_not_capture() {
    // Under `fun (y : A)`, applying (fun x y => x) to the outer y must not
    // turn into the inner y.
    let p = "axiom A : Type\naxiom a : A\naxiom b : A\naxiom P : A -> Prop\n\
             def K : A -> A -> A := fun (x y : A) => x\n";
    accept(&format!("{p}axiom h : P a\ntheorem t : P (K a b) := h"));
    reject("type-mismatch", &format!("{p}axiom h : P b\ntheorem t : P (K a b) := h"));
    let q = "axiom Q : (A -> A -> A) -> Prop\naxiom h : Q (fun (y z : A) => y)\n";
    accept(&format!("{p}{q}theorem t : Q (fun (y : A) => (fun (x y : A) => x) y) := h"));
    reject("type-mismatch", &format!("{p}{q}theorem t : Q (fun (y : A) => (fun (x y : A) => y) y) := h"));
    // The type of an argument mentions an outer variable below other binders.
    accept("theorem t : (P : Prop) -> P -> (Q : Prop) -> Q -> P := fun (P : Prop) (p : P) (Q : Prop) (q : Q) => p");
    reject("type-mismatch", "theorem t : (P : Prop) -> P -> (Q : Prop) -> Q -> P := fun (P : Prop) (p : P) (Q : Prop) (q : Q) => q");
}

#[test]
fn conversion() {
    let p = "axiom A : Type\naxiom f : A -> A\naxiom Q : (A -> A) -> Prop\naxiom h : Q f\n";
    accept(&format!("{p}theorem eta : Q (fun (x : A) => f x) := h"));
    reject("type-mismatch", &format!("{p}theorem eta : Q (fun (x : A) => f (f x)) := h"));
    reject("type-mismatch", &format!("{p}theorem eta : Q (fun (x : A) => x) := h"));
}

#[test]
fn theorems_stay_shut_and_definitions_open() {
    let p = "axiom P : Prop\naxiom p : P\naxiom Q : P -> Prop\naxiom h : Q p\n";
    accept(&format!("{p}def d : P := p\ntheorem t : Q d := h"));
    reject("type-mismatch", &format!("{p}theorem d : P := p\ntheorem t : Q d := h"));
}

#[test]
fn statements_have_the_right_kind() {
    reject("not-a-proposition", "axiom A : Type\naxiom a : A\ntheorem t : A := a");
    reject("not-a-type", "axiom A : Type\naxiom a : A\naxiom b : a");
    reject("not-a-proposition", "evidence e : Type by \"true\"");
    reject("name-taken", "axiom A : Type\ndef A : Type := Prop");
}

#[test]
fn a_hole_gives_a_goal_and_is_never_admitted() {
    let r = last("theorem t : (P : Prop) -> P -> P := fun (P : Prop) (p : P) => ?gap");
    assert_eq!(r.str("verdict"), Some("incomplete"));
    assert_eq!(
        r.get("goals").unwrap().to_string(),
        r#"[{"hole":"gap","wanted":"P","have":["P : Prop","p : P"],"line":1,"column":63}]"#
    );
    // In a statement, and where a hole makes conversion lenient.
    let p = "axiom A : Type\naxiom P : A -> Prop\naxiom all : (a : A) -> P a\naxiom b : A\n";
    assert_eq!(last(&format!("{p}axiom x : P ?h")).str("verdict"), Some("incomplete"));
    assert_eq!(last(&format!("{p}theorem x : P b := all ?h")).str("verdict"), Some("incomplete"));
    assert_eq!(last(&format!("{p}goal x : P ?h")).str("verdict"), Some("incomplete"));
    reject("hole-without-type", "axiom t : ?h Prop");
}

#[test]
fn the_kernel_itself_refuses_bad_terms() {
    let prop = Term::new(Node::Sort(0));
    let mut env = Env::default();
    let loose = Term::new(Node::Var(0));
    let code = |r: Result<u64, Failure>| match r {
        Err(Failure::Rejected(r)) => r.code,
        _ => "not rejected",
    };
    assert_eq!(code(env.add("a", Kind::Axiom, &loose, None, 100)), "unbound-variable");
    assert_eq!(code(env.add("a", Kind::Def, &prop, None, 100)), "malformed-declaration");
    assert_eq!(code(env.add("a", Kind::Axiom, &prop, Some(&prop), 100)), "malformed-declaration");
    let ghost = Term::new(Node::Const("ghost".into()));
    assert_eq!(code(env.add("a", Kind::Axiom, &ghost, None, 100)), "unknown-name");
    let top = Term::new(Node::Sort(u32::MAX));
    assert!(matches!(env.add("a", Kind::Axiom, &top, None, 100), Err(Failure::Limit)));
    assert!(env.get("a").is_none());
}

/// Church numerals: 2 ^ (2 ^ (2 ^ 2)) and more is quick to write and huge to compute.
fn towers() -> String {
    let n = "axiom A : Type\ndef N : Type := (A -> A) -> A -> A\n\
        def two : N := fun (f : A -> A) (x : A) => f (f x)\n\
        def mul : N -> N -> N := fun (m n : N) (f : A -> A) => m (n f)\n";
    let mut s = String::from(n);
    s += "def p0 : N := two\n";
    for i in 1..40 {
        s += &format!("def p{i} : N := mul p{} p{}\n", i - 1, i - 1);
    }
    s + "axiom Q : N -> Prop\naxiom h : Q (mul p39 two)\ntheorem t : Q (mul two p39) := h"
}

#[test]
fn a_limit_is_not_a_rejection() {
    let work = || last(&towers());
    // This one needs the deep stack that main.rs also reserves.
    let r = std::thread::Builder::new().stack_size(1 << 30).spawn(move || work().to_string());
    let r = Json::parse(&r.unwrap().join().unwrap()).unwrap();
    assert_eq!((r.str("verdict"), r.str("code")), (Some("limit"), Some("budget-spent")), "{r}");
    let mut e = Engine::default();
    let t = "theorem t : (P : Prop) -> P -> P := fun (P : Prop) (p : P) => p";
    assert_eq!(declare(&mut e, t, 3).str("verdict"), Some("limit"));
    assert_eq!(declare(&mut e, t, 1000).str("verdict"), Some("admitted"));
}

#[test]
fn printed_statements_read_back() {
    for t in [
        "(P : Prop) -> (P -> P) -> P",
        "(A : Type) -> (B : A -> Type 1) -> (a : A) -> B a",
        "((P : Prop) -> P) -> (Prop -> Prop) -> Prop",
        "(x : Prop) -> (x : x) -> Prop",
    ] {
        let once = last(&format!("axiom a : {t}"));
        let once = once.str("statement").unwrap();
        let twice = last(&format!("goal g : {once}\naxiom a : {once}"));
        assert_eq!(twice.str("statement"), Some(once));
    }
    // A reused name must not make the printed text mean something else.
    let r = last("axiom a : (x : Prop) -> (x : x) -> Prop");
    assert_eq!(r.str("statement"), Some("(x : Prop) -> x -> Prop"));
}

#[test]
fn syntax_errors_stay_local() {
    let mut e = Engine::default();
    let text = "axiom A : Type\naxiom B : ((\naxiom c : A\ntheorem d : B := c\naxiom f : Nope";
    let r: Vec<Json> =
        syntax::split(text).iter().map(|(_, s)| declare(&mut e, s, DEFAULT_BUDGET)).collect();
    let codes: Vec<_> = r.iter().map(|r| r.str("code").unwrap_or("ok")).collect();
    assert_eq!(codes, ["ok", "syntax", "ok", "blocked", "unknown-name"]);
    assert_eq!(r[3].str("root"), Some("B"));
}

#[test]
fn hostile_text_is_refused_without_a_crash() {
    let deep = format!("axiom a : {}Prop{}", "(".repeat(50_000), ")".repeat(50_000));
    let worker = std::thread::Builder::new().stack_size(1 << 30);
    let r = worker.spawn(move || last(&deep).to_string()).unwrap().join().unwrap();
    assert!(r.contains("nested more than"));
    for s in ["axiom", "axiom a", "axiom a : (x", "axiom a : (x :", "axiom a : ?", "def a : Prop := \"x", "axiom é† : Prop", "axiom a : Type 99999999999", "\u{0}"] {
        assert_eq!(last(s).str("verdict"), Some("rejected"), "{s}");
    }
}

#[test]
fn sha256_and_json() {
    assert_eq!(sha256::hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert_eq!(sha256::hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    assert_eq!(
        sha256::hex(&vec![b'a'; 1_000_000]),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
    let j = obj([("a", "q\"\\\n\t\u{1b}é→".into()), ("b", Json::List(vec![Json::Null, (-3i64).into()]))]);
    assert_eq!(Json::parse(&j.to_string()).unwrap(), j);
    for bad in ["", "{", "[1,]", "{\"a\":1,\"a\":2}", "1 2", "\"\\é\"", "--1", "\"\\u12"] {
        assert!(Json::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn outside_laws_hold_and_their_broken_versions_do_not() {
    let laws = include_str!("uncode/level0.lunna0");
    let mut e = Engine::default();
    let mut proved = 0;
    for (line, s) in syntax::split(laws) {
        let r = declare(&mut e, &s, DEFAULT_BUDGET);
        assert_eq!(r.str("verdict"), Some("admitted"), "line {line}: {r}");
        proved += s.starts_with("theorem") as u32;
    }
    assert_eq!(proved, 1 + 19); // refl, then the laws
    for wrong in [
        // constant returns its input
        "theorem w : (A : Type) -> (c b : A) -> Eq A (constant A A c b) b := fun (A : Type) (c b : A) => refl A b",
        // flip changes nothing
        "theorem w : (A B : Type) -> (f : A -> A -> B) -> Eq (A -> A -> B) (flip A A B f) f := fun (A B : Type) (f : A -> A -> B) => refl (A -> A -> B) f",
        // order does not matter in compose
        "theorem w : (A : Type) -> (f g : A -> A) -> Eq (A -> A) (compose A A A f g) (compose A A A g f) := fun (A : Type) (f g : A -> A) => refl (A -> A) (compose A A A f g)",
        // every function is the identity
        "theorem w : (A : Type) -> (f : A -> A) -> Eq (A -> A) f (id A) := fun (A : Type) (f : A -> A) => refl (A -> A) f",
    ] {
        let r = declare(&mut e, wrong, DEFAULT_BUDGET);
        assert_eq!(r.str("code"), Some("type-mismatch"), "{r}");
    }
}
