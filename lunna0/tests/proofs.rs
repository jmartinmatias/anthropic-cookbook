//! Proofs of one statement are equal, and what follows from that.
mod common;
use common::{accept, last, reject};

const START: &str = include_str!("../referee/start.lunna0");

fn after(text: &str) -> String {
    format!("{START}\n{text}")
}

#[test]
fn proofs_of_one_statement_are_equal() {
    accept(&after("theorem t : @Eq Nat (use proof1) (use proof2) := @Eq.refl Nat (use proof1)"));
    accept(&after("theorem t (p q : claim) : @Eq claim p q := @Eq.refl claim p"));
    accept(&after("theorem t (P : Prop) (f : P -> Nat) (p q : P) : @Eq Nat (f p) (f q) := @Eq.refl Nat (f p)"));
    // Also below a binder, and for functions that give proofs.
    accept(&after("theorem t : @Eq (claim -> Nat) (fun (p : claim) => use p) (fun (p : claim) => use proof1) := @Eq.refl (claim -> Nat) use"));
    accept(&after("theorem t (F : (Nat -> claim) -> Nat) (f g : Nat -> claim) : @Eq Nat (F f) (F g) := @Eq.refl Nat (F f)"));
}

/// The rule must not reach one step too far.
#[test]
fn nothing_else_becomes_equal() {
    reject("type-mismatch", &after("theorem t (a b : Nat) : @Eq Nat a b := @Eq.refl Nat a"));
    reject("type-mismatch", &after("theorem t (P Q : Prop) : @Eq Prop P Q := @Eq.refl Prop P"));
    reject("type-mismatch", &after("theorem t (P Q : Prop) (p : P) : Q := p"));
    reject("type-mismatch", &after("theorem t (P Q : Prop) (H : (R : Prop) -> R -> Nat) (p : P) (q : Q) : @Eq Nat (H P p) (H Q q) := @Eq.refl Nat (H P p)"));
    // For a level that may be Prop or not, nothing is known.
    reject("type-mismatch", &after("theorem t {u} (A : Sort u) (a b : A) : @Eq A a b := @Eq.refl A a"));
    reject("type-mismatch", &after("theorem t (T : Type) (f : claim -> T) (g : claim -> T) : @Eq (claim -> T) f g := @Eq.refl (claim -> T) f"));
    // The witness inside a proof stays out of reach, so it doesn't matter.
    accept(&after("theorem t (P : Nat -> Prop) (a : P 0) (b : P 1) : @Eq (@Exists Nat P) (@Exists.intro Nat P 0 a) (@Exists.intro Nat P 1 b) := @Eq.refl (@Exists Nat P) (@Exists.intro Nat P 0 a)"));
}

#[test]
fn a_cast_computes_without_looking_at_the_proof() {
    accept(&after("theorem t : @Eq Bool (@cast Bool Bool bools Bool.yes) Bool.yes := @Eq.refl Bool Bool.yes"));
    accept(&after("theorem t (h : @Eq Type Nat Nat) (n : Nat) : @Eq Nat (@cast Nat Nat h n) n := @Eq.refl Nat n"));
    reject("type-mismatch", &after("theorem t : @Eq Bool (@cast Bool Bool bools Bool.yes) Bool.no := @Eq.refl Bool Bool.no"));
    // Between different types it stays as it is, though `strange` claims they are equal.
    reject("type-mismatch", &after("theorem t : @Eq Bool (@cast Nat Bool strange 0) Bool.no := @Eq.refl Bool Bool.no"));
    reject("type-mismatch", &after("theorem t (A B : Type) (h : @Eq Type A B) (a : A) (b : B) : @Eq B (@cast A B h a) b := @Eq.refl B b"));
    // Accessibility has a field, so its proof has to be computed.
    reject("type-mismatch", &after(
        "theorem t (R : Nat -> Nat -> Prop) (x : Nat) (h : @Acc Nat R x) :\n\
           @Eq Nat (Acc.rec Nat R (fun (x : Nat) (h : @Acc Nat R x) => Nat) (fun (x : Nat) (f : (y : Nat) -> R y x -> @Acc Nat R y) (g : (y : Nat) -> R y x -> Nat) => 0) x h) 0 := @Eq.refl Nat 0"));
}

/// `each_two` uses the same two variables for every type. For `claim` they are
/// proofs, and so equal. That must not be remembered for `Nat`.
#[test]
fn what_a_variable_is_depends_on_where_it_stands() {
    let claim = |a: &str, b: &str| {
        let side = |f: &str| format!("(And ({f} {a}) ({f} {b}))");
        after(&format!("theorem t : @Eq Prop {0} {1} := @Eq.refl Prop {0}", side("each_two"), side("each_other")))
    };
    accept(&claim("claim", "True"));
    reject("type-mismatch", &claim("claim", "Nat"));
    reject("type-mismatch", &claim("Nat", "claim"));
}

#[test]
fn holes_in_proofs_still_give_goals() {
    let r = last(&after("theorem t : @Eq Nat (use proof1) (use ?p) := @Eq.refl Nat (use proof2)"));
    assert_eq!(r.str("verdict"), Some("incomplete"), "{r}");
    let r = last(&after("theorem t : @Eq Bool (@cast Bool Bool ?h Bool.yes) Bool.yes := @Eq.refl Bool Bool.yes"));
    assert!(matches!(r.str("verdict"), Some("incomplete" | "rejected")) && r.str("code") != Some("internal"), "{r}");
}
