//! Types that hold each other: declared together by `with`, or by way of
//! another type, as in `List Tree`.
mod common;
use common::{accept, declare, last, reject};
use lunna::engine::{DEFAULT_BUDGET, Engine};

const START: &str = include_str!("../referee/start.lunna0");
const TREE: &str = "\ndata T : Type\n| node : List T -> T
def size (t : T) : Nat :=
  T.rec (fun (t : T) => Nat) (fun (l : List T) => Nat)
    (fun (l : List T) (n : Nat) => Nat.succ n)
    0 (fun (t : T) (l : List T) (m n : Nat) => add m n) t
def leaf : T := T.node (@List.nil T)
def two (a b : T) : T := T.node (@List.cons T a (@List.cons T b (@List.nil T)))
";

fn after(text: &str) -> String {
    format!("{START}\n{text}")
}

#[test]
fn a_type_held_by_another_computes() {
    let same = |a: &str, b: &str| after(&format!("{TREE}theorem t : @Eq Nat ({a}) {b} := @Eq.refl Nat {b}"));
    accept(&same("size leaf", "1"));
    accept(&same("size (two leaf (two leaf leaf))", "5"));
    reject("type-mismatch", &same("size (two leaf (two leaf leaf))", "4"));
    // Where the list isn't known, its size stays as it is.
    reject("type-mismatch", &after(&format!("{TREE}theorem t (l : List T) : @Eq Nat (size (T.node l)) 1 := @Eq.refl Nat 1")));
}

#[test]
fn induction_goes_through_the_other_type() {
    // Each size is one more than something. The case for lists needs no more than True.
    let proof = |node: &str| after(&format!("{TREE}
def is_some (n : Nat) : Prop := @Exists Nat (fun (k : Nat) => @Eq Nat n (Nat.succ k))
theorem t (t : T) : is_some (size t) :=
  T.rec (fun (t : T) => is_some (size t)) (fun (l : List T) => True)
    (fun (l : List T) (h : True) => {node})
    True.intro (fun (t : T) (l : List T) (h : is_some (size t)) (i : True) => True.intro) t"));
    let lists = "T.rec_1 (fun (t : T) => Nat) (fun (l : List T) => Nat) (fun (l : List T) (n : Nat) => Nat.succ n) 0 (fun (t : T) (l : List T) (m n : Nat) => add m n) l";
    let node = |k: &str| proof(&format!("@Exists.intro Nat (fun (k : Nat) => @Eq Nat (size (T.node l)) (Nat.succ k)) ({k}) (@Eq.refl Nat (size (T.node l)))"));
    accept(&node(lists));
    reject("type-mismatch", &node("0"));
}

#[test]
fn types_declared_together_prove_together() {
    // Even and Odd are in the start file. No number is both: induction on the pair.
    let known = "theorem e2 : Even 2 := @Even.next 1 (@Odd.next 0 Even.zero)\n";
    accept(&after(known));
    reject("type-mismatch", &after("theorem e1 : Even 1 := @Even.next 0 Even.zero"));
    accept(&after(&format!("{known}def says (b : Bool) (n : Nat) : Prop := @Eq Bool (even n) b
theorem flip (b c : Bool) (n : Nat) (h : says b n) : @Eq Bool (even (Nat.succ n)) (not b) := @congr Bool Bool not (even n) b h
theorem t (n : Nat) (h : Even n) : says Bool.yes n :=
  Even.rec (fun (n : Nat) (h : Even n) => says Bool.yes n) (fun (n : Nat) (h : Odd n) => says Bool.no n)
    (@Eq.refl Bool Bool.yes)
    (fun (n : Nat) (h : Odd n) (i : says Bool.no n) => flip Bool.no Bool.no n i)
    (fun (n : Nat) (h : Even n) (i : says Bool.yes n) => flip Bool.yes Bool.yes n i) n h")));
    // They don't say how a number is even, so they make no data.
    reject("type-mismatch", &after("def f (n : Nat) (h : Even n) : Nat := Even.rec (fun (n : Nat) (h : Even n) => Nat) (fun (n : Nat) (h : Odd n) => Nat) 0 (fun (n : Nat) (h : Odd n) (i : Nat) => 1) (fun (n : Nat) (h : Even n) (i : Nat) => 1) n h"));
}

#[test]
fn no_way_around_the_ban_on_taking_itself() {
    // Through another type, through one declared along with it, and through both.
    reject("not-positive", &after("data Bad : Type\n| mk : Neg Bad -> Bad"));
    reject("not-positive", &after("data Bad : Type\n| mk : List (Neg Bad) -> Bad"));
    reject("not-positive", &after("data Bad : Type\n| mk : (Bad2 -> Nat) -> Bad\nwith Bad2 : Type\n| mk : Bad -> Bad2"));
    reject("not-positive", &after("data Bad : Type\n| mk : Neg Bad2 -> Bad\nwith Bad2 : Type\n| mk : Bad -> Bad2"));
    reject("not-positive", &after("data Bad : Type\n| mk : (List Bad -> Nat) -> Bad"));
    // The types come first, and only then what is said about their values.
    reject("not-positive", &after("data Bad : Type\n| leaf : Bad\n| mk : (b : Bad) -> @At Bad b -> Bad"));
    // The same shape with no value in it is fine.
    accept(&after("data Fine : Type\n| mk : (Nat -> List Fine) -> Dir Fine -> Fine"));
}

#[test]
fn what_else_is_refused() {
    // For every n another type would be held, and there is one recursor for each.
    reject("held-by-variable", &after("data Bad : Type\n| mk : (n : Nat) -> Sized Bad n -> Bad"));
    accept(&after("data Fine : Type\n| mk : (n : Nat) -> Vec Fine n -> Sized Fine 3 -> Fine"));
    reject("universe-mismatch", &after("data A : Type\n| mk : B -> A\nwith B : Prop\n| mk : B"));
    reject("universe-mismatch", &after("data Bad : Type\n| mk : @Eq Type Bad Nat -> Bad"));
    // `List Bad` is only seen after computing.
    reject("not-positive", &after("data Bad : Type\n| mk : (fun (F : Type -> Type) => F Bad) (fun (A : Type) => List A) -> Bad"));
    reject("syntax", "data A (X : Type) : Type\n| mk : B X -> A X\nwith B : Type\n| mk : B");
    reject("malformed-declaration", "data A (X : Type) : Type\nwith B (X : Prop) : Type");
    reject("self-reference", "data A : Type\nwith B : A -> Type");
    reject("unknown-name", "data A : B -> Type\nwith B : Type");
    // The parameters are the same in all of them.
    reject("not-positive", "data A (X : Type) : Type\n| mk : B (X -> X) -> A X\nwith B (X : Type) : Type\n| mk : A X -> B X");
}

#[test]
fn all_names_come_in_or_none() {
    let both = "data A : Type\n| mk : B -> A\nwith B : Type\n| mk : B\n| more : A -> B";
    accept(&format!("{both}\ndef a : A := A.mk (B.more (A.mk B.mk))"));
    for name in ["B", "B.mk", "B.rec", "A.rec"] {
        reject("name-taken", &format!("axiom {name} : Prop\n{both}"));
        reject("name-taken", &format!("goal {name} : Prop\n{both}"));
        reject("name-taken", &format!("{both}\naxiom {name} : Prop"));
    }
    reject("name-taken", "data A : Type\nwith A : Type");
    reject("name-taken", &after("goal T.rec_1 : Prop\ndata T : Type\n| mk : List T -> T"));
    reject("name-taken", &after("data T : Type\n| rec_1 : List T -> T"));
    // After a failure, all the names are free again.
    accept(&format!("{}\n{both}\ndef b : B := B.mk", both.replace("| mk : B\n", "| mk : Type -> B\n")));
}

#[test]
fn what_uses_a_broken_group_points_at_its_first_type() {
    let broken = "data A : Type\n| mk : B -> A\nwith B : Type\n| mk : B\n| more : (A -> B) -> B";
    let r = last(broken);
    assert_eq!((r.str("code"), r.num("line"), r.num("column")), (Some("not-positive"), Some(5), Some(10)), "{r}");
    for used in ["B", "B.mk", "A.mk", "B.rec"] {
        let r = last(&format!("{broken}\ndef x : Type := {used}"));
        assert_eq!((r.str("code"), r.str("root"), r.str("root_code")), (Some("blocked"), Some("A"), Some("not-positive")), "{r}");
    }
}

/// Records are equal by their parts. Those declared along with a type
/// that holds itself are not, as in Lean.
#[test]
fn records_that_are_declared_together() {
    let two = |fields: &str| format!("data A : Type\n| mk : Nat -> A\nwith B : Type\n| mk : B\n| more : {fields} -> B\n");
    let claim = "theorem t (a : A) : @Eq A a (A.mk (A.1 a)) := @Eq.refl A a";
    accept(&after(&(two("Nat") + claim)));
    reject("type-mismatch", &after(&(two("B") + claim)));
    accept(&after(&(two("B") + "theorem t (n : Nat) : @Eq Nat (A.1 (A.mk n)) n := @Eq.refl Nat n")));
}

/// Written out, the type of the field has 2^40 parts. But they are all alike, and the kernel
/// has each of them only once.
#[test]
fn a_huge_type_stays_cheap() {
    let mut field = "T a40".to_string();
    for i in (1..=40).rev() {
        let given = if i == 1 { "Nat".into() } else { format!("(a{0} -> a{0})", i - 1) };
        field = format!("(fun (a{i} : Type) => {field}) {given}");
    }
    let begun = std::time::Instant::now();
    let r = last(&after(&format!("data T : Type -> Type 1\n| mk : (A : Type) -> ({field}) -> T A")));
    assert_eq!(r.str("verdict"), Some("admitted"), "{r}");
    assert!(r.num("steps").unwrap() < 10_000 && begun.elapsed().as_secs() < 10);
}

/// The cost grows with the number of types that are held, not with its square or cube.
#[test]
fn many_held_types_stay_cheap() {
    let mut e = Engine::default();
    for (_, s) in lunna::syntax::split(START) {
        declare(&mut e, &s, DEFAULT_BUDGET);
    }
    let r = declare(&mut e, "data T : Type\n| mk : Pair (List T) (Rose T) -> Pair (Dir T) (List T) -> Rose (Dir (List T)) -> T", DEFAULT_BUDGET);
    assert_eq!(r.str("verdict"), Some("admitted"), "{r}");
    assert!(r.num("steps").unwrap() < 100_000, "{r}");
}
