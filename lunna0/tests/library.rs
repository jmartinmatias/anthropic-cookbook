//! Libraries are read from files that Lean wrote, or that say so. The files here are made on
//! the spot, so that they can also say what Lean never would.
mod common;
use common::with_stack;
use lunna::library::{Fate, Loader};
use std::path::PathBuf;

const START: u64 = 0x10000;
/// An object without fields is just its number: `0` for the empty name, level 0 and [].
const NONE: u64 = 1;

/// Builds a file, object by object. Each gives the address that others refer to it by.
struct File(Vec<u8>);

impl File {
    fn new() -> File {
        File(vec![0; 96])
    }
    fn object(&mut self, mark: u8, count: usize, words: &[u64], flags: &[u8]) -> u64 {
        let at = START + self.0.len() as u64;
        self.0.extend([0, 0, 0, 0, 0, 0, count as u8, mark]);
        words.iter().for_each(|w| self.0.extend(w.to_le_bytes()));
        self.0.extend(flags);
        self.0.resize(self.0.len().next_multiple_of(8), 0);
        at
    }
    fn of(&mut self, mark: u8, fields: &[u64]) -> u64 {
        self.object(mark, fields.len(), fields, &[0; 16])
    }
    fn array(&mut self, all: &[u64]) -> u64 {
        let words: Vec<u64> = [all.len() as u64; 2].iter().chain(all).copied().collect();
        self.object(246, 0, &words, &[])
    }
    fn list(&mut self, all: &[u64]) -> u64 {
        all.iter().rev().fold(NONE, |rest, a| self.of(1, &[*a, rest]))
    }
    fn name(&mut self, text: &str) -> u64 {
        text.split('.').fold(NONE, |before, part| {
            let size = part.len() as u64;
            let part = self.object(249, 0, &[size + 1, size + 1, size], &[part.as_bytes(), &[0]].concat());
            self.of(1, &[before, part])
        })
    }

    // ---- terms
    fn var(&mut self, i: u64) -> u64 {
        self.of(0, &[2 * i + 1])
    }
    /// Level 0 is `Prop`, and 1 is `Type`.
    fn sort(&mut self, level: u64) -> u64 {
        let level = (0..level).fold(NONE, |l, _| self.of(1, &[l]));
        self.of(3, &[level])
    }
    fn constant(&mut self, name: &str) -> u64 {
        let name = self.name(name);
        self.of(4, &[name, NONE])
    }
    fn app(&mut self, f: u64, a: u64) -> u64 {
        self.of(5, &[f, a])
    }
    fn fun(&mut self, ty: u64, body: u64) -> u64 {
        let x = self.name("x");
        self.of(6, &[x, ty, body])
    }
    fn all(&mut self, ty: u64, body: u64) -> u64 {
        let x = self.name("x");
        self.of(7, &[x, ty, body])
    }

    // ---- declarations
    fn declare(&mut self, form: u8, name: &str, ty: u64, more: &[u64], flags: &[u8]) -> u64 {
        let name = self.name(name);
        let base = self.of(0, &[name, NONE, ty]);
        let fields: Vec<u64> = [base].iter().chain(more).copied().collect();
        let body = self.object(0, fields.len(), &fields, flags);
        self.of(form, &[body])
    }
    fn axiom(&mut self, name: &str, ty: u64) -> u64 {
        self.declare(0, name, ty, &[], &[0])
    }
    fn def(&mut self, name: &str, ty: u64, value: u64) -> u64 {
        self.declare(1, name, ty, &[value, NONE, NONE], &[1])
    }
    fn theorem(&mut self, name: &str, ty: u64, value: u64) -> u64 {
        self.declare(2, name, ty, &[value, NONE], &[])
    }

    /// The bytes of the file, for these declarations.
    fn done(mut self, declared: &[u64]) -> Vec<u8> {
        let (imports, all) = (self.array(&[]), self.array(declared));
        let root = self.object(0, 3, &[imports, imports, all], &[]);
        self.0[..6].copy_from_slice(b"olean\x02");
        self.0[80..88].copy_from_slice(&START.to_le_bytes());
        self.0[88..96].copy_from_slice(&root.to_le_bytes());
        self.0
    }
}

/// `(p : Prop) -> p -> p`, and the proof of it.
fn itself(f: &mut File) -> (u64, u64) {
    let (prop, p0, p1) = (f.sort(0), f.var(0), f.var(1));
    let (step, proof) = (f.all(p0, p1), f.fun(p0, p0));
    (f.all(prop, step), f.fun(prop, proof))
}

/// `(p : Prop) -> p`, which nobody can prove.
fn anything(f: &mut File) -> u64 {
    let (prop, p0) = (f.sort(0), f.var(0));
    f.all(prop, p0)
}

fn folder(test: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("lunna-library-{test}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// Reads a file with these bytes and says what became of these names: `admitted`, `skipped`,
/// the code of a refusal, or `< name` for what waits on another one.
fn read(test: &str, bytes: &[u8], names: &[&str]) -> Result<Vec<String>, String> {
    let folder = folder(test);
    std::fs::write(folder.join("M.olean"), bytes).unwrap();
    let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
    with_stack(move || {
        let mut l = Loader::new(vec![folder.clone()]);
        l.load("M", &mut |_, _, _| {})?;
        std::fs::remove_dir_all(folder).unwrap();
        Ok(names.iter().map(|n| match l.fates.get(&**n) {
            Some(Fate::Admitted) => "admitted".to_string(),
            Some(Fate::Refused(code)) => code.to_string(),
            Some(Fate::Blocked(by)) => format!("< {by}"),
            Some(Fate::Skipped) => "skipped".into(),
            None => "unknown".into(),
        }).collect())
    })
}

#[test]
fn a_file_is_only_as_good_as_its_proofs() {
    let mut f = File::new();
    let ((good, proof), wrong) = (itself(&mut f), anything(&mut f));
    let bad = f.constant("bad");
    let all = [
        // In a file, a name may come before the one that it needs.
        f.theorem("uses_bad", wrong, bad),
        f.theorem("good", good, proof),
        f.theorem("bad", wrong, proof),
    ];
    let fates = read("proofs", &f.done(&all), &["good", "bad", "uses_bad"]).unwrap();
    assert_eq!(fates, ["admitted", "type-mismatch", "< bad"]);
}

/// Two modules bring the same names. What the second one says is told, not taken for granted.
#[test]
fn a_name_that_comes_again_has_to_say_the_same() {
    let folder = folder("again");
    let write = |module: &str, other: bool| {
        let mut f = File::new();
        let ((good, proof), wrong) = (itself(&mut f), anything(&mut f));
        let (kind, prop, p0) = (f.sort(1), f.sort(0), f.var(0));
        // Both are ways from `Prop` to `Prop`: p to p, and p to p -> p.
        let (way, same) = (f.all(prop, prop), f.fun(prop, p0));
        let p1 = f.var(1);
        let step = f.all(p0, p1);
        let changed = f.fun(prop, step);
        let all = [
            f.theorem("same", good, proof),
            f.theorem("claim", if other { wrong } else { good }, proof),
            f.def("way", way, if other { changed } else { same }),
            f.axiom("thing", if other { prop } else { kind }),
            f.declare(1, "trick", way, &[same, NONE, NONE], &[if other { 1 } else { 0 }]),
        ];
        std::fs::write(folder.join(module).with_extension("olean"), f.done(&all)).unwrap();
    };
    write("A", false);
    write("Like", false);
    write("Other", true);
    let names = ["same", "claim", "way", "thing", "trick"];
    let after = |module: &'static str| {
        let folder = folder.clone();
        with_stack(move || {
            let mut l = Loader::new(vec![folder]);
            l.load("A", &mut |_, _, _| {}).unwrap();
            l.load(module, &mut |_, _, _| {}).unwrap();
            names.map(|n| match l.fates[n] {
                Fate::Admitted => "admitted",
                Fate::Refused(code) => code,
                Fate::Blocked(_) => "blocked",
                Fate::Skipped => "skipped",
            })
        })
    };
    assert_eq!(after("Like"), ["admitted", "admitted", "admitted", "admitted", "skipped"]);
    assert_eq!(after("Other"), ["admitted", "type-mismatch", "name-taken", "type-mismatch", "name-taken"]);
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_name_stands_only_once_in_a_file() {
    let mut f = File::new();
    let ((good, proof), wrong) = (itself(&mut f), anything(&mut f));
    let all = [f.theorem("claim", wrong, proof), f.theorem("claim", good, proof)];
    assert_eq!(read("twice", &f.done(&all), &["claim"]).unwrap_err(), "`claim` is there twice");
}

#[test]
fn an_axiom_is_told_and_what_is_unsafe_is_left_out() {
    let mut f = File::new();
    let wrong = anything(&mut f);
    let (given, trick) = (f.constant("given"), f.constant("trick"));
    let all = [
        f.axiom("given", wrong),
        f.theorem("from_given", wrong, given),
        // Marked as unsafe, it may even use itself.
        f.declare(1, "trick", wrong, &[trick, NONE, NONE], &[0]),
        f.theorem("from_trick", wrong, trick),
    ];
    let folder = folder("axioms");
    std::fs::write(folder.join("M.olean"), f.done(&all)).unwrap();
    with_stack(move || {
        let mut l = Loader::new(vec![folder.clone()]);
        l.load("M", &mut |_, _, _| {}).unwrap();
        std::fs::remove_dir_all(folder).unwrap();
        assert_eq!(l.axioms.iter().map(|a| &**a).collect::<Vec<_>>(), ["given"]);
        assert!(l.fates["trick"] == Fate::Skipped && l.rests_on("trick").is_none());
        assert!(l.fates["from_trick"] == Fate::Blocked("trick".into()));
        assert_eq!(l.rests_on("from_given").unwrap(), ["given"]);
        assert_eq!(l.axioms_in_use(), [("given", 1)]);
    });
}

/// `a` is proved by `b`, and `b` by `a`.
#[test]
fn names_that_prove_each_other_prove_nothing() {
    let mut f = File::new();
    let wrong = anything(&mut f);
    let (a, b) = (f.constant("a"), f.constant("b"));
    let all = [f.theorem("a", wrong, b), f.theorem("b", wrong, a), f.theorem("c", wrong, a)];
    let fates = read("circle", &f.done(&all), &["a", "b", "c"]).unwrap();
    assert!(fates.iter().all(|f| f.starts_with('<')), "{fates:?}");
}

/// Nobody may count on what an opaque name is, only on its type.
#[test]
fn an_opaque_value_stays_closed() {
    let mut f = File::new();
    let ((good, proof), prop, ty) = (itself(&mut f), f.sort(0), f.sort(1));
    let (open, closed) = (f.constant("open"), f.constant("closed"));
    let all = [
        f.def("open", prop, good),
        f.declare(3, "closed", prop, &[good, NONE], &[0]),
        f.theorem("by_open", open, proof),
        f.theorem("by_closed", closed, proof),
        f.declare(3, "wrong", ty, &[proof, NONE], &[0]),
    ];
    let fates = read("opaque", &f.done(&all), &["open", "closed", "by_open", "by_closed", "wrong"]).unwrap();
    assert_eq!(fates, ["admitted", "admitted", "admitted", "type-mismatch", "type-mismatch"]);
}

/// `One`, with only `One.star` in it. Its recursor has a case for `One.star`, or it leaves
/// the case out, and then there would be something in every type.
fn one(with_case: bool) -> Vec<u8> {
    let mut f = File::new();
    let (ty, one, star) = (f.sort(1), f.constant("One"), f.constant("One.star"));
    let (own, made, u) = (f.name("One"), f.name("One.star"), f.name("u"));
    let (types, made, levels, level) = (f.list(&[own]), f.list(&[made]), f.list(&[u]), f.of(4, &[u]));

    // (motive : One -> Sort u) -> motive One.star -> (x : One) -> motive x
    let any = f.of(3, &[level]);
    let (motive, x) = (f.all(one, any), f.var(0));
    let motive_here = f.var(if with_case { 2 } else { 1 });
    let end = f.app(motive_here, x);
    let end = f.all(one, end);
    let case = f.app(x, star);
    let rest = if with_case { f.all(case, end) } else { end };
    let recursor = f.all(motive, rest);

    let name = f.name("One.rec");
    let base = f.of(0, &[name, levels, recursor]);
    let body = f.object(0, 2, &[base, types], &[0, 0]);
    let all = [
        f.of(7, &[body]),
        f.declare(5, "One", ty, &[NONE, NONE, types, made, NONE], &[0, 0, 0]),
        f.declare(6, "One.star", one, &[own], &[0]),
    ];
    f.done(&all)
}

/// The kernel makes constructors and recursors itself. If the file says something else about
/// them, the file is wrong.
#[test]
fn recursors_have_to_be_the_ones_of_the_kernel() {
    let fates = |with_case| read(&format!("one-{with_case}"), &one(with_case), &["One", "One.star", "One.rec"]).unwrap();
    assert_eq!(fates(true), ["admitted", "admitted", "admitted"]);
    assert_eq!(fates(false), ["admitted", "admitted", "type-mismatch"]);
}

fn sample() -> Vec<u8> {
    let mut f = File::new();
    let ((good, proof), wrong) = (itself(&mut f), anything(&mut f));
    let (g, sorry) = (f.constant("good"), f.constant("bad"));
    let use_it = f.app(g, good);
    let use_it = f.app(use_it, g);
    let all = [f.theorem("good", good, proof), f.theorem("again", good, use_it), f.theorem("bad", wrong, sorry)];
    f.done(&all)
}

/// Whatever a broken file says, it is an answer and no crash, and nothing false gets in.
#[test]
fn a_broken_file_does_no_harm() {
    let whole = sample();
    assert_eq!(read("whole", &whole, &["good", "again", "bad"]).unwrap(), ["admitted", "admitted", "< bad"]);
    for cut in (0..whole.len()).step_by(8) {
        assert!(read("cut", &whole[..cut], &[]).is_err(), "cut at {cut}");
    }
    let mut told = 0;
    for at in 0..whole.len() {
        for new in [whole[at] ^ 1, whole[at].wrapping_add(8), 0xff] {
            let mut bytes = whole.clone();
            bytes[at] = new;
            if let Ok(fates) = read("changed", &bytes, &["bad"]) {
                assert_ne!(fates[0], "admitted", "byte {at} is {new}");
                told += 1;
            }
        }
    }
    assert!(told > 100);
}

#[test]
fn an_endless_or_very_deep_file_ends() {
    // A term that is its own part.
    let mut f = File::new();
    let (ty, here) = (f.sort(1), START + f.0.len() as u64);
    let round = f.app(here, here);
    let all = [f.axiom("round", round), f.axiom("fine", ty)];
    assert!(read("round", &f.done(&all), &[]).unwrap_err().contains("later one"));

    let mut f = File::new();
    let mut deep = f.sort(1);
    for _ in 0..200_000 {
        deep = f.app(deep, deep);
    }
    let all = [f.axiom("deep", deep)];
    assert!(read("deep", &f.done(&all), &[]).unwrap_err().contains("too deeply"));
}

#[test]
fn a_file_of_another_kind_is_told_apart() {
    assert!(read("other", &[b'x'; 200], &[]).unwrap_err().contains("no .olean file"));
    let mut l = Loader::new(vec![folder("missing")]);
    assert!(l.load("Not.There", &mut |_, _, _| {}).unwrap_err().contains("no module `Not.There`"));
}
