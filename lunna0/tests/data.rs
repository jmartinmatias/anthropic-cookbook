//! Data types, their recursors, and universe levels.
mod common;
use common::{accept, declare, last, reject};
use lunna::engine::{DEFAULT_BUDGET, Engine};
use lunna::json::{Json, obj};
use lunna::syntax;

const START: &str = include_str!("../referee/start.lunna0");
const NAT: &str = "data Nat : Type\n| zero : Nat\n| succ : Nat -> Nat\n";

/// Judges a text after the shared start.
fn after(text: &str) -> String {
    format!("{START}\n{text}")
}
/// The numeral n.
fn num(n: usize) -> String {
    format!("{}Nat.zero{}", "(Nat.succ ".repeat(n), ")".repeat(n))
}

#[test]
fn recursors_compute() {
    let same = |a: &str, b: &str| format!("theorem t : Eq Nat ({a}) {b} := Eq.refl Nat {b}");
    accept(&after(&same(&format!("add {} {}", num(3), num(4)), &num(7))));
    accept(&after(&same(&format!("mul {} {}", num(3), num(4)), &num(12))));
    reject("type-mismatch", &after(&same(&format!("add {} {}", num(3), num(4)), &num(8))));
    accept(&after(&same("length Bool (List.cons Bool Bool.no (List.nil Bool))", &num(1))));
    // Through a function field, and with an index.
    accept(&after(
        "def T : Type := Tree Bool (fun (b : Bool) => If b)\n\
         def depth (t : T) : Nat := Tree.rec Bool (fun (b : Bool) => If b) (fun (t : T) => Nat)\n\
           (fun (b : Bool) (f : If b -> T) (ih : If b -> Nat) => Nat.succ Nat.zero) t\n\
         theorem t (f : If Bool.no -> T) : Eq Nat (depth (Tree.node Bool (fun (b : Bool) => If b) Bool.no f)) (Nat.succ Nat.zero) :=\n\
           Eq.refl Nat (Nat.succ Nat.zero)",
    ));
}

#[test]
fn induction_proves_what_computing_cannot() {
    reject("type-mismatch", &after("theorem t (n : Nat) : Eq Nat (add Nat.zero n) n := Eq.refl Nat n"));
    // `zero_add` in the start file is the proof by induction. Its step can't be skipped.
    reject(
        "type-mismatch",
        &after("theorem t (n : Nat) : Eq Nat (add Nat.zero n) n := Nat.rec (fun (n : Nat) => Eq Nat (add Nat.zero n) n)\n (Eq.refl Nat Nat.zero) (fun (k : Nat) (ih : Eq Nat (add Nat.zero k) k) => ih) n"),
    );
}

#[test]
fn a_type_that_takes_itself_is_refused() {
    // With this one, `mk (fun x => match x with mk f => f x)` proves False.
    let f = "data False : Prop\n";
    reject("not-positive", &format!("{f}data Bad : Type\n| mk : (Bad -> False) -> Bad"));
    reject("not-positive", &format!("{f}data Bad : Prop\n| mk : ((Bad -> False) -> False) -> Bad"));
    // Hidden behind a definition.
    reject("not-positive", &format!("{f}def Not (A : Type) : Type := A -> Prop\ndata Bad : Type\n| mk : Not Bad -> Bad"));
    // Not wrong, but not supported yet.
    reject("not-positive", &after("data Rose : Type\n| mk : List Rose -> Rose"));
    accept(&format!("{NAT}data Tree : Type\n| leaf : Tree\n| node : (Nat -> Tree) -> Tree"));
}

#[test]
fn a_field_must_fit_its_universe() {
    reject("universe-too-small", "data Box : Type\n| mk : Type -> Box");
    accept("data Box : Type 1\n| mk : Type -> Box");
    reject("universe-too-small", "data Box {u} : Type u\n| mk : Type u -> Box");
    reject("universe-too-small", "data Pair {u, v} (A : Type u) (B : Type v) : Type u\n| mk : A -> B -> Pair A B");
    accept("data Pair {u, v} (A : Type u) (B : Type v) : Type {max u v}\n| mk : A -> B -> Pair A B");
    // A statement may speak about anything.
    accept("data Any : Prop\n| mk : (A : Type 5) -> A -> Any");
}

#[test]
fn a_proof_does_not_tell_which_case_it_is() {
    // Otherwise two proofs of one statement could be told apart.
    let pick = |motive: &str| format!("def f (o : Or True True) : {motive} := Or.rec True True (fun (o : Or True True) => {motive})");
    accept(&after(&format!("{} (fun (p : True) => p) (fun (p : True) => p) o", pick("True"))));
    reject("type-mismatch", &after(&format!("{} (fun (p : True) => Bool.no) (fun (p : True) => Bool.yes) o", pick("Bool"))));
    // Nor the witness of `Exists`.
    reject("type-mismatch", &after("def f (P : Nat -> Prop) (e : Exists Nat P) : Nat := Exists.rec Nat P (fun (e : Exists Nat P) => Nat) (fun (n : Nat) (p : P n) => n) e"));
    // From False, all follows.
    accept(&after("def f {u} (A : Sort u) (h : False) : A := False.rec (fun (h : False) => A) h"));
}

#[test]
fn malformed_data_is_refused_and_leaves_nothing_behind() {
    reject("not-a-data-type", &format!("{NAT}data T : Nat -> Nat"));
    reject("wrong-result", &format!("{NAT}data T : Type\n| mk : Nat"));
    reject("wrong-result", "data T (A : Type) : Type\n| mk : T (A -> A)");
    // The parameter itself, although x and y are equal as proofs.
    reject("wrong-result", "axiom P : Prop\ndata T (x : P) : Prop\n| mk : (y : P) -> T y");
    reject("not-positive", "axiom P : Prop\ndata T (x : P) : Prop\n| mk : (y : P) -> T y -> T x");
    accept("axiom P : Prop\ndata T : P -> Prop\n| mk : (y : P) -> T y");
    // A constructor's form is written out, also where computing would give it.
    reject("wrong-result", &format!("{NAT}data T : Type\n| mk : (fun (n : Nat) => Nat -> T) Nat.zero"));
    // The form of the type itself may have a name.
    accept(&format!("{NAT}def Family : Type 1 := Nat -> Type\ndata T : Family\n| mk : (n : Nat) -> T n"));
    reject("name-taken", "data T : Type\n| mk : T\n| mk : T");
    reject("name-taken", "data T : Type\n| rec : T");
    reject("name-taken", "axiom T.mk : Prop\ndata T : Type\n| mk : T");
    reject("name-taken", "goal T.mk : Prop\ndata T : Type\n| mk : T");
    reject("name-taken", "goal T.rec : Prop\ndata T : Type\n| mk : T");
    reject("name-taken", "data T : Type\n| mk : T\naxiom T.mk : Prop");
    accept("data T : Type\n| mk : Type -> T\ndata T : Type\n| mk : T\ndef a : T := T.mk");
}

#[test]
fn what_uses_a_broken_type_points_at_it() {
    let r = last("data T : Type\n| mk : Type -> T\ndef x : T := T.mk Prop");
    assert_eq!((r.str("code"), r.str("root"), r.str("root_code")), (Some("blocked"), Some("T"), Some("universe-too-small")), "{r}");
    // The first missing name may be a part.
    let r = last("data T : Type\n| mk : Type -> T\naxiom P : Prop\ntheorem x : P := T.mk Prop");
    assert_eq!((r.str("code"), r.str("root")), (Some("blocked"), Some("T")), "{r}");
}

#[test]
fn errors_in_constructors_have_a_position() {
    let r = last("data T (A : Type) : Type\n| one : T A\n| two : A -> (T A -> A) -> T A");
    assert_eq!((r.str("code"), r.num("line"), r.num("column")), (Some("not-positive"), Some(3), Some(14)), "{r}");
}

#[test]
fn levels_are_checked() {
    accept("def id {u} (A : Sort u) (a : A) : A := a\ndef x : Prop -> Prop := id Prop");
    accept("def id {u} (A : Sort u) (a : A) : A := a\ndef x : Prop -> Prop := id {1} Prop");
    reject("type-mismatch", "def id {u} (A : Sort u) (a : A) : A := a\ndef x : Prop -> Prop := id {2} Prop");
    reject("type-mismatch", "def up {u} (A : Type u) : Type {u+1} := A");
    reject("type-mismatch", "def T {u} : Type u := Type u");
    accept("def T {u} : Type {u+1} := Type u");
    accept("def F {u, v} (A : Type u) (B : Type v) : Type {max u v} := A -> B");
    accept("def F {u, v} (A : Type u) (B : Type v) : Type {max v u v} := A -> B".replace("max v u v", "max (max v u) v").as_str());
    accept("def F {u} (A : Sort u) (P : A -> Prop) : Prop := (a : A) -> P a");
    reject("unknown-name", "def T : Type 1 := Type w");
    for bad in [
        "def T {u, u} : Type 1 := Type",
        "def T {max} : Type 1 := Type",
        "def T {u} (u : Prop) : Prop := u",
        "def T : Type 1 := Sort",
        "axiom a : Prop\naxiom b : a {1}",
        "axiom a : Prop\naxiom f : (x : Prop) -> x {1}",
        "evidence e {u} : Prop by \"true\"",
        "def T : Type 3000 := Type 2999",
    ] {
        reject("syntax", bad);
    }
}

/// An agent could otherwise prove a weaker claim: the same words for one level only.
#[test]
fn a_goal_keeps_its_levels() {
    let goal = "goal g {u} : (A : Type u) -> A -> A\n";
    accept(&format!("{goal}def g {{u}} (A : Type u) (a : A) : A := a"));
    reject("goal-changed", &format!("{goal}def g (A : Type) (a : A) : A := a"));
    reject("goal-changed", &format!("{goal}def g {{v}} (A : Type v) (a : A) : A := a"));
    reject("goal-changed", &format!("{goal}def g {{u}} (A : Type) (a : A) : A := a"));
}

#[test]
fn printed_text_reads_back() {
    let mut e = Engine::default();
    let mut statements = vec![];
    for (_, s) in syntax::split(START) {
        let r = declare(&mut e, &s, DEFAULT_BUDGET);
        let head = s.split(|c: char| !(c.is_alphanumeric() || "_{}, ".contains(c))).next().unwrap();
        let levels = head.split_once('{').map(|(_, l)| format!("{{{}", l.split_once('}').unwrap().0) + "}").unwrap_or_default();
        statements.push((levels.clone(), r.str("statement").unwrap().to_string()));
        for g in match r.get("gives") { Some(Json::List(l)) => l.clone(), _ => vec![] } {
            let Json::Str(g) = g else { panic!() };
            let (name, statement) = g.split_once(" : ").unwrap();
            // The recursor has one level more, in front, if it can make data.
            let more = if name.ends_with(".rec") && statement.contains("Sort v") {
                let new = if statement.contains("Sort v1") { "v1" } else { "v" };
                if levels.is_empty() { format!("{{{new}}}") } else { levels.replacen('{', &format!("{{{new}, "), 1) }
            } else {
                levels.clone()
            };
            statements.push((more, statement.into()));
        }
    }
    assert!(statements.len() > 50);
    for (i, (levels, s)) in statements.iter().enumerate() {
        let r = declare(&mut e, &format!("axiom a{i} {levels} : {s}"), DEFAULT_BUDGET);
        assert_eq!(r.str("statement"), Some(s.as_str()), "{r}");
    }
}

/// A sealed policy stops new assumptions. A data type is none.
#[test]
fn data_can_be_added_after_the_seal() {
    let mut e = Engine::default();
    declare(&mut e, "axiom A : Type", DEFAULT_BUDGET);
    e.apply(&obj([("op", "seal".into())])).unwrap();
    let r = declare(&mut e, "data B : Type\n| mk : A -> B", DEFAULT_BUDGET);
    assert_eq!(r.get("rests_on").unwrap().to_string(), r#"{"axioms":["A"],"evidence":[]}"#, "{r}");
    assert_eq!(declare(&mut e, "axiom C : Type", DEFAULT_BUDGET).str("code"), Some("sealed"));
}

/// Each step doubles the level, so written out it would have 2^60 parts.
#[test]
fn exploding_levels_end_in_a_limit() {
    let mut s = String::from("def f0 {u} : Type {u+1} := Type u\n");
    for i in 1..60 {
        s += &format!("def f{i} {{u}} : Type _ := f{} {{max (u+1) (u+2)}}\n", i - 1);
    }
    let start = std::time::Instant::now();
    let r = last(&(s + "def g : Type _ := f59 {0}"));
    assert_ne!(r.str("verdict"), None);
    assert!(start.elapsed().as_secs() < 20);
}
