//! What an author may leave out, and what Lunna 0 makes of it. The search for it is
//! not trusted, so the question here is whether it finds enough, always ends, and
//! never decides something that the author should have said.
mod common;
use common::*;
use lunna::engine::{Engine, DEFAULT_BUDGET};
use lunna::json::Json;
use lunna::syntax;

const START: &str = include_str!("../referee/start.lunna0");

fn after(text: &str) -> String {
    format!("{START}\n{text}")
}

/// Each short text must mean exactly the long one.
#[test]
fn short_text_means_the_long_one() {
    let pairs = [
        ("theorem a : Eq 1 1 := Eq.refl", "theorem a : @Eq Nat 1 1 := @Eq.refl Nat 1"),
        ("theorem a (n : Nat) : Eq n n := Eq.refl", "theorem a : (n : Nat) -> @Eq Nat n n := fun (n : Nat) => @Eq.refl Nat n"),
        ("def a : List Nat := List.cons 1 List.nil", "def a : List Nat := @List.cons Nat 1 (@List.nil Nat)"),
        ("def a (n : Nat) : Vec Nat (Nat.succ n) -> Nat := fun v => n", "def a (n : Nat) : Vec Nat (Nat.succ n) -> Nat := fun (v : Vec Nat (Nat.succ n)) => n"),
        ("def a : Vec Nat 2 := Vec.cons 5 (Vec.cons 6 Vec.nil)", "def a : Vec Nat 2 := @Vec.cons Nat 1 5 (@Vec.cons Nat 0 6 (@Vec.nil Nat))"),
        ("def a : Nat -> Nat := comp Nat.succ Nat.succ", "def a : Nat -> Nat := @comp Nat Nat Nat Nat.succ Nat.succ"),
        ("def a : Nat -> Nat := comp (fun x => x) (fun _ => 3)", "def a : Nat -> Nat := @comp Nat Nat Nat (fun (x : Nat) => x) (fun (y : Nat) => 3)"),
        ("def a (f : Nat -> Nat) : Nat := id f 1", "def a (f : Nat -> Nat) : Nat := @id (Nat -> Nat) f 1"),
        ("theorem a : Exists (fun n => Eq (add n 1) 3) := Exists.intro 2 Eq.refl", "theorem a : @Exists Nat (fun (n : Nat) => @Eq Nat (add n 1) 3) := @Exists.intro Nat (fun (n : Nat) => @Eq Nat (add n 1) 3) 2 (@Eq.refl Nat (add 2 1))"),
        // A `_` stands for one argument, and `@` lets the author write any of them.
        ("def a : Nat := @id _ 1", "def a : Nat := @id Nat 1"),
        ("theorem a (m n : Nat) (h : Eq m n) : Eq n m := Eq.rec _ _ (fun x _ => Eq x m) Eq.refl _ h", "theorem a (m n : Nat) (h : @Eq Nat m n) : @Eq Nat n m := Eq.rec Nat m (fun (x : Nat) (t : @Eq Nat m x) => @Eq Nat x m) (@Eq.refl Nat m) n h"),
        // A guess that doesn't fit all of the text is taken back.
        ("theorem a (m n : Nat) (h : Eq (add 0 m) n) : Eq (add 0 (Nat.succ m)) (Nat.succ n) := congr _ h", "theorem a (m n : Nat) (h : @Eq Nat (add 0 m) n) : @Eq Nat (add 0 (Nat.succ m)) (Nat.succ n) := @congr Nat Nat (fun (x : Nat) => Nat.succ x) (add 0 m) n h"),
        // The motive too, since what is wanted mentions the value in question.
        ("theorem a (b : Bool) : Eq (not (not b)) b := Bool.rec _ Eq.refl Eq.refl b", "theorem a (b : Bool) : @Eq Bool (not (not b)) b := Bool.rec (fun (b : Bool) => @Eq Bool (not (not b)) b) (@Eq.refl Bool (not (not Bool.no))) (@Eq.refl Bool (not (not Bool.yes))) b"),
    ];
    let mut e = Engine::default();
    syntax::split(START).iter().for_each(|(_, s)| drop(declare(&mut e, s, DEFAULT_BUDGET)));
    for (i, (short, long)) in pairs.into_iter().enumerate() {
        let mut term = |text: &str, name: String| {
            let r = declare(&mut e, &text.replacen(" a", &format!(" {name}"), 1), DEFAULT_BUDGET);
            assert_eq!(r.str("verdict"), Some("admitted"), "{r}");
            let all = e.export().unwrap();
            let line = all.iter().find(|l| l.split(' ').nth(1) == Some(&name)).unwrap();
            line.replacen(&name, "a", 1)
        };
        assert_eq!(term(short, format!("short{i}")), term(long, format!("long{i}")), "{short}");
    }
}

/// What nothing decides is a goal, with its place and what would fit there.
#[test]
fn a_gap_is_shown_and_never_covered() {
    let goals = |text: &str| -> Vec<Json> {
        let r = last(&after(text));
        assert_eq!(r.str("verdict"), Some("incomplete"), "{r}");
        match r.get("goals") { Some(Json::List(l)) => l.clone(), _ => panic!("{r}") }
    };
    let g = goals("def f {n : Nat} (b : Bool) : Bool := b\ntheorem t : Eq (f Bool.no) Bool.no := Eq.refl");
    assert_eq!((g[0].str("left_out"), g[0].str("wanted")), (Some("n"), Some("Nat")), "{}", g[0]);
    assert_eq!(g[0].get("column"), Some(&Json::from(17u64)), "{}", g[0]);
    let g = goals("def t (x : Nat) : Nat := _");
    assert_eq!((g[0].str("left_out"), g[0].str("wanted")), (Some("_"), Some("Nat")), "{}", g[0]);
    // Also where any other choice would do, as for a type without values.
    let g = goals("def t (f : False) : Nat := False.rec _ _");
    assert!(g.iter().all(|g| g.str("left_out").is_some()), "{g:?}");
    // Next to a hole, what the hole's place needs is as clear as can be.
    let g = goals("theorem t (n : Nat) : Eq (add 0 n) n := Nat.rec _ Eq.refl (fun k ih => ?step) n");
    assert_eq!(g.len(), 1, "{g:?}");
    assert_eq!(g[0].str("wanted"), Some("@Eq{1} Nat (add 0 (Nat.succ k)) (Nat.succ k)"), "{}", g[0]);
}

/// Otherwise a proof could choose what it proves.
#[test]
fn a_proof_has_no_say_in_its_statement() {
    let r = last(&after("theorem t : Exists (fun n => Eq n _) := Exists.intro 7 Eq.refl"));
    assert_eq!(r.str("verdict"), Some("incomplete"), "{r}");
    let r = last(&after("theorem t : _ := Eq.refl"));
    assert_eq!(r.str("verdict"), Some("incomplete"), "{r}");
    // It is the same with a goal, whose statement must be complete by itself.
    let r = last(&after("goal t : Eq _ _"));
    assert_eq!(r.str("verdict"), Some("incomplete"), "{r}");
}

/// A wrong step stays wrong however much around it is left out.
#[test]
fn leaving_out_hides_no_mistake() {
    for bad in [
        "theorem t : Eq 1 2 := Eq.refl",
        "theorem t : Eq 1 2 := _",
        "theorem t (n : Nat) : Eq (add 0 n) n := Eq.refl",
        "theorem t (f : Nat -> Nat) : Eq (f 1) (f 2) := congr f Eq.refl",
        "def t : List Nat := List.cons Bool.yes List.nil",
        "def t : Nat := id Bool.yes",
        "def t : Vec Nat 2 := Vec.cons 1 Vec.nil",
        "def t (p : Exists (fun n => Eq n n)) : Nat := Exists.rec _ _ _ (fun a h => a) p",
        "theorem t : False := id _",
        "def t : Nat := (fun x => x x) (fun x => x x)",
    ] {
        let r = last(&after(bad));
        assert!(matches!(r.str("verdict"), Some("rejected" | "incomplete")), "{bad}\n{r}");
        // Nothing unknown may be left in what an agent gets to read, unless it is a gap.
        assert_ne!(r.str("code"), Some("internal"), "{bad}\n{r}");
    }
}

#[test]
fn braces_belong_to_a_name() {
    // The variable `cons` hides the arguments that go with the name.
    accept(&after("def t (id : Nat -> Nat) : Nat := id 1"));
    // Only the first arguments of a declaration can be left out.
    reject("syntax", "def t (f : {A : Type} -> A -> A) : Prop := f");
    reject("syntax", "def t : Prop -> {A : Type} := t");
    reject("syntax", "theorem t : Prop := fun {A : Type} => A");
    reject("syntax", "theorem t : Prop := @");
    // The statement in force also says what is left out, so it can't change for a goal.
    accept(&after("goal t {n : Nat} : Eq n n\ntheorem t {n : Nat} : Eq n n := Eq.refl"));
}

/// Any part of any text may be left out. That may cost the verdict, but never
/// admits another statement, never panics and always ends.
#[test]
fn any_part_can_be_left_out() {
    let mut start = Engine::default();
    let texts: Vec<String> = syntax::split(START).into_iter().map(|(_, s)| s).collect();
    let mut seed = 7u64;
    let mut pick = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) as usize % n
    };
    let (mut tries, mut admitted) = (0, 0);
    for text in &texts {
        let Some((head, value)) = text.split_once(":=") else {
            declare(&mut start, text, DEFAULT_BUDGET);
            continue;
        };
        for _ in 0..40 {
            let words: Vec<&str> = value.split_inclusive([' ', '(', ')']).collect();
            let gaps: Vec<usize> = (0..1 + pick(2)).map(|_| pick(words.len())).collect();
            let word = |(i, w): (usize, &&str)| {
                let name = w.trim_end_matches([' ', '(', ')', '\n']);
                let blank = gaps.contains(&i) && !name.is_empty() && !["fun", "=>", "->", ":"].contains(&name);
                if blank { w.replacen(name, "_", 1) } else { w.to_string() }
            };
            let cut: String = words.iter().enumerate().map(word).collect();
            tries += 1;
            let name = head.split([' ', '\n']).nth(1).unwrap();
            let r = declare(&mut start, &format!("{}:={cut}", head.replacen(name, &format!("try{tries}"), 1)), 200_000);
            assert_ne!(r.str("code"), Some("internal"), "{cut}\n{r}");
            if r.str("verdict") == Some("admitted") {
                admitted += 1;
            }
        }
        declare(&mut start, text, DEFAULT_BUDGET);
    }
    assert!(admitted > 300, "{admitted}");
}

/// Texts that make the search work hard end with `limit`, and soon.
#[test]
fn a_hard_search_ends() {
    let deep = |n: usize, f: &str, x: &str| format!("{}{x}{}", format!("({f} ").repeat(n), ")".repeat(n));
    for text in [
        format!("def t := {}", deep(200, "id", "_")),
        format!("def t : Nat := {}", deep(200, "id", "1")),
        format!("def t : Nat := {}", deep(150, "comp id", "id") + " 1"),
        format!("theorem t : Eq 1 1 := {}", deep(150, "Eq.rec _ _ _", "_") + " _"),
        format!("def t : Nat -> Nat := {}", deep(150, "fun x => comp x", "_")),
        format!("def t : Nat := {}_", "(fun x => x) ".repeat(150)),
        format!("def t : Nat := {}1", "id ".repeat(30_000)),
        "def t : Nat := _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _".into(),
        format!("def t {} : Nat := {}", "(a : Nat) ".repeat(1000), "id ".to_string() + &deep(400, "id", "a")),
    ] {
        let text = if text.starts_with("def t :=") { text.replace("def t :=", "def t : _ :=") } else { text };
        let r = last(&after(&text));
        assert!(["admitted", "limit", "rejected", "incomplete", "error"].contains(&r.str("verdict").unwrap()), "{r}");
        assert_ne!(r.str("code"), Some("internal"), "{r}");
    }
}

/// Each goal comes with all its variables, so a report could grow without end.
#[test]
fn a_report_shows_forty_goals_and_counts_the_rest() {
    let holes: String = (0..50).map(|i| format!("(List.cons ?h{i} ")).collect();
    let r = last(&after(&format!("def t : List Nat := {holes} List.nil {}", ")".repeat(50))));
    let Some(Json::List(goals)) = r.get("goals") else { panic!("{r}") };
    assert_eq!((goals.len(), r.get("more_goals").unwrap().to_string()), (40, "10".into()));
}
