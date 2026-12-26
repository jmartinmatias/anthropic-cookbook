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
