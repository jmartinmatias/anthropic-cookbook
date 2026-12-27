//! `let x := v; b`, a name for something inside of a term. In b, x is v, for the
//! types too. That is what a name for an input, as in `fun x => b`, can't give.
mod common;
use common::*;
use lunna::engine::{DEFAULT_BUDGET, Engine};
use lunna::json::Json;
use lunna::syntax;

const START: &str = include_str!("../referee/start.lunna0");

/// All of these are false, and say something that looks like what the kernel has just seen.
#[test]
fn what_the_kernel_remembers_counts_only_in_its_place() {
    let mut e = Engine::default();
    syntax::split(START).iter().for_each(|(_, s)| drop(declare(&mut e, s, DEFAULT_BUDGET)));
    let traps = syntax::split(include_str!("../referee/traps.lunna0"));
    assert_eq!(declare(&mut e, &traps[0].1, DEFAULT_BUDGET).str("verdict"), Some("admitted"));
    for (_, s) in &traps[1..] {
        let r = declare(&mut e, s, DEFAULT_BUDGET);
        assert_eq!(r.str("code"), Some("type-mismatch"), "{s}\n{r}");
    }
}

fn after(text: &str) -> String {
    format!("{START}\n{text}")
}

fn string(r: &Json, key: &str) -> String {
    r.str(key).unwrap_or_else(|| panic!("no {key} in {r}")).to_string()
}

#[test]
fn a_name_is_what_it_stands_for() {
    for good in [
        "theorem t : Eq (let n := 2; add n n) 4 := Eq.refl",
        "theorem t : Eq 2 2 := let n : Nat := 2; let h : Eq n 2 := Eq.refl; h",
        "def t : Nat -> Nat := let T := Nat; fun (x : T) => add x 1",
        "def t : Nat -> Nat := let T : Type := Nat; let f (x : T) : T := add x 1; fun x => f (f x)",
        "theorem t (n : Nat) : let m := add n 0; Eq m n := Eq.refl",
        "theorem t : let p := Eq 2 2; And p p := And.intro Eq.refl Eq.refl",
        "def t : Nat := (let f := Nat.succ; f) 2",
        "def t : Nat := (let f : Nat -> Nat := Nat.succ; f) 2",
        // The type of the whole must not mention a name that is gone.
        "theorem t (n : Nat) : Eq (add n 0) n := let m := n; let h : Eq m m := Eq.refl; h",
        "theorem t (n : Nat) : Exists (fun k => Eq k n) := let m := n; Exists.intro m Eq.refl",
        // A name may be used in what the next one stands for, and be used again itself.
        "theorem t : Eq (let n := 1; let n := add n n; let n := add n n; n) 4 := Eq.refl",
        "theorem t (n : Nat) : Eq (let m := n; (fun (n : Nat) => add m n) 1) (Nat.succ n) := Eq.refl",
    ] {
        accept(&after(good));
    }
}

/// What x is counts only where the text gives it a name, and not for an input.
#[test]
fn an_input_is_not_a_name() {
    accept(&after("theorem t : Eq 2 2 := let n := 2; let h : Eq n 2 := Eq.refl; h"));
    reject("type-mismatch", &after("theorem t : Eq 2 2 := (fun (n : Nat) => let h : Eq n 2 := Eq.refl; h) 2"));
}

#[test]
fn wrong_uses_are_refused_where_they_are() {
    for (code, text, place) in [
        ("type-mismatch", "def t : Nat := let n : Nat := Nat; n", (1, 31)),
        ("type-mismatch", "def t : Nat := let n := 2; Nat", (1, 28)),
        ("type-mismatch", "theorem t (m n : Nat) : Eq m n := let k := m; let h : Eq k n := Eq.refl; h", (1, 65)),
        ("not-a-type", "def t : Nat := let n : 2 := 2; n", (1, 24)),
        ("unknown-name", "def t : Nat := let n := 2; m", (1, 28)),
        // The name is not known in what it stands for, nor after the end.
        ("unknown-name", "def t : Nat := let n := n; 2", (1, 25)),
        ("unknown-name", "def t : Nat := add (let n := 2; n) n", (1, 36)),
        ("syntax", "def t : Nat := let n := 2", (1, 26)),
        ("syntax", "def t : Nat := let n = 2; n", (1, 22)),
        ("syntax", "def let : Nat := 2", (1, 5)),
    ] {
        let r = last(&after(text));
        assert_eq!((r.str("verdict"), r.str("code")), (Some("rejected"), Some(code)), "{text}: {r}");
        let n = |k: &str| r.get(k).and_then(|v| v.to_string().parse().ok()).unwrap_or(0);
        assert_eq!((n("line"), n("column")), place, "{text}: {r}");
    }
}

/// Each name twice in the next: written out, the last would be longer than any disk.
#[test]
fn a_long_chain_of_names_stays_small() {
    let chain = |ty: &str| (0..200).map(|i| format!("let x{}{ty} := add x{i} x{i}; ", i + 1)).collect::<String>();
    for ty in ["", " : Nat"] {
        let (names, z) = (chain(ty), "(z : Nat)");
        accept(&after(&format!("def t {z} : Nat := let x0 := z; {names} x200")));
        accept(&after(&format!("theorem t {z} : Eq z z := let x0 := z; {names} let h : Eq x200 (add x199 x199) := Eq.refl; Eq.refl")));
    }
    let types: String = (0..200).map(|i| format!("let T{} := Pair T{i} T{i}; ", i + 1)).collect();
    accept(&after(&format!("def t : Type := let T0 := Nat; {types} T200 -> T200")));
}

#[test]
fn what_is_left_out_is_found_under_a_name() {
    for good in [
        "def t : Nat := let x := _; let y : x := 2; y",
        "def t : Nat -> Nat := let x := _; fun (y : let z : x := Nat; z) => 6",
        "theorem t (P Q : Prop) (h : And P Q) : And Q P := let p := And.1 h; let q := And.2 h; And.intro q p",
        "theorem t (n : Nat) : Eq (add 0 n) n := let P := fun k => Eq (add 0 k) k; Nat.rec P Eq.refl (fun k ih => congr Nat.succ ih) n",
        "def t (x : _) (y : x) : x := let z := y; z",
    ] {
        accept(&after(good));
    }
    let r = last(&after("def t : Nat := let n := _; 3"));
    assert_eq!(r.str("verdict"), Some("incomplete"), "{r}");
}

#[test]
fn a_goal_shows_what_its_names_stand_for() {
    let r = last(&after("theorem t : (n : Nat) -> Eq (add n 0) n := fun n => let m := add n 0; ?a"));
    let Some(Json::List(goals)) = r.get("goals") else { panic!("{r}") };
    assert_eq!(goals[0].get("have").unwrap().to_string(), r#"["n : Nat","m : Nat := add n 0"]"#);
}

#[test]
fn steps_give_names_and_take_them() {
    for good in [
        "theorem t (n : Nat) : let m := add n 0; Eq m n := by take m use Eq.refl",
        "theorem t : let p := Eq 2 2; And p p := by auto",
        "theorem t (n : Nat) : Eq n n := by let m := n have h : Eq m n := Eq.refl use h",
        "theorem t : Eq 3 3 := by let f (x y : Nat) : Nat := add x y have h : Eq (f 1 2) 3 := Eq.refl use h",
        "theorem t (n : Nat) : Eq n n := by have h (m : Nat) : Eq m m := Eq.refl use h",
        "theorem t (n : Nat) : Eq n n := by have h (m : Nat) : Eq m m | h take k use Eq.refl | main use h",
        // What m stands for follows n into each case.
        "theorem t (n : Nat) : Eq (add 0 n) n := by let m := add 0 n have h : Eq m n | h split n | zero use Eq.refl | succ k ih use congr Nat.succ ih | main use h",
        "theorem t (n : Nat) (h : let m := add n 0; Even m) : Even n := by use h",
        "theorem t (n : Nat) : Eq n n := let m := n; (by use Eq.refl)",
    ] {
        accept(&after(good));
    }
    for (code, bad) in [
        ("type-mismatch", "theorem t (n : Nat) : Eq n n := by let m : Bool := n use Eq.refl"),
        ("type-mismatch", "theorem t (n : Nat) : Eq n n := by let f (x : Nat) : Nat := Eq.refl"),
        ("syntax", "theorem t (n : Nat) : Eq n n := by let m use Eq.refl"),
    ] {
        reject(code, &after(bad));
    }
}

/// What Lunna 0 prints can be read back, and means the same.
#[test]
fn printed_text_can_be_read() {
    let mut e = Engine::default();
    syntax::split(START).iter().for_each(|(_, s)| drop(declare(&mut e, s, DEFAULT_BUDGET)));
    for (i, claim) in [
        "(n : Nat) -> let m : Nat := add n 0; Eq m n",
        "let T := Nat; (x : T) -> let f (y : T) := add x y; Eq (f 1) (f 1)",
        "Eq (let n := 2; n) ((let f := Nat.succ; f) 1)",
        "(let p := Eq 1 1; p) -> let p := Eq 2 2; p",
    ]
    .iter()
    .enumerate()
    {
        let r = declare(&mut e, &format!("axiom a{i} : {claim}"), DEFAULT_BUDGET);
        let printed = string(&r, "statement");
        let again = declare(&mut e, &format!("axiom b{i} : {printed}"), DEFAULT_BUDGET);
        assert_eq!(printed, string(&again, "statement"));
        let same = declare(&mut e, &format!("def same{i} : ({printed}) := a{i}"), DEFAULT_BUDGET);
        assert_eq!(same.str("verdict"), Some("admitted"), "{same}");
    }
}

/// A data type takes a `let` in the types of its fields.
#[test]
fn data_may_use_names() {
    accept(&after("data T : Type\n| mk : (n : Nat) -> (let m := n; Eq m 0) -> T\ndef t : T := T.mk 0 Eq.refl"));
    // Such a name must not hide that T would take itself as input.
    reject("not-positive", &after("data T : Type\n| mk : (let f := T -> Nat; f) -> T"));
    reject("not-positive", &after("data T : Type\n| mk : (let f := T; f -> Nat) -> T"));
}
