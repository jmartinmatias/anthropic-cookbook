//! Proofs by steps. The steps are not trusted: they write a term, which the kernel
//! judges like any other. So the question here is whether they find what they should,
//! say clearly what went wrong, and always end.
mod common;
use common::*;
use lunna::engine::{DEFAULT_BUDGET, Engine};
use lunna::json::Json;
use lunna::syntax;

const START: &str = include_str!("../referee/start.lunna0");

fn after(text: &str) -> String {
    format!("{START}\n{text}")
}

#[track_caller]
fn goals(text: &str) -> Vec<Json> {
    let r = last(&after(text));
    assert_eq!(r.str("verdict"), Some("incomplete"), "{r}");
    let Some(Json::List(l)) = r.get("goals") else { panic!("{r}") };
    l.clone()
}

fn place(r: &Json) -> (u64, u64) {
    let n = |k: &str| r.get(k).and_then(|v| v.to_string().parse().ok()).unwrap_or(0);
    (n("line"), n("column"))
}

#[test]
fn the_example_holds() {
    let mut e = Engine::default();
    for (_, s) in syntax::split(include_str!("../examples/steps.lunna0")) {
        let r = declare(&mut e, &s, DEFAULT_BUDGET);
        assert!(matches!(r.str("verdict"), Some("admitted" | "declared")), "{r}");
    }
}

#[test]
fn each_step_does_its_part() {
    for good in [
        "theorem t (P : Prop) (p : P) : P := by use p",
        "theorem t (P Q : Prop) : P -> Q -> P := by take p q use p",
        "theorem t (P Q : Prop) : P -> Q -> P := by take use h",
        "theorem t (P Q : Prop) (h : And P Q) : And Q P := by split h | intro p q use And.intro use q use p",
        "theorem t (P Q : Prop) (h : Or P Q) : Or Q P := by split h | right q use Or.left q | left p use Or.right p",
        "theorem t (m n : Nat) (h : Eq m n) : Eq (add m 1) (add n 1) := by rewrite h use Eq.refl",
        "theorem t (m n : Nat) (h : Eq m n) : Eq (add m 1) (add n 1) := by rewrite <- h use Eq.refl",
        "theorem t (m n : Nat) (h : Eq m n) : Eq n m := by have g : Eq m m := Eq.refl rewrite h use Eq.refl",
        "theorem t (P Q R : Prop) (f : P -> Q) (g : Q -> R) (p : P) : R := by have q : Q use f use p use g q",
        "theorem t (n : Nat) : Eq (add 0 n) n := by split n | zero use Eq.refl | succ k ih rewrite ih use Eq.refl",
        "theorem t (f : False) : Eq 0 1 := by split f",
        "theorem t : Exists (fun n => Eq (add n 1) 3) := by use Exists.intro 2 use Eq.refl",
        "theorem t (P : Prop) (p : P) : P := by have g : P := (by use p) use g",
        "theorem t (P : Prop) (p : P) : And P P := And.intro (by use p) (by auto)",
        "def t (n : Nat) : Nat := by split n use 0 use ih",
    ] {
        accept(&after(good));
    }
}

/// Names from the steps before, holes in a step, and more than one type of value.
#[test]
fn split_knows_each_kind_of_data() {
    for good in [
        // The length is replaced where it stands.
        "theorem t {A : Type} (n : Nat) (v : Vec A n) : Eq n n := by split v use Eq.refl use Eq.refl",
        "theorem t (m n : Nat) (h : Eq m n) : Eq n m := by split h use Eq.refl",
        // What depends on `n` comes along, so `h` is about the new values in each case.
        "theorem t (P : Nat -> Prop) (n : Nat) (h : P (add 0 n)) (g : (k : Nat) -> P k) : P n := by split n use h use g _",
        "theorem t (P : Prop) (h : Exists (fun (n : Nat) => P)) : P := by split h | intro n p use p",
        // Types that hold each other.
        "theorem t (n : Nat) (h : Even n) : Eq n n := by split h use Eq.refl use Eq.refl",
        "theorem t (p : Pair Nat Nat) : Eq (swap (swap p)) p := by split p use Eq.refl",
        "theorem t (b : Bool) : Eq (not (not b)) b := by split b auto auto",
        "theorem t (f : Nat -> Bool) (n : Nat) (h : Eq (not (f n)) Bool.no) : Eq (f n) Bool.yes := by split (f n) auto auto",
        // What the fixed part of a type is about stays as it is: here `s`, and `n` below it.
        "theorem t (s : Sub (fun n => Eq n 1)) (h : Eq (Sub.1 s) 1) (P : Prop) (p : P) : P := by split h use p",
        "theorem t (n : Nat) (f : Eq n 0 -> Nat) (e : Eq n 0) (h : Eq (f e) n) (P : Prop) (p : P) : P := by split h use p",
    ] {
        accept(&after(good));
    }
}

#[test]
fn auto_finds_small_proofs() {
    for good in [
        "theorem t (P Q R : Prop) (h : And P (Or Q R)) : Or (And P Q) (And P R) := by auto",
        "theorem t (P Q : Prop) (h : Not (Or P Q)) : And (Not P) (Not Q) := by auto",
        "theorem t (P Q : Prop) (h : P) (n : Not P) : Q := by auto",
        "theorem t (P : Nat -> Prop) (h : (n : Nat) -> P n -> P (Nat.succ n)) (z : P 0) : P 3 := by auto",
        "theorem t : Exists (fun n => Eq (add n 1) 3) := by auto",
        "theorem t (m n : Nat) : Eq (add (Nat.succ m) n) (Nat.succ (add m n)) := by split n auto auto",
        "theorem t (n : Nat) : Eq (mul 1 n) n := by split n auto auto",
        "theorem t (a b c : Nat) : Eq (add (add a b) c) (add a (add b c)) := by split c auto auto",
    ] {
        accept(&after(&format!("def Not (P : Prop) : Prop := P -> False\n{good}")));
    }
}

/// No way of writing it makes a false statement true.
#[test]
fn nothing_false_is_shown() {
    for bad in [
        "theorem t : False := by auto",
        "theorem t : Eq 0 1 := by auto",
        "theorem t (n : Nat) : Eq (mul 0 n) n := by split n auto auto",
        "theorem t (P Q : Prop) (h : Or P Q) : P := by auto",
        "theorem t (P Q : Prop) (h : P -> Q) (q : Q) : P := by auto",
        "theorem t (P : Nat -> Prop) (h : Exists P) : P 0 := by auto",
        "theorem t (P : Prop) (h : (P -> False) -> False) : P := by auto",
        "theorem t (P : Prop) : P := by have h : P auto use h",
    ] {
        let r = last(&after(bad));
        assert_eq!(r.str("verdict"), Some("incomplete"), "{bad}\n{r}");
    }
    // A fact that is known to be there is used, and shows up as what the proof rests on.
    let r = last(&after("theorem t : Eq 0 1 := by auto all_same"));
    assert!(r.to_string().contains("all_same"), "{r}");
}

/// A step that fails names the reason, its own place and the goals that were open.
#[test]
fn a_wrong_step_says_why_and_where() {
    for (code, column, bad) in [
        ("nothing-to-take", 39, "theorem t (n : Nat) : Eq n n := by take x"),
        ("no-such-goal", 47, "theorem t (n : Nat) : Eq n n := by split n | nope auto"),
        ("not-an-equation", 47, "theorem t (P : Prop) (p : P) : P := by rewrite p"),
        ("nothing-left", 49, "theorem t (P : Prop) (p : P) : P := by use p use p"),
        ("type-mismatch", 45, "theorem t (P Q : Prop) (p : P) : Q := by use p"),
        ("nothing-to-rewrite", 56, "theorem t (n : Nat) (h : Eq 0 n) : Eq 1 1 := by rewrite h auto"),
        ("nothing-to-split", 46, "theorem t (P : Prop) (p : P) : P := by split P"),
        ("hidden-part", 74, "theorem t (P : Prop) (h : Exists (fun (n : Nat) => P)) : Nat := by split h use a"),
        ("unknown-name", 43, "theorem t (P : Prop) (p : P) : P := by use q"),
        ("self-reference", 0, "theorem t (P : Prop) : P := by use t"),
    ] {
        let r = last(&after(bad));
        assert_eq!((r.str("verdict"), r.str("code")), (Some("rejected"), Some(code)), "{bad}\n{r}");
        let step = r.str("name").is_some() && column > 0;
        assert!(!step || place(&r).1.abs_diff(column) <= 3, "{bad}\n{r}");
    }
    let r = last(&after("theorem t (n : Nat) : Eq n n := by\n  split n\n  | zero use Eq.refl\n  | succ k ih use k"));
    assert_eq!((r.str("code"), place(&r)), (Some("type-mismatch"), (4, 19)), "{r}");
    assert_eq!(r.get("open_goals").map(|g| g.to_string()), Some("[\"succ\"]".into()), "{r}");
}

/// The report tells an agent to go to a goal by its name, so each name must be one that
/// can be written.
#[test]
fn each_open_goal_can_be_gone_to() {
    for start in [
        "theorem t (P Q : Prop) (p : P) : Q := by auto",
        "theorem t (P Q : Prop) (f : P -> P -> Q) : Q := by use f",
        "theorem t (n : Nat) (P : Nat -> Prop) : P n := by split n",
        "theorem t (P : Nat -> Prop) : Exists P := by use Exists.intro",
        "theorem t (P : Prop) (h : And P P) (l : List P) : P -> False := by split l",
        "theorem t (P Q : Prop) (h : P -> Q) : Q := by have h : P",
    ] {
        for g in goals(start) {
            let r = last(&after(&format!("{start} | {}", g.str("goal").unwrap())));
            assert_eq!(r.str("verdict"), Some("incomplete"), "{r}");
        }
    }
}

/// What `auto` can't show stays open, and the steps for other goals still run.
#[test]
fn every_open_goal_is_listed() {
    let g = goals("theorem t (n : Nat) : Eq (mul 0 n) 0 := by split n");
    assert_eq!(g.iter().map(|g| g.str("goal").unwrap()).collect::<Vec<_>>(), ["zero", "succ"]);
    let g = goals("theorem t (P Q : Prop) (h : Or P Q) (f : Q -> P) : P := by split h | right q use f ?x | left p auto");
    assert_eq!((g.len(), g[0].str("goal"), g[0].str("wanted")), (1, Some("x"), Some("Q")), "{g:?}");
    let g = goals("theorem t (P Q : Prop) (p : P) : And Q P := by use And.intro auto auto");
    assert_eq!((g.len(), g[0].str("wanted"), g[0].str("auto")), (1, Some("Q"), Some("found nothing")), "{g:?}");
    assert!(g[0].get("skipped").is_none(), "{g:?}");
    // Steps that nobody ran must not look as if they had been checked.
    let g = goals("theorem t (P Q : Prop) (p : P) : Q := by\n  auto\n  use nonsense\n  use p");
    assert_eq!(g[0].get("skipped").map(place), Some((3, 7)), "{g:?}");
}

#[test]
fn steps_stand_only_where_a_proof_does() {
    reject("syntax", "theorem t : (by auto) := t");
    reject("syntax", "theorem t : Prop := by");
    reject("syntax", "theorem t (P : Prop) (p : P) : P := by have g : P := by use p use g");
    // Words from elsewhere come with the word that is used here.
    for (theirs, ours) in [("intro", "take"), ("rw", "rewrite"), ("induction", "split"), ("exact", "use")] {
        let r = last(&format!("theorem t (P : Prop) (p : P) : P := by {theirs} p"));
        assert!(r.str("code") == Some("syntax") && r.to_string().contains(&format!("`{ours}`")), "{r}");
    }
    // The words of the steps are still free as names. In a step, they need parentheses.
    accept("def split (use : Prop) : Prop := use\ntheorem t (auto : Prop) (take : auto) : auto := by use (take)");
    reject("syntax", "theorem t (auto : Prop) (take : auto) : auto := by use take");
}

/// The proof that the steps wrote goes on the record like any other.
#[test]
fn what_is_kept_is_the_term() {
    let term = |value: &str| {
        let mut e = Engine::default();
        let text = after(&format!("theorem t (P Q : Prop) (h : P -> Q) (p : P) : Q := {value}"));
        syntax::split(&text).iter().for_each(|(_, s)| drop(declare(&mut e, s, DEFAULT_BUDGET)));
        e.export().unwrap().last().unwrap().clone()
    };
    assert_eq!(term("by use h use p"), term("h p"));
}

/// Steps in any order, right or wrong: always a verdict, never a broken promise.
#[test]
fn any_steps_end_in_a_verdict() {
    let claims = [
        "(m n : Nat) (h : Eq m n) : Eq (add n 0) (add 0 m)",
        "(P Q : Prop) (h : Or P Q) (g : And P Q -> False) : Or Q P",
        "{A : Type} (n : Nat) (v : Vec A n) (h : Eq n (Nat.succ n)) : False",
        "(n : Nat) (h : Even n) : Exists (fun k => Even (add n k))",
        "(P : Nat -> Prop) (h : (n : Nat) -> P n) : And (P 0) (Exists P)",
        "(A : Type) (l : List A) : Eq (length l) (length l)",
        "(q : Quot (@Eq Nat)) : Nat",
        "(p : Pair Nat Bool) (f : Pair Nat Bool -> Nat) : Eq (f p) (f (Pair.mk (Pair.1 p) (Pair.2 p)))",
    ];
    let words = [
        "take", "take x", "take x y", "split h", "split n", "split v", "split l", "split p", "split q", "split x", "split ih",
        "split (add 0 n)", "use h", "use h _", "use ?a", "use Eq.refl", "use Exists.intro", "use Exists.intro 0", "use 0", "use And.intro",
        "use fun x => ?b", "use Nat.rec", "use _", "rewrite h", "rewrite <- h", "rewrite ih", "rewrite zero_add",
        "rewrite <- zero_add", "rewrite (zero_add ?n)", "have h : False", "have g : Eq 0 0 := Eq.refl", "have k : Nat",
        "have k : _", "auto", "auto zero_add", "auto h", "| zero", "| succ k ih", "| intro x y", "| cons", "| main", "| x a b c d",
        "| h", "use (by auto)", "use (by take)", "use Quot.lift", "split (add ?k 0)", "use all_same _ _",
    ];
    let work = move || {
        let mut e = Engine::default();
        syntax::split(START).iter().for_each(|(_, s)| drop(declare(&mut e, s, DEFAULT_BUDGET)));
        let mut seed = 11u64;
        let mut pick = |n: usize| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as usize % n
        };
        // Like an agent: one more step at a time, and what is refused is taken back.
        let (mut shown, mut deepest, mut tries) = ([0; 8], 0, 0);
        for round in 0..400 {
            let claim = claims[round % claims.len()];
            let mut steps: Vec<&str> = vec![];
            for _ in 0..25 {
                steps.push(words[pick(words.len())]);
                tries += 1;
                let text = format!("theorem r{tries} {claim} := by\n  {}", steps.join("\n  "));
                let r = declare(&mut e, &text, 300_000);
                assert_ne!(r.str("code"), Some("internal"), "{text}\n{r}");
                assert_ne!(r.str("code"), Some("syntax"), "{text}\n{r}");
                match r.str("verdict") {
                    Some("admitted") => {
                        shown[round % claims.len()] += 1;
                        break;
                    }
                    Some("incomplete") => deepest = deepest.max(steps.len()),
                    Some("rejected" | "limit" | "error") => drop(steps.pop()),
                    _ => panic!("{text}\n{r}"),
                }
            }
        }
        let proved = shown.iter().filter(|n| **n > 0).count();
        assert!(proved >= 6 && deepest > 8, "{shown:?} {deepest}");
    };
    std::thread::Builder::new().stack_size(1 << 30).spawn(work).unwrap().join().unwrap();
}

/// Steps that make a lot of work end with `limit`, and soon.
#[test]
fn hard_steps_end() {
    let many = |n: usize, s: &str| s.repeat(n);
    let deep = |n: usize| format!("{}auto{}", "use (by ".repeat(n), ")".repeat(n));
    for text in [
        format!("theorem t (n : Nat) : Eq n n := by {}", many(20_000, "split n ")),
        format!("theorem t (n : Nat) : Eq n n := by {}", many(20_000, "have h : Nat ")),
        format!("theorem t (n : Nat) (h : Eq n (add n 0)) : Eq n n := by {}", many(20_000, "rewrite h ")),
        format!("theorem t : False := by {}", many(5_000, "auto ")),
        format!("theorem t : False := by {}", many(5_000, "have h : False auto ")),
        format!("theorem t (P : Prop) (p : P) : P := by {}", deep(200)),
        format!("theorem t (P : Prop) (p : P) : P := by {}", deep(20_000)),
        format!("theorem t : False := by auto {}", many(2_000, "all_same zero_add congr ")),
        format!("theorem t {} : Eq 0 1 := by auto", many(1_000, "(a : Nat) ")),
        format!("theorem t {} : False := by auto", many(300, "(h : Or False (Or False False)) ")),
        format!("theorem t : {} False := by take auto", many(2_000, "Nat -> ")),
        "theorem t (h : (n : Nat) -> Eq n (Nat.succ n)) : False := by auto h".into(),
        "theorem t (f : (P : Prop) -> P -> P) : False := by auto".into(),
        "theorem t : Eq (mul 99999 99999) (mul 99998 99999) := by split (mul 99999 99999) auto auto".into(),
    ] {
        let start = std::time::Instant::now();
        let r = last(&after(&text));
        assert!(["limit", "rejected", "incomplete", "error", "admitted"].contains(&r.str("verdict").unwrap()), "{r}");
        assert_ne!(r.str("code"), Some("internal"), "{r}");
        assert!(start.elapsed().as_secs() < 20, "{:?} {}", start.elapsed(), &text[..60]);
    }
}
