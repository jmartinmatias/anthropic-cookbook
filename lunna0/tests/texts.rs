//! Text in quotes. `"ab"` is short for a list of characters, so the question here is
//! whether it means exactly that, and whether it is refused where it can't.
mod common;
use common::*;
use lunna::engine::{DEFAULT_BUDGET, Engine};
use lunna::syntax;

const START: &str = include_str!("../referee/start.lunna0");
const PATHS: &str = include_str!("../examples/paths.lunna0");

fn after(text: &str) -> String {
    format!("{START}\n{text}")
}

#[test]
fn the_example_holds_and_a_bad_plan_does_not() {
    let mut e = Engine::default();
    for (_, s) in syntax::split(PATHS) {
        let r = declare(&mut e, &s, DEFAULT_BUDGET);
        assert_eq!(r.str("verdict"), Some("admitted"), "{r}");
    }
    let r = last(&format!("{PATHS}\ntheorem t : MayWrite \"docs/../secrets.txt\" := MayWrite.rule Eq.refl Eq.refl"));
    assert_eq!(r.str("code"), Some("type-mismatch"), "{r}");
    assert_eq!(r.get("differs_at").unwrap().to_string(), r#"{"expected":"Bool.no","found":"Bool.yes"}"#);
    let r = last(&format!("{PATHS}\ntheorem t : MayWrite \"src/main.rs\" := MayWrite.rule Eq.refl Eq.refl"));
    assert_eq!(r.str("code"), Some("type-mismatch"), "{r}");
}

#[test]
fn a_text_is_its_characters() {
    for good in [
        "theorem t : Eq \"ab\" (String.ofList (List.cons (Char.ofNat 97) (List.cons (Char.ofNat 98) List.nil))) := Eq.refl",
        "theorem t : Eq (String.ofList List.nil) \"\" := Eq.refl",
        "theorem t : Eq (String.1 \"é😀\") (List.cons (Char.ofNat 233) (List.cons (Char.ofNat 128512) List.nil)) := Eq.refl",
        "theorem t : Eq (length (String.1 \"hello world\")) 11 := Eq.refl",
        "theorem t (s : String) : Eq (String.ofList (String.1 s)) s := Eq.refl",
        "theorem t (s : String) (h : Eq s \"x\") : Eq (length (String.1 s)) 1 := by rewrite h auto",
        "theorem t : Eq (String.ofList ?x) \"ab\" := Eq.refl",
        "def t : List String := List.cons \"a\" (List.cons \"\" List.nil)",
    ] {
        let r = last(&after(good));
        assert!(matches!(r.str("verdict"), Some("admitted" | "incomplete")), "{r}");
    }
    for bad in [
        "theorem t : Eq \"ab\" \"ac\" := Eq.refl",
        "theorem t : Eq \"ab\" \"ba\" := Eq.refl",
        "theorem t : Eq \"a\" \"a \" := Eq.refl",
        "theorem t : Eq \"\" (String.ofList (List.cons (Char.ofNat 0) List.nil)) := Eq.refl",
        "theorem t (s : String) : Eq s \"\" := Eq.refl",
        "def t : Nat := \"1\"",
        "def t : List Char := \"a\"",
    ] {
        reject("type-mismatch", &after(bad));
    }
}

/// Different texts can be told apart by a proof, not only by the kernel.
#[test]
fn different_texts_are_different() {
    let code = "def first (s : String) : Nat := List.rec Char (fun _ => Nat) 0 (fun c _ _ => Char.1 c) (String.1 s)";
    let isnt = "def isnt (n : Nat) : Prop := Nat.rec (fun _ => Prop) True (fun _ _ => False) (Nat.rec (fun _ => Nat) n (fun _ r => Nat.rec (fun _ => Nat) 0 (fun k _ => k) r) 97)";
    accept(&after(&format!("{code}\n{isnt}\ntheorem t (h : Eq \"a\" \"b\") : False := Eq.rec _ _ (fun s _ => isnt (first s)) True.intro _ h")));
    reject("type-mismatch", &after(&format!("{code}\n{isnt}\ntheorem t (h : Eq \"a\" \"a\") : False := Eq.rec _ _ (fun s _ => isnt (first s)) True.intro _ h")));
}

/// Lean's kernel trusts the name `String`. Here, anyone can declare it, so a text has
/// to be refused if it could be a member of a type that has none.
#[test]
fn a_text_needs_a_type_that_has_it() {
    let nat = "data Nat : Type\n| zero : Nat\n| succ : Nat -> Nat\n";
    let list = "data List {u} (A : Type u) : Type u\n| nil : List A\n| cons : A -> List A -> List A\n";
    let char = "data Char : Type\n| ofNat : Nat -> Char\n";
    let string = "data String : Type\n| ofList : List Char -> String\n";
    let text = "def t : String := \"a\"";
    for good in [
        format!("{nat}{list}{char}{string}"),
        // Not only constructors: what counts is that the long form is a String.
        format!("{nat}{list}def Char : Type := Nat\ndef Char.ofNat (n : Nat) : Char := n\n{string}"),
        format!("{nat}{list}{char}def String : Type := List Char\ndef String.ofList (l : List Char) : String := l\n"),
    ] {
        accept(&format!("{good}{text}"));
    }
    let all_of = |from: &str, to: &str| {
        let all = format!("{nat}{list}{char}{string}");
        assert!(all.contains(from), "{from}");
        all.replace(from, to)
    };
    for bad in [
        all_of("| ofList : List Char -> String\n", ""),
        all_of("List Char -> String", "String -> String"),
        all_of("List Char -> String", "List Nat -> String"),
        all_of("data String : Type\n", "data String : Prop\n"),
        all_of("| ofNat : Nat -> Char\n", ""),
        all_of("Nat -> Char", "Char -> Char"),
        all_of("| cons : A -> List A -> List A\n", ""),
        all_of("| cons : A -> List A -> List A\n", "| cons : A -> List A\n"),
        all_of("data List {u} (A : Type u) : Type u", "data List (A : Type) : Type"),
        all_of("| zero : Nat\n", ""),
    ] {
        reject("no-texts", &format!("{bad}{text}"));
    }
    reject("no-texts", &format!("{}data False : Prop\ntheorem t : False := String.rec (fun _ => False) \"a\"", all_of("| ofList : List Char -> String\n", "")));
    reject("unknown-name", text);
}

/// Whoever reads that a proof rests on nothing must be able to rely on it.
#[test]
fn a_text_rests_on_what_it_is_made_of() {
    let start = START.replace("data String : Type\n| ofList : List Char -> String", "axiom String : Type\naxiom String.ofList : List Char -> String");
    let r = last(&format!("{start}\ndef t : String := \"a\""));
    assert_eq!(r.get("rests_on").unwrap().get("axioms").unwrap().to_string(), r#"["String","String.ofList"]"#);
}

#[test]
fn quotes_can_hold_anything() {
    let mut e = Engine::default();
    syntax::split(START).iter().for_each(|(_, s)| drop(declare(&mut e, s, DEFAULT_BUDGET)));
    for (i, (written, codes)) in [
        (r#""a\"b""#, "97 34 98"),
        (r#""\\n""#, "92 110"),
        (r#""\n\t\r""#, "10 9 13"),
        (r#""\u{e9}é""#, "233 233"),
        (r#""\u{0}""#, "0"),
        (r#""\u{202e}'--|:=""#, "8238 39 45 45 124 58 61"),
        (r#""\u{10ffff}""#, "1114111"),
    ]
    .iter()
    .enumerate()
    {
        let list = codes.split(' ').rev().fold("List.nil".to_string(), |l, c| format!("(List.cons (Char.ofNat {c}) {l})"));
        let r = declare(&mut e, &format!("theorem a{i} : Eq {written} (String.ofList {list}) := Eq.refl"), DEFAULT_BUDGET);
        assert_eq!(r.str("verdict"), Some("admitted"), "{r}");
        // What is printed can be read again.
        let r = declare(&mut e, &format!("theorem b{i} : {} := a{i}", r.str("statement").unwrap()), DEFAULT_BUDGET);
        assert_eq!(r.str("verdict"), Some("admitted"), "{r}");
    }
    for bad in [r#""a"#, r#""a\""#, r#""\q""#, r#""\u""#, r#""\u{}""#, r#""\u{d800}""#, r#""\u{110000}""#, r#""\u{+41}""#, "\"a\u{200b}b\"", "\"\u{202e}\"", "\"e\u{301}\"", "\"a\tb\"", "\"\u{a0}\""] {
        reject("syntax", &after(&format!("def t : String := {bad}")));
    }
}

/// An `evidence` command follows the same rules, so it can have quotes too.
#[test]
fn commands_can_have_quotes() {
    let mut e = Engine::default();
    declare(&mut e, "axiom P : Prop", DEFAULT_BUDGET);
    declare(&mut e, r#"evidence e : P by "test \"a b\" = \"a b\"""#, DEFAULT_BUDGET);
    let status = e.status().to_string();
    assert!(status.contains(r#""command":"test \"a b\" = \"a b\"""#), "{status}");
}

#[test]
fn long_texts_end_in_time() {
    let a = "a".repeat(60_000);
    accept(&after(&format!("theorem t : Eq \"{a}\" \"{a}\" := Eq.refl")));
    reject("type-mismatch", &after(&format!("theorem t : Eq \"{a}b\" \"{a}c\" := Eq.refl")));
    let r = last(&after(&format!("theorem t : Eq (length (String.1 \"{a}\")) 60000 := Eq.refl")));
    assert_eq!(r.str("verdict"), Some("limit"), "{r}");
}
