//! Numbers, fast arithmetic, and what a failed calculation reports.
mod common;
use common::{accept, declare, last, reject};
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
const LICENCES: &str = include_str!("../referee/licences.lunna0");

/// The numbers and proofs of the division example.
fn proofs() -> &'static str {
    &DIVISION[DIVISION.find("theorem chain").unwrap()..DIVISION.find("-- These need").unwrap()]
}

/// A theorem that says what division is, and rests on nothing, is a licence. All
/// others in `licences.lunna0` are true, and look like one.
#[test]
fn only_a_proof_gives_a_licence() {
    let mut e = Engine::default();
    let mut given = vec![];
    for (_, s) in syntax::split(&format!("{START}\n{}\n{LICENCES}", proofs())) {
        let r = declare(&mut e, &s, DEFAULT_BUDGET);
        assert_eq!(r.str("verdict"), Some("admitted"), "{r}");
        if let Some(l) = r.get("from_now_on") {
            given.push(format!("{}: {} is {}", r.str("name").unwrap(), l.str("name").unwrap(), l.str("computes_as").unwrap()));
        }
    }
    assert_eq!(
        given,
        ["div_is_division: div is division", "rest_is_rest: rest is remainder", "big.div_licence: big.div is division",
         "big.rest_licence: big.rest is remainder", "div_or_7_licence: div_or_7 is division"]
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
    // The same without the licence.
    let mut e = Engine::default();
    let before = &DIVISION[..DIVISION.find("theorem div_is_division").unwrap()];
    syntax::split(before).iter().for_each(|(_, s)| drop(declare(&mut e, s, DEFAULT_BUDGET)));
    for (_, s) in &syntax::split(claims)[..3] {
        let r = declare(&mut e, s, DEFAULT_BUDGET);
        assert_eq!(r.str("verdict"), Some("limit"), "{r}");
    }
}

/// What a run has shown may turn out false later, so that is no licence either.
#[test]
fn evidence_gives_no_licence() {
    let mut e = Engine::default();
    let says = "Eq (almost_mul (add (mul (Nat.succ (add r s)) q) r) (Nat.succ (add r s))) q";
    syntax::split(START).iter().for_each(|(_, s)| drop(declare(&mut e, s, DEFAULT_BUDGET)));
    declare(&mut e, &format!("evidence tested : (q r s : Nat) -> {says} by \"true\""), DEFAULT_BUDGET);
    let run = [("op", "run".into()), ("name", "tested".into()), ("command", "true".into()), ("exit", 0u64.into()), ("log_tail", "".into()), ("log_sha256", "".into())];
    let r = e.apply(&obj(run)).unwrap();
    assert_eq!(r.str("verdict"), Some("attested"), "{r}");
    let r = declare(&mut e, &format!("theorem t (q r s : Nat) : {says} := tested q r s"), DEFAULT_BUDGET);
    assert_eq!((r.str("verdict"), r.get("from_now_on")), (Some("admitted"), None), "{r}");
    let r = declare(&mut e, "theorem u : Eq (almost_mul 7 2) 3 := Eq.refl", DEFAULT_BUDGET);
    assert_eq!(r.str("code"), Some("type-mismatch"), "{r}");
}
