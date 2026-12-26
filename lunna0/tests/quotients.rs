//! Quotients: values that a relation connects count as the same.
mod common;
use common::{accept, declare, last, reject};
use lunna::engine::{DEFAULT_BUDGET, Engine};
use lunna::json::obj;
use lunna::syntax;

const START: &str = include_str!("../referee/start.lunna0");
/// Numbers that count as the same when both are even or both are odd.
const PARITY: &str = "
def alike2 (m n : Nat) : Prop := @Eq Bool (even m) (even n)
def Parity : Type := @Quot Nat alike2
def parity (n : Nat) : Parity := @Quot.mk Nat alike2 n
def is_even (p : Parity) : Bool := @Quot.lift Nat alike2 Bool even (fun (m n : Nat) (h : alike2 m n) => h) p
";

fn after(text: &str) -> String {
    format!("{START}\n{PARITY}\n{text}")
}

#[test]
fn a_function_goes_through_a_quotient() {
    accept(&after("theorem t : @Eq Bool (is_even (parity 6)) Bool.yes := @Eq.refl Bool Bool.yes"));
    reject("type-mismatch", &after("theorem t : @Eq Bool (is_even (parity 7)) Bool.yes := @Eq.refl Bool Bool.yes"));
    accept(&after("theorem t (n : Nat) : @Eq Bool (is_even (parity n)) (even n) := @Eq.refl Bool (even n)"));
    // An unknown value stays as it is.
    reject("type-mismatch", &after("theorem t (p : Parity) : @Eq Bool (is_even p) Bool.yes := @Eq.refl Bool Bool.yes"));
}

#[test]
fn a_function_that_tells_them_apart_does_not() {
    // 1 and 3 are alike, but not equal. Then `fun p => p` would prove 1 = 3.
    let r = last(&after("def number (p : Parity) : Nat := @Quot.lift Nat alike2 Nat (fun (n : Nat) => n) (fun (m n : Nat) (h : alike2 m n) => h) p"));
    assert_eq!((r.str("verdict"), r.str("code")), (Some("rejected"), Some("type-mismatch")), "{r}");
    // With a hole in its place, the goal says what is needed.
    let r = last(&after("def number (p : Parity) : Nat := @Quot.lift Nat alike2 Nat (fun (n : Nat) => n) ?same p"));
    assert!(r.to_string().contains("alike2 a b -> @Eq{1} Nat a b"), "{r}");
}

#[test]
fn that_they_are_equal_is_an_axiom() {
    // They have the same parity, but the kernel doesn't take them for equal by itself.
    let claim = "theorem t : @Eq Parity (parity 1) (parity 3) :=";
    reject("type-mismatch", &after(&format!("{claim} @Eq.refl Parity (parity 1)")));
    let r = last(&after(&format!("{claim} @Quot.sound Nat alike2 1 3 (@Eq.refl Bool Bool.no)")));
    assert_eq!(r.get("rests_on").unwrap().to_string(), r#"{"axioms":["Quot.sound"],"evidence":[]}"#, "{r}");
    reject("type-mismatch", &after("theorem t : @Eq Parity (parity 1) (parity 2) := @Quot.sound Nat alike2 1 2 (@Eq.refl Bool Bool.no)"));
    // Without it, nothing rests on an axiom.
    let r = last(&after("theorem t : @Eq Bool (is_even (parity 6)) Bool.yes := @Eq.refl Bool Bool.yes"));
    assert_eq!(r.get("rests_on").unwrap().to_string(), r#"{"axioms":[],"evidence":[]}"#, "{r}");
}

#[test]
fn what_holds_for_all_numbers_holds_for_all_parities() {
    let claim = "fun (p : Parity) => @Exists Nat (fun (n : Nat) => @Eq Parity p (parity n))";
    accept(&after(&format!("theorem t (p : Parity) : ({claim}) p :=
  @Quot.ind Nat alike2 ({claim}) (fun (n : Nat) => @Exists.intro Nat (fun (k : Nat) => @Eq Parity (parity n) (parity k)) n (@Eq.refl Parity (parity n))) p")));
    // `ind` makes proofs only. Data has to go through `lift`.
    reject("type-mismatch", &after("def f (p : Parity) : Nat := @Quot.ind Nat alike2 (fun (p : Parity) => Nat) (fun (n : Nat) => n) p"));
}

#[test]
fn only_equality_counts_as_equality() {
    let quotient = |eq: &str| format!("{eq}\nquotient Q by Eq");
    accept(&quotient("data Eq {u} (A : Sort u) (a : A) : A -> Prop\n| refl : @Eq A a a"));
    accept(&quotient("data Eq {w} (A : Sort w) : A -> A -> Prop\n| same : (a : A) -> @Eq A a a"));
    // It works under any name.
    accept("data Same {u} (A : Sort u) (a : A) : A -> Prop\n| refl : Same A a a\nquotient Q by Same");
    for other in [
        // Everything is equal, by one constructor or by a second one.
        "data Eq {u} (A : Sort u) (a : A) : A -> Prop\n| refl : (b : A) -> @Eq A a b",
        "data Eq {u} (A : Sort u) (a : A) : A -> Prop\n| refl : @Eq A a a\n| more : (b : A) -> @Eq A a b",
        "axiom Eq {u} : (A : Sort u) -> A -> A -> Prop",
        "def Eq {u} (A : Sort u) (a b : A) : Prop := (P : A -> Prop) -> P a -> P b",
        // Not for all types, or not a statement.
        "data Eq {u} (A : Type u) (a : A) : A -> Prop\n| refl : @Eq A a a",
        "data Eq (A : Type) (a : A) : A -> Prop\n| refl : @Eq A a a",
        "data Eq {u} (A : Sort u) (a : A) : A -> Type\n| refl : @Eq A a a",
        "data Eq {u, v} (A : Sort u) (a : A) : A -> Prop\n| refl : @Eq A a a",
        // Declared along with something else.
        "data Eq {u} (A : Sort u) (a : A) : A -> Prop\n| refl : @Eq A a a\nwith No (A : Sort u) (a : A) : Prop",
        "data Eq {u} (A : Sort u) (a : A) : A -> Prop",
        "def Eq : Prop := (P : Prop) -> P",
    ] {
        reject("not-an-equality", &quotient(other));
    }
    let r = last("def Eq : Prop := (P : Prop) -> P\nquotient Q by Eq");
    assert_eq!((r.num("line"), r.num("column")), (Some(1), Some(15)), "{r}");
    reject("unknown-name", "quotient Q by Eq");
    reject("not-an-equality", &after("quotient Q by Quot"));
}

#[test]
fn all_four_names_come_in_or_none() {
    let eq = "data Eq {u} (A : Sort u) (a : A) : A -> Prop\n| refl : @Eq A a a\n";
    for name in ["Q", "Q.mk", "Q.lift", "Q.ind"] {
        reject("name-taken", &format!("{eq}axiom {name} : Prop\nquotient Q by Eq"));
        reject("name-taken", &format!("{eq}goal {name} : Prop\nquotient Q by Eq"));
        reject("name-taken", &format!("{eq}quotient Q by Eq\naxiom {name} : Prop"));
    }
    let mut e = Engine::default();
    for (_, s) in syntax::split(eq) {
        declare(&mut e, &s, DEFAULT_BUDGET);
    }
    // At every point where the steps can run out, nothing is left behind.
    let mut budget = 1;
    while declare(&mut e, "quotient Q by Eq", budget).str("verdict") != Some("admitted") {
        for name in ["Q", "Q.mk", "Q.lift", "Q.ind"] {
            assert_eq!(declare(&mut e, &format!("def x : Prop := {name}"), DEFAULT_BUDGET).str("verdict"), Some("rejected"));
        }
        budget += 7;
    }
    assert!(budget > 100);
}

/// An agent may form a quotient, but can't assume anything about it.
#[test]
fn after_the_seal_there_is_no_new_axiom() {
    let mut e = Engine::default();
    let (before, sound) = START.split_once("axiom Quot.sound").unwrap();
    let (first, quotient) = before.split_once("quotient").unwrap();
    for (_, s) in syntax::split(first) {
        declare(&mut e, &s, DEFAULT_BUDGET);
    }
    e.apply(&obj([("op", "seal".into())])).unwrap();
    let r = declare(&mut e, format!("quotient{quotient}").trim(), DEFAULT_BUDGET);
    assert_eq!(r.str("verdict"), Some("admitted"), "{r}");
    let r = declare(&mut e, &format!("axiom Quot.sound{}", sound.split("\n\n").next().unwrap()), DEFAULT_BUDGET);
    assert_eq!(r.str("code"), Some("sealed"), "{r}");
}

#[test]
fn a_quotient_is_no_data_type() {
    reject("not-positive", &after("data T : Type\n| leaf : T\n| node : @Quot T (fun (a b : T) => True) -> T"));
    reject("not-a-record", &after("def f (p : Parity) : Nat := Quot.1 p"));
    // Its values are not connected by computing, even with a relation that connects all.
    reject("type-mismatch", &after("def All : Type := @Quot Nat (fun (m n : Nat) => True)\ntheorem t (a b : All) : @Eq All a b := @Eq.refl All a"));
}

#[test]
fn how_it_is_written() {
    for bad in ["quotient Q", "quotient Q @Eq", "quotient Q by", "quotient Q by Eq @Eq", "quotient Q {u} by Eq", "quotient Q (A : Type) by Eq", "quotient Q : Type by Eq", "quotient by Eq"] {
        reject("syntax", bad);
    }
}
