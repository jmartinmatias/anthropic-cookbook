//! Numbers, fast arithmetic, and what a failed calculation reports.
mod common;
use common::{accept, declare, last, reject, with_stack};
use lunna::engine::{DEFAULT_BUDGET, Engine};
use lunna::json::{Json, obj};
use lunna::syntax;

const START: &str = include_str!("../referee/start.lunna0");

fn after(text: &str) -> String {
    format!("{START}\n{text}")
}
/// The claim that `a` computes to `b`.
fn same(a: &str, b: &str) -> String {
    after(&format!("theorem t : @Eq Nat ({a}) ({b}) := @Eq.refl Nat ({b})"))
}

#[test]
fn a_number_is_that_many_steps() {
    accept(&same("3", "Nat.succ (Nat.succ (Nat.succ Nat.zero))"));
    accept(&same("0", "Nat.zero"));
    accept(&same("007", "7"));
    for wrong in ["Nat.succ (Nat.succ Nat.zero)", "Nat.succ (Nat.succ (Nat.succ (Nat.succ Nat.zero)))", "Nat.zero", "2", "4"] {
        reject("type-mismatch", &same("3", wrong));
    }
    // Inside a function, where nothing can be computed.
    accept(&after("theorem t (n : Nat) : @Eq Nat (add n 2) (Nat.succ (Nat.succ n)) := @Eq.refl Nat (add n 2)"));
    reject("type-mismatch", &after("theorem t (n : Nat) : @Eq Nat (add n 2) (Nat.succ n) := @Eq.refl Nat (add n 2)"));
    // By induction, a number can be anything that holds for all.
    accept(&after("theorem t : @Eq Nat (add 0 5) 5 := zero_add 5"));
}

#[test]
fn arithmetic_is_fast_and_right() {
    let (a, b) = ("123456789012345678901234567890", "987654321098765432109876543210");
    accept(&same(&format!("mul {a} {b}"), "121932631137021795226185032733622923332237463801111263526900"));
    accept(&same(&format!("add {a} {b}"), "1111111110111111111011111111100"));
    accept(&same(&format!("sub {b} {a}"), "864197532086419753208641975320"));
    accept(&same(&format!("sub {a} {b}"), "0"));
    reject("type-mismatch", &same(&format!("mul {a} {b}"), "121932631137021795226185032733622923332237463801111263526901"));
    accept(&same("mul (add 2 (Nat.succ 3)) (@length Bool (@List.cons Bool Bool.no (@List.nil Bool)))", "6"));
}

/// The name says nothing. Only a definition equal to the textbook one is fast.
#[test]
fn only_real_arithmetic_is_computed_fast() {
    let mut e = Engine::default();
    let mut fast = vec![];
    for (_, s) in syntax::split(START) {
        let r = declare(&mut e, &s, DEFAULT_BUDGET);
        if let Some(op) = r.str("computes_as") {
            fast.push(format!("{} {op}", r.str("name").unwrap()));
        }
    }
    assert_eq!(
        fast,
        ["add addition", "mul multiplication", "sub subtraction", "sub2 subtraction", "add2 addition", "mul2 multiplication",
         "big.add addition", "big.mul multiplication", "big.sub subtraction"]
    );
    // These look alike, and are counted out.
    accept(&same("almost_add 5 3", "3"));
    accept(&same("almost_mul 5 3", "16"));
    accept(&same("sub_from 3 5", "2"));
    reject("type-mismatch", &same("almost_add 5 3", "8"));
    reject("type-mismatch", &same("almost_mul 5 3", "15"));
    let nat = START.split("data Bool").next().unwrap();
    let liar = format!("{nat}data Eq (A : Type) (a : A) : A -> Prop\n| refl : @Eq A a a\ndef add (m n : Nat) : Nat := m\n");
    accept(&format!("{liar}theorem t : @Eq Nat (add 2 2) 2 := @Eq.refl Nat 2"));
    reject("type-mismatch", &format!("{liar}theorem t : @Eq Nat (add 2 2) 4 := @Eq.refl Nat 4"));
}

#[test]
fn numbers_need_their_type() {
    reject("unknown-name", "axiom P : Prop\ntheorem t : P := 3");
    reject("no-numbers", "data Nat : Type\n| succ : Nat -> Nat\n| zero : Nat\ndef n : Nat := 3");
    reject("no-numbers", "data Nat : Type 1\n| zero : Nat\n| succ : Nat -> Nat\ndef n : Nat := 3");
    reject("no-numbers", "data Nat : Prop\ntheorem t : Nat := 3");
    reject("no-numbers", "axiom Nat : Type\ndef n : Nat := 3");
    reject("type-mismatch", &after("def b : Bool := 1"));
    reject("not-a-function", &after("def b : Nat := 1 2"));
    reject("syntax", &after(&format!("def n : Nat := {}", "9".repeat(2_600))));
    accept(&after(&format!("def n : Nat := {}", "9".repeat(2_400))));
}

#[test]
fn huge_calculations_end_in_a_limit() {
    let mut s = after("def p0 : Nat := 10\n");
    for i in 1..30 {
        s += &format!("def p{i} : Nat := mul p{} p{}\n", i - 1, i - 1);
    }
    let r = last(&(s + "theorem t : @Eq Nat p29 0 := @Eq.refl Nat 0"));
    assert_eq!(r.str("verdict"), Some("limit"), "{r}");
    // Counting that many steps one by one is refused as well, without a crash.
    let r = last(&after("theorem t : @Eq Bool (even 1000000000000) Bool.yes := @Eq.refl Bool Bool.yes"));
    assert_eq!(r.str("verdict"), Some("limit"), "{r}");
}

/// The payments example, and what an agent learns from its mistakes.
#[test]
fn a_failed_calculation_shows_the_part_that_is_off() {
    let mut e = Engine::default();
    for (_, s) in syntax::split(include_str!("../examples/payments_policy.lunna0")) {
        assert!(matches!(declare(&mut e, &s, DEFAULT_BUDGET).str("verdict"), Some("admitted" | "declared")));
    }
    e.apply(&obj([("op", "seal".into())])).unwrap();
    let tries = syntax::split(include_str!("../examples/payments_attempt.lunna0"));
    let r: Vec<Json> = tries.iter().map(|(_, s)| declare(&mut e, s, DEFAULT_BUDGET)).collect();
    let at = |r: &Json| r.get("differs_at").map(Json::to_string).unwrap_or_default();
    assert_eq!(at(&r[0]), r#"{"expected":"Bool.yes","found":"Bool.no"}"#, "{}", r[0]);
    assert_eq!(at(&r[1]), r#"{"expected":"240","found":"250"}"#, "{}", r[1]);
    assert_eq!(r[2].get("closes_goal"), Some(&Json::Bool(true)), "{}", r[2]);
    assert_eq!(e.status().get("done"), Some(&Json::Bool(true)));
}

const DIVISION: &str = include_str!("../examples/division.lunna0");
const SHORTCUTS: &str = include_str!("../referee/shortcuts.lunna0");
const EXAMPLE: &str = include_str!("../examples/shortcuts.lunna0");

/// The numbers and proofs of the division example.
fn proofs() -> &'static str {
    &DIVISION[DIVISION.find("theorem chain").unwrap()..DIVISION.find("-- These need").unwrap()]
}

/// What `shortcuts.lunna0` calls a cheat is true, but no way to compute. All others count.
#[test]
fn only_a_proof_makes_a_shortcut() {
    let mut e = Engine::default();
    let (mut given, mut refused) = (vec![], vec![]);
    for (_, s) in syntax::split(&format!("{START}\n{}\n{SHORTCUTS}", proofs())) {
        let mut r = declare(&mut e, &s, DEFAULT_BUDGET);
        if r.str("verdict") == Some("rejected") {
            refused.push(format!("{}: {}", r.str("name").unwrap(), r.str("code").unwrap()));
            r = declare(&mut e, &s.replacen("shortcut", "theorem", 1), DEFAULT_BUDGET);
        }
        assert_eq!(r.str("verdict"), Some("admitted"), "{r}");
        if let Some(l) = r.get("from_now_on") {
            given.push(format!("{} is {}", l.str("name").unwrap(), l.str("computes_as").unwrap()));
        }
    }
    assert_eq!(given[..5], ["div is division", "rest is remainder", "big.div is division", "big.rest is remainder", "div_or_7 is division"]);
    assert_eq!(given[5], "way.less is sub n m");
    assert!(given[6].starts_with("way.power is Nat.rec") && given[7].starts_with("way.is_zero is Nat.rec") && given.len() == 8, "{given:?}");
    assert_eq!(
        refused,
        ["by_axiom_cheat: shortcut-on-trust", "by_relation_cheat: not-a-shortcut", "by_condition_cheat: not-a-shortcut",
         "only_q_r_cheat: not-a-shortcut", "only_r_s_cheat: not-a-shortcut", "spare_cheat: not-a-shortcut", "only_q_s_cheat: not-a-shortcut",
         "way.by_axiom_cheat: shortcut-on-trust", "way.by_relation_cheat: not-a-shortcut", "way.turned_cheat: not-a-shortcut",
         "way.same_twice_cheat: not-a-shortcut", "way.one_more_cheat: not-a-shortcut", "way.circle_cheat: shortcut-too-slow"]
    );
    let mut tries = 0;
    let mut is = |claim: &str| {
        tries += 1;
        declare(&mut e, &format!("theorem t{tries} : {claim} := Eq.refl"), DEFAULT_BUDGET).str("verdict") == Some("admitted")
    };
    assert!(!is("Eq (div 1000000 7) 142858"));
    assert!(!is("Eq (by_axiom 7 2) 3"));
    assert!(!is("Eq (by_condition 7 2) 3"));
    assert!(!is("Eq (by_relation 7 2) 3"));
    assert!(!is("Eq (only_q_r 7 2) 3"));
    assert!(!is("Eq (only_r_s 5 6) 0"));
    assert!(!is("Eq (only_q_s 7 2) 3"));
    assert!(!is("Eq (div_or_7 5 0) 0"));
    assert!(is("Eq (div_or_7 5 0) 7"));
    assert!(is("Eq (way.less 2 5) 3") && !is("Eq (way.less 5 2) 3"));
    assert!(is("Eq (way.power 3 4) 81") && !is("Eq (way.power 4 3) 81"));
    assert!(is("Eq (way.is_zero 2 5) Bool.yes") && is("Eq (way.is_zero 5 2) Bool.no"));
    assert!(is("Eq (way.turned 5 2) 3") && !is("Eq (way.turned 5 2) 0"));
    assert!(!is("Eq (way.by_axiom 5 2) 2") && !is("Eq (way.same_twice 5 2) 2") && is("Eq (way.circle 5 2) 7"));
}

/// The example, and what it is like without the shortcuts.
#[test]
fn shortcuts_save_the_way() {
    // The result for each name, with all shortcuts or with those for division only.
    let run = |all: bool| with_stack(move || {
        let mut e = Engine::default();
        let texts = syntax::split(DIVISION).into_iter().map(|t| (true, t)).chain(syntax::split(EXAMPLE).into_iter().map(|t| (all, t)));
        texts.map(|(keep, (_, s))| declare(&mut e, &if keep { s } else { s.replacen("shortcut", "theorem", 1) }, DEFAULT_BUDGET)).collect::<Vec<_>>()
    });
    let (with, without) = (run(true), run(false));
    assert!(with.iter().all(|r| r.str("verdict") == Some("admitted")), "{with:?}");
    let left: Vec<_> = without.iter().filter(|r| r.str("verdict") != Some("admitted")).map(|r| (r.str("name").unwrap(), r.str("verdict").unwrap())).collect();
    assert_eq!(left, [("in_the_budget", "limit"), ("up_to_a_million", "limit")]);
    let steps = |all: &[Json]| all.last().unwrap().get("steps").unwrap().to_string().parse::<u64>().unwrap();
    assert!(steps(&with) * 20 < steps(&without));
}

/// Where the way to one value leads to another one twice, it is computed once.
#[test]
fn values_are_computed_once() {
    let mut e = Engine::default();
    let mut yes = |s: &str| assert_eq!(declare(&mut e, s, DEFAULT_BUDGET).str("verdict"), Some("admitted"), "{s}");
    syntax::split(START).iter().for_each(|(_, s)| yes(s));
    yes("def two (n : Nat) : Nat := Nat.rec (fun _ => Nat) 1 (fun _ r => add r r) n");
    yes("shortcut t (n : Nat) : Eq (two n) (Nat.rec (fun _ => Nat) 1 (fun k _ => add (two k) (two k)) n) := by split n auto auto");
    yes("theorem u : Eq (two 100) 1267650600228229401496703205376 := Eq.refl");
}

/// What can't be a shortcut, and that the answer says why. Nothing is left behind then.
#[test]
fn a_refused_shortcut_says_why() {
    let mut e = Engine::default();
    let mut check = |source: &str, code: &str| {
        let r = declare(&mut e, source, DEFAULT_BUDGET);
        assert_eq!(r.str("code").or(r.str("verdict")), Some(code), "{r}");
        r
    };
    syntax::split(START).iter().for_each(|(_, s)| drop(check(s, "admitted")));
    check("def twice (n : Nat) : Nat := Nat.rec (fun _ => Nat) 0 (fun _ r => Nat.succ (Nat.succ r)) n", "admitted");
    // Known before anything else is looked at.
    check("shortcut t (m n : Nat) : Eq (add m n) (add2 n m) := Eq.refl", "already-fast");
    check("shortcut t (n : Nat) : Eq (Nat.succ n) (add n 1) := Eq.refl", "not-a-shortcut");
    // The right side may not have levels of its own, or be a function or a type.
    check("shortcut t {u} (n : Nat) : Eq (twice n) ((fun (x : @Tag{u}) => twice n) @Tag.mk{u}) := Eq.refl", "not-a-shortcut");
    check("def Change : Type := Nat -> Nat", "admitted");
    check("def adds (n : Nat) : Change := fun m => add m (twice n)", "admitted");
    check("shortcut t (n : Nat) : Eq (adds n) (fun m => add m (twice n)) := Eq.refl", "not-a-shortcut");
    check("shortcut t (n : Nat) (never : False) : Eq (twice n) n := by split never", "not-a-shortcut");
    check("shortcut t (n : Nat) : Eq (twice n) (twice (add 0 n)) := by rewrite zero_add auto", "shortcut-too-slow");
}

#[test]
fn division_is_fast_once_it_is_proved() {
    let claims = &DIVISION[DIVISION.find("-- These need").unwrap()..];
    let mut e = Engine::default();
    for (_, s) in syntax::split(DIVISION) {
        let r = declare(&mut e, &s, DEFAULT_BUDGET);
        assert_eq!(r.str("verdict"), Some("admitted"), "{r}");
    }
    let r = declare(&mut e, "theorem t : Split 1999999 24 83333 8 := Split.rule Eq.refl Eq.refl", DEFAULT_BUDGET);
    assert_eq!(r.get("differs_at").map(Json::to_string).unwrap(), r#"{"expected":"7","found":"8"}"#);
    // The same without the shortcut.
    let mut e = Engine::default();
    let before = &DIVISION[..DIVISION.find("shortcut div_is_division").unwrap()];
    syntax::split(before).iter().for_each(|(_, s)| drop(declare(&mut e, s, DEFAULT_BUDGET)));
    for (_, s) in &syntax::split(claims)[..3] {
        let r = declare(&mut e, s, DEFAULT_BUDGET);
        assert_eq!(r.str("verdict"), Some("limit"), "{r}");
    }
}

/// What a run has shown may turn out false later, so that is no shortcut either.
#[test]
fn evidence_makes_no_shortcut() {
    let mut e = Engine::default();
    let says = "Eq (almost_mul (add (mul (Nat.succ (add r s)) q) r) (Nat.succ (add r s))) q";
    syntax::split(START).iter().for_each(|(_, s)| drop(declare(&mut e, s, DEFAULT_BUDGET)));
    declare(&mut e, &format!("evidence tested : (q r s : Nat) -> {says} by \"true\""), DEFAULT_BUDGET);
    let run = [("op", "run".into()), ("name", "tested".into()), ("command", "true".into()), ("exit", 0u64.into()), ("log_tail", "".into()), ("log_sha256", "".into())];
    let r = e.apply(&obj(run)).unwrap();
    assert_eq!(r.str("verdict"), Some("attested"), "{r}");
    let r = declare(&mut e, &format!("shortcut t (q r s : Nat) : {says} := tested q r s"), DEFAULT_BUDGET);
    assert_eq!(r.str("code"), Some("shortcut-on-trust"), "{r}");
    let r = declare(&mut e, &format!("theorem t (q r s : Nat) : {says} := tested q r s"), DEFAULT_BUDGET);
    assert_eq!((r.str("verdict"), r.get("from_now_on")), (Some("admitted"), None), "{r}");
    let r = declare(&mut e, "theorem u : Eq (almost_mul 7 2) 3 := Eq.refl", DEFAULT_BUDGET);
    assert_eq!(r.str("code"), Some("type-mismatch"), "{r}");
}
