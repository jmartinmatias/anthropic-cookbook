//! Records are nothing but their parts, and proofs keep theirs.
mod common;
use common::{accept, last, reject};

const START: &str = include_str!("../referee/start.lunna0");

fn after(text: &str) -> String {
    format!("{START}\n{text}")
}
/// The claim that `a` and `b`, of type `ty`, are the same, for every `vars`.
fn same(vars: &str, ty: &str, a: &str, b: &str) -> String {
    after(&format!("theorem t {vars} : @Eq ({ty}) ({a}) ({b}) := @Eq.refl ({ty}) ({b})"))
}

#[test]
fn a_part_of_a_record_that_is_there() {
    let made = "(@Pair.mk Nat Nat 3 4)";
    accept(&same("", "Nat", &format!("Pair.1 {made}"), "3"));
    accept(&same("", "Nat", &format!("Pair.2 {made}"), "4"));
    reject("type-mismatch", &same("", "Nat", &format!("Pair.1 {made}"), "4"));
    // The type of a later part speaks about the earlier one.
    accept(&after("theorem t (P : Nat -> Prop) (s : @Sub Nat P) : P (Sub.1 s) := Sub.2 s"));
    reject("type-mismatch", &after("theorem t (P : Nat -> Prop) (r s : @Sub Nat P) : P (Sub.1 r) := Sub.2 s"));
    // A part can be a function or a type.
    accept(&same("(p : Pair (Nat -> Nat) Nat)", "Nat", "(Pair.1 (@Pair.mk (Nat -> Nat) Nat Nat.succ 1)) 1", "2"));
    accept(&after("def f (p : Pair Type Nat) (x : Pair.1 p) : Pair.1 p := x"));
}

#[test]
fn an_unknown_record_equals_its_parts() {
    let pair = "Pair Nat Bool";
    accept(&same("(p : Pair Nat Bool)", pair, "@Pair.mk Nat Bool (Pair.1 p) (Pair.2 p)", "p"));
    accept(&same("(p : Pair Nat Bool)", pair, "p", "@Pair.mk Nat Bool (Pair.1 p) (Pair.2 p)"));
    reject("type-mismatch", &same("(p q : Pair Nat Bool)", pair, "@Pair.mk Nat Bool (Pair.1 p) (Pair.2 q)", "p"));
    reject("type-mismatch", &same("(p q : Pair Nat Bool)", pair, "p", "q"));
    accept(&same("(p : Pair Nat Nat)", "Pair Nat Nat", "swap (swap p)", "p"));
    reject("type-mismatch", &same("(p : Pair Nat Nat)", "Pair Nat Nat", "swap p", "p"));
    // Two that agree on the value are equal, whatever their proofs are.
    accept(&after("theorem t (P : Nat -> Prop) (n : Nat) (a b : P n) : @Eq (@Sub Nat P) (@Sub.mk Nat P n a) (@Sub.mk Nat P n b) := @Eq.refl (@Sub Nat P) (@Sub.mk Nat P n a)"));
    // Records in records, and in functions.
    accept(&same("(p : Pair Nat Nat)", "Pair (Pair Nat Nat) Nat", "@Pair.mk (Pair Nat Nat) Nat (@Pair.mk Nat Nat (Pair.1 p) (Pair.2 p)) 1", "@Pair.mk (Pair Nat Nat) Nat p 1"));
    accept(&same("(f : Nat -> Pair Nat Nat)", "Nat -> Pair Nat Nat", "fun (n : Nat) => @Pair.mk Nat Nat (Pair.1 (f n)) (Pair.2 (f n))", "f"));
}

#[test]
fn a_record_without_parts_has_one_value() {
    let one = "data One : Type\n| it : One\n";
    accept(&format!("{one}{}", "data Eq (A : Type) (a : A) : A -> Prop\n| refl : @Eq A a a\ntheorem t (x y : One) : @Eq One x y := @Eq.refl One x"));
    accept(&same("(f : Nat -> Tag {0})", "Tag {0}", "f 1", "f 2"));
    // Not so for two constructors, for a part, or for another type.
    reject("type-mismatch", &same("(a b : Bool)", "Bool", "a", "b"));
    reject("type-mismatch", &same("(a b : Box Nat)", "Box Nat", "a", "b"));
    reject("type-mismatch", &after("theorem t (F : (A : Type) -> A -> Nat) (a : Tag {0}) (b : Tag {1}) : @Eq Nat (F (Tag {0}) a) (F (Tag {1}) b) := @Eq.refl Nat (F (Tag {0}) a)"));
}

#[test]
fn a_recursor_takes_an_unknown_record_apart() {
    let f = |p: &str| format!("Pair.rec Nat Nat (fun (p : Pair Nat Nat) => Nat) (fun (a b : Nat) => sub a b) {p}");
    accept(&same("(p : Pair Nat Nat)", "Nat", &f("p"), "sub (Pair.1 p) (Pair.2 p)"));
    reject("type-mismatch", &same("(p : Pair Nat Nat)", "Nat", &f("p"), "sub (Pair.2 p) (Pair.1 p)"));
    // A proof stays whole.
    reject("type-mismatch", &after("theorem t (P Q : Prop) (f : P -> Q -> Nat) (h : And P Q) : @Eq Nat (And.rec P Q (fun (h : And P Q) => Nat) f h) (f (And.1 h) (And.2 h)) := @Eq.refl Nat (f (And.1 h) (And.2 h))"));
}

#[test]
fn a_type_that_holds_itself_is_not_its_parts() {
    let t = "@Tree Nat (fun (n : Nat) => Bool)";
    let vars = format!("(t : {t})");
    accept(&after(&format!("def f {vars} : Nat := Tree.1 t")));
    reject("type-mismatch", &same(&vars, t, "@Tree.node Nat (fun (n : Nat) => Bool) (Tree.1 t) (Tree.2 t)", "t"));
}

/// Two proofs are equal, so a proof that gave out its witness would make
/// 0 and 1 equal.
#[test]
fn a_proof_keeps_its_witness() {
    reject("hidden-part", &after("def f (P : Nat -> Prop) (h : @Exists Nat P) : Nat := Exists.1 h"));
    reject("hidden-part", &after("theorem t (P : Nat -> Prop) (h : @Exists Nat P) : P (Exists.1 h) := Exists.2 h"));
    accept(&after("theorem t (P Q : Prop) (h : And P Q) : And Q P := @And.intro Q P (And.2 h) (And.1 h)"));
    // A later part that doesn't speak about the hidden one is free to go.
    let hold = "data Hold (P : Prop) : Prop\n| mk : Nat -> P -> Hold P\n";
    accept(&after(&format!("{hold}theorem t (P : Prop) (h : Hold P) : P := Hold.2 h")));
    reject("hidden-part", &after(&format!("{hold}def f (P : Prop) (h : Hold P) : Nat := Hold.1 h")));
    // With a universe that may be Prop, only what fits in it was allowed in.
    accept(&after("def f {u} (A : Sort u) (b : Box A) : A := Box.1 b"));
}

#[test]
fn only_records_have_parts() {
    reject("not-a-record", &after("def f (n : Nat) : Nat := Nat.1 n"));
    reject("not-a-record", &after("def f (n : Nat) (v : Vec Nat n) : Nat := Vec.1 v"));
    reject("not-a-record", &after("data Zero : Nat -> Type\n| mk : Nat -> Zero 0\ndef f (a : Zero 0) : Nat := Zero.1 a"));
    reject("not-a-record", &after("def f (p : Pair Nat Nat) : Nat := add.1 p"));
    reject("not-a-record", &after("def f (p : Pair Nat Nat) : Nat := Pair.mk.1 p"));
    reject("self-reference", "data T : Type\n| mk : (T.1 Prop) -> T");
    reject("wrong-record", &after("def f (p : Pair Nat Nat) : Nat := Sub.1 p"));
    reject("no-such-part", &after("def f (p : Pair Nat Nat) : Nat := Pair.3 p"));
    reject("unknown-name", &after("def f (p : Pair Nat Nat) : Nat := Pear.1 p"));
    for text in ["Pair.0 p", "Pair.1", "p.1", "Pair.99999999999 p"] {
        reject("syntax", &after(&format!("def f (p : Pair Nat Nat) : Nat := {text}")));
    }
    // So that `Pair.1` never means anything else.
    reject("syntax", &after("def Pair.1 : Nat := 0"));
    reject("syntax", &after("def f (Pair.1 : Nat) : Nat := 0"));
}

/// What a term needs a hole for is not known to be wrong.
#[test]
fn a_hole_leaves_the_question_open() {
    for (a, b) in [("even ?n", "Bool.yes"), ("Pair.2 (@Pair.mk Nat Bool 1 ?b)", "Bool.no")] {
        let r = last(&same("", "Bool", a, b));
        assert_eq!(r.str("verdict"), Some("incomplete"), "{r}");
    }
    let r = last(&same("(p : Pair Nat Nat)", "Pair Nat Nat", "@Pair.mk Nat Nat ?a (Pair.2 p)", "p"));
    assert_eq!(r.str("verdict"), Some("incomplete"), "{r}");
    // Unless another part is wrong for sure.
    reject("type-mismatch", &same("(p : Pair Nat Nat)", "Pair Nat Nat", "@Pair.mk Nat Nat ?a (Nat.succ (Pair.2 p))", "p"));
}

#[test]
fn parts_are_printed_so_that_they_read_back() {
    let r = last(&after("def f (p : Pair (Pair Nat Nat) Nat) (g : Nat -> Nat) : @Eq Nat (g (Pair.1 (Pair.1 p))) 0 := ?x"));
    let shown = r.to_string();
    assert!(shown.contains("g (Pair.1 (Pair.1 p))"), "{shown}");
}
