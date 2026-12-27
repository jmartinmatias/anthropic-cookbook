//! Makes random declarations, right and wrong, and writes what Lunna says of
//! each, for `Referee.lean` to compare with Lean. The same seed gives the same
//! file.    cargo run --release --example fuzz -- SEED COUNT > FILE
use lunna::engine::{DEFAULT_BUDGET, Engine};
use lunna::json::obj;
use lunna::kernel::{DataDecl, DataType, Env, Failure, Kind, Level, Node, Number, Term};
use lunna::{export, syntax};
use std::rc::Rc;

const START: &str = include_str!("start.lunna0");
/// The proofs in here are read after `START`, from the first that `START` doesn't have.
const DIVISION: &str = include_str!("../examples/division.lunna0");
const SHORTCUTS: &str = include_str!("shortcuts.lunna0");
const TRAPS: &str = include_str!("traps.lunna0");
const BUDGET: u64 = 100_000;

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) as usize % n
    }
    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }
    fn pick<'a, T>(&mut self, of: &'a [T]) -> &'a T {
        &of[self.below(of.len())]
    }
}

fn new(n: Node) -> Term {
    Term::new(n)
}
fn var(i: usize) -> Term {
    new(Node::Var(i as u32))
}
fn pi(a: Term, b: Term) -> Term {
    new(Node::Pi("x".into(), a, b))
}
fn lam(a: Term, b: Term) -> Term {
    new(Node::Lam("x".into(), a, b))
}
fn let_in(ty: Term, value: Term, body: Term) -> Term {
    new(Node::Let("x".into(), ty, value, body))
}
fn constant(n: &str, ls: &[Level]) -> Term {
    new(Node::Const(n.into(), ls.into()))
}
fn quoted(s: &str) -> Term {
    new(Node::Text(s.into()))
}
fn number(n: Number) -> Term {
    new(Node::Num("Nat".into(), Rc::new(n)))
}
fn part_of(of: &Rc<str>, i: usize, whole: &Term) -> Term {
    new(Node::Part(of.clone(), i as u32, whole.clone()))
}
fn apps(f: Term, args: &[Term]) -> Term {
    args.iter().fold(f, |f, a| Term::app(f, a.clone()))
}

/// Rebuilds a term, with `f` for the variables (index, binders passed).
fn map(t: &Term, depth: usize, f: &impl Fn(usize, usize) -> Term) -> Term {
    if let Node::Var(i) = t.node() {
        return f(*i as usize, depth);
    }
    change(t, |part, under| map(part, depth + under, f))
}
/// The same kind of term, made of what `f` makes of its parts.
fn change(t: &Term, mut f: impl FnMut(&Term, usize) -> Term) -> Term {
    t.map(|part, under| Ok::<_, ()>(f(part, under as usize))).unwrap()
}
fn shift(t: &Term, by: usize) -> Term {
    map(t, 0, &|i, d| var(if i >= d { i + by } else { i }))
}
fn put(body: &Term, arg: &Term) -> Term {
    map(body, 0, &|i, d| if i == d { shift(arg, d) } else { var(if i > d { i - 1 } else { i }) })
}
/// Computes `(fun x => b) a` at the head, as far as it goes in a few steps.
fn head(t: &Term) -> Term {
    let mut t = t.clone();
    for _ in 0..20 {
        let (mut f, mut args) = (t.clone(), vec![]);
        while let Node::App(g, a) = f.clone().node() {
            args.push(a.clone());
            f = g.clone();
        }
        let Node::Lam(_, _, b) = f.node() else { break };
        let Some(a) = args.pop() else { break };
        args.reverse();
        t = apps(put(b, &a), &args);
    }
    t
}
/// `f a b` as `f` and `[a, b]`.
fn spine(t: &Term) -> (Term, Vec<Term>) {
    let (mut f, mut args) = (t.clone(), vec![]);
    while let Node::App(g, a) = f.clone().node() {
        args.insert(0, a.clone());
        f = g.clone();
    }
    (f, args)
}
fn size(t: &Term) -> usize {
    1 + t.node().parts().map(|(part, _)| size(part)).sum::<usize>()
}
/// `t` outside of the nearest `by` variables. None if it is about one of them.
fn lowered(t: &Term, by: usize) -> Option<Term> {
    let inside = std::cell::Cell::new(false);
    let out = map(t, 0, &|i, d| {
        inside.set(inside.get() || (d..d + by).contains(&i));
        var(if i < d { i } else { i.saturating_sub(by) })
    });
    (!inside.get()).then_some(out)
}
/// Its letters, to tell whether two terms are the same.
fn text(t: &Term) -> String {
    let mut out = String::new();
    export::term(t, &mut out);
    out
}
/// `t` with a new variable, which `now` puts in some of the places where `part` is.
fn with_name(t: &Term, part: &Term, depth: usize, now: &mut impl FnMut() -> bool) -> Term {
    if size(t) == size(part) && text(t) == text(&shift(part, depth)) && now() {
        return var(depth);
    }
    match t.node() {
        Node::Var(i) => var(if *i as usize >= depth { *i as usize + 1 } else { *i as usize }),
        _ => change(t, |t, under| with_name(t, part, depth + under, now)),
    }
}

struct Gen {
    r: Rng,
    env: Env,
    /// Constants to build with, and how many levels each takes.
    pool: Vec<(Rc<str>, usize)>,
    /// Types with one constructor: the type, the constructor, and the number of
    /// parameters. Some have indices, and then they must not count as records.
    records: Vec<(Rc<str>, Rc<str>, usize)>,
    /// Data types that have parameters, so that they can hold another type.
    families: Vec<(Rc<str>, usize)>,
    recursors: Vec<Rc<str>>,
    divisions: Vec<Rc<str>>,
    /// The other functions that have a shortcut, or something like it.
    ways: Vec<Rc<str>>,
    unknowns: u32,
    /// Makes simple choices, so that more of what comes out is right.
    neat: bool,
    /// How often a text with `let` was understood, and how often not.
    lets: usize,
    no_lets: usize,
}

type Ctx = Vec<Term>;

impl Gen {
    fn level(&mut self) -> Level {
        if self.neat && self.r.chance(90) {
            return Level::num(1);
        }
        let (u, v) = (Level::param("u"), Level::param("v"));
        match self.r.below(14) {
            0..=2 => Level::zero(),
            3..=5 => Level::num(1),
            6 => Level::num(2),
            7 | 8 => u,
            9 => v,
            10 => u.succ(),
            11 => u.max(v),
            12 => u.imax(v),
            _ => self.level().max(self.level()),
        }
    }
    fn unknown(&mut self) -> Level {
        self.unknowns += 1;
        Level::meta(self.unknowns)
    }

    /// From now on, terms are built with these data types too.
    fn note(&mut self, d: &DataDecl, names: Vec<Rc<str>>) {
        self.know(names);
        for t in d.types {
            self.note_record(&t.name, &t.constructors, d.params);
            if d.params > 0 {
                self.families.push((t.name.clone(), d.params));
            }
        }
    }

    fn know(&mut self, names: Vec<Rc<str>>) {
        for n in names {
            self.pool.push((n.clone(), self.env.get(&n).unwrap().levels.len()));
            if self.env.get(&n).unwrap().kind == Kind::Recursor {
                self.recursors.push(n);
            }
        }
    }

    /// Remembers a data type if it is a record.
    fn note_record(&mut self, name: &str, constructors: &[(Rc<str>, Term)], params: usize) {
        let mut end = self.env.get(name).unwrap().ty.clone();
        for _ in 0..params {
            let Node::Pi(_, _, b) = end.node() else { return };
            end = b.clone();
        }
        if constructors.len() == 1 && (!matches!(head(&end).node(), Node::Pi(..)) || self.r.chance(40)) {
            self.records.push((name.into(), constructors[0].0.clone(), params));
        }
    }

    /// If `ty` is a record type: what its constructor's type says about the fields.
    fn fields(&self, ty: &Term) -> Option<(Rc<str>, Term)> {
        let (f, args) = spine(&head(ty));
        let Node::Const(c, ls) = f.node() else { return None };
        let (_, constructor, params) = self.records.iter().find(|(n, _, _)| n == c)?;
        let d = self.env.get(constructor)?;
        let mut rest = with_levels(&d.ty, &d.levels, ls);
        for a in args.iter().take(*params) {
            let Node::Pi(_, _, b) = rest.node() else { return None };
            rest = put(b, a);
        }
        Some((c.clone(), rest))
    }

    /// The parts of a record, and their types.
    fn parts(&self, whole: &Term, ty: &Term) -> Vec<(Term, Term)> {
        let mut out = vec![];
        let Some((of, mut rest)) = self.fields(ty) else { return out };
        while let Node::Pi(_, a, b) = rest.clone().node() {
            let p = part_of(&of, out.len(), whole);
            out.push((p.clone(), a.clone()));
            rest = put(b, &p);
        }
        out
    }

    fn record_type(&mut self, ctx: &mut Ctx, l: &Level, fuel: usize) -> Option<Term> {
        let (name, _, _) = self.r.pick(&self.records.clone()).clone();
        let d = self.env.get(&name)?;
        let (ty, names) = (d.ty.clone(), d.levels.clone());
        let ls: Vec<Level> = names.iter().map(|_| self.unknown()).collect();
        self.apply(ctx, constant(&name, &ls), with_levels(&ty, &names, &ls), &new(Node::Sort(l.clone())), fuel)
    }

    /// A term that probably has type `want`.
    fn term(&mut self, ctx: &mut Ctx, want: &Term, fuel: usize) -> Option<Term> {
        let want = head(want);
        if let Node::Pi(_, a, b) = want.node() {
            if fuel == 0 || self.r.chance(85) {
                ctx.push(a.clone());
                let body = self.term(ctx, b, fuel.saturating_sub(1));
                ctx.pop();
                return body.map(|b| lam(a.clone(), b));
            }
        }
        if let Node::Sort(l) = want.node() {
            if self.r.chance(70) {
                return Some(self.a_type(ctx, l, fuel));
            }
        }
        if same(&want, &constant("Nat", &[])) && self.r.chance(35) {
            return Some(number(Number::small(self.r.below(9) as u64)));
        }
        if same(&want, &constant("String", &[])) && self.r.chance(50) {
            return Some(quoted(&self.letters()));
        }
        if let (Node::Const(c, _), true) = (want.node(), self.r.chance(3)) {
            // A number or a text of another type, such as a proof of False.
            if self.r.chance(30) {
                return Some(quoted(&self.letters()));
            }
            return Some(new(Node::Num(c.clone(), Rc::new(Number::small(self.r.below(3) as u64)))));
        }
        for _ in 0..12 {
            let n = self.pool.len();
            let (f, ty) = if !ctx.is_empty() && self.r.chance(55) {
                let i = self.r.below(ctx.len());
                (var(i), shift(&ctx[ctx.len() - 1 - i], i + 1))
            } else {
                let (name, levels) = self.pool[self.r.below(n)].clone();
                let ls: Vec<Level> = (0..levels).map(|_| self.unknown()).collect();
                let d = self.env.get(&name).unwrap();
                let names = d.levels.clone();
                let ty = with_levels(&d.ty, &names, &ls);
                (constant(&name, &ls), ty)
            };
            let (mut f, mut ty) = (f, ty);
            while self.r.chance(60) {
                let parts = self.parts(&f, &ty);
                if parts.is_empty() {
                    break;
                }
                (f, ty) = self.r.pick(&parts).clone();
            }
            if let Some(t) = self.apply(ctx, f, ty, &want, fuel) {
                return Some(t);
            }
        }
        None
    }

    /// Gives `f` arguments until its type looks like `want`.
    fn apply(&mut self, ctx: &mut Ctx, f: Term, ty: Term, want: &Term, fuel: usize) -> Option<Term> {
        let mut doms = vec![];
        let mut end = head(&ty);
        loop {
            // Below `doms.len()`, variables of `end` stand for arguments.
            let n = doms.len();
            let mut found = vec![None; n];
            if matches(&end, want, n, 0, &mut found) && (n == 0 || fuel > 0) {
                let mut args: Vec<Term> = vec![];
                for (k, dom) in doms.iter().enumerate() {
                    let dom = fill(dom, &args);
                    let arg = match found[n - 1 - k].clone() {
                        Some(a) => a,
                        None => self.term(ctx, &dom, fuel - 1)?,
                    };
                    args.push(arg);
                }
                return Some(apps(f, &args));
            }
            let now = end;
            let Node::Pi(_, a, b) = now.node() else { return None };
            doms.push(a.clone());
            end = head(b);
        }
    }

    fn a_type(&mut self, ctx: &mut Ctx, l: &Level, fuel: usize) -> Term {
        let types: Vec<usize> = (0..ctx.len()).filter(|i| matches!(ctx[ctx.len() - 1 - i].node(), Node::Sort(_))).collect();
        if !types.is_empty() && self.r.chance(35) {
            return var(*self.r.pick(&types));
        }
        let few = fuel == 0;
        if self.r.chance(8) {
            return constant("claim", &[]);
        }
        if l.is_zero() && self.r.chance(60) {
            return constant(self.r.pick(&["True", "False", "claim"]), &[]);
        }
        if !few && self.r.chance(20) {
            if let Some(t) = self.record_type(ctx, l, fuel - 1) {
                return t;
            }
        }
        match self.r.below(if few { 6 } else { 14 }) {
            0 if self.r.chance(30) => constant(if self.r.chance(70) { "String" } else { "Char" }, &[]),
            0 => constant("Bool", &[]),
            5 => constant("Tag", &[self.unknown()]),
            1 | 2 => constant("Nat", &[]),
            3 => new(Node::Sort(if l.is_zero() { Level::zero() } else { self.level() })),
            4 => constant(["True", "False"][self.r.below(2)], &[]),
            6..=8 => {
                let any = self.level();
                let a = self.a_type(ctx, &any, fuel - 1);
                ctx.push(a.clone());
                let b = self.a_type(ctx, l, fuel - 1);
                ctx.pop();
                pi(a, b)
            }
            13 => {
                // That two types are the same, which a cast goes along.
                let (a, b) = (self.a_type(ctx, &Level::num(1), 0), self.a_type(ctx, &Level::num(1), 0));
                let b = if self.r.chance(70) { a.clone() } else { b };
                apps(constant("Eq", &[Level::num(2)]), &[new(Node::Sort(Level::num(1))), a, b])
            }
            9 | 10 => {
                let any = Level::num(1);
                let a = self.a_type(ctx, &any, 0);
                match (self.term(ctx, &a, fuel - 1), self.term(ctx, &a, fuel - 1)) {
                    (Some(x), Some(y)) => apps(constant("Eq", &[self.unknown()]), &[a, x, y]),
                    _ => a,
                }
            }
            _ => {
                let any = Level::num(1);
                let a = self.a_type(ctx, &any, fuel - 1);
                Term::app(constant("List", &[self.unknown()]), a)
            }
        }
    }

    /// Changes one place, which most often makes it wrong.
    fn spoil(&mut self, t: &Term, at: &mut usize, by: &Term) -> Term {
        if *at == 0 {
            *at = usize::MAX;
            return match (t.node(), self.r.below(5)) {
                (Node::Var(i), 0..=2) => var(if self.r.chance(50) { *i as usize + 1 } else { (*i as usize).saturating_sub(1) }),
                (Node::Num(_, n), 0..=2) => number(if self.r.chance(50) { n.add(&Number::small(1)).unwrap() } else { n.sub(&Number::small(1)) }),
                (Node::Num(_, n), 3) => new(Node::Num("Bool".into(), n.clone())),
                (Node::Text(s), 0..=2) => quoted(&self.other_letters(s)),
                (Node::Text(_), 3) => quoted(&self.letters()),
                (Node::Part(of, i, a), 0..=2) => part_of(of, *i as usize ^ 1, a),
                (Node::Part(_, i, a), 3) => part_of(&self.r.pick(&self.records.clone()).0, *i as usize, a),
                (Node::Sort(_), 0..=3) => new(Node::Sort(self.level())),
                (Node::Const(c, ls), 0..=3) if !ls.is_empty() => {
                    let ls: Vec<Level> = ls.iter().map(|_| self.level()).collect();
                    constant(c, &ls)
                }
                (Node::App(f, a), 0) => Term::app(a.clone(), f.clone()),
                (Node::App(f, _), 1) => f.clone(),
                (Node::App(_, a), 2) => a.clone(),
                (Node::Lam(_, a, b), 0) => pi(a.clone(), b.clone()),
                (Node::Pi(_, a, b), 0) => lam(a.clone(), b.clone()),
                (Node::Pi(_, _, b), 1) => b.clone(),
                (Node::Let(_, a, _, b), 0) => let_in(a.clone(), by.clone(), b.clone()),
                (Node::Let(_, a, v, b), 1) => let_in(v.clone(), a.clone(), b.clone()),
                (Node::Let(_, _, v, b), 2) => let_in(by.clone(), v.clone(), b.clone()),
                (Node::Let(_, _, _, b), 3) => b.clone(),
                _ => by.clone(),
            };
        }
        *at = at.saturating_sub(1).max((*at == usize::MAX) as usize * usize::MAX);
        change(t, |part, _| self.spoil(part, at, by))
    }
    fn spoiled(&mut self, t: &Term) -> Term {
        let n = size(t);
        let (mut from, mut at) = (self.r.below(n), self.r.below(n));
        let by = part(t, &mut from).unwrap_or(var(0));
        self.spoil(t, &mut at, &by)
    }

    /// Changes the levels of names, which are easy to forget in a comparison.
    fn other_levels(&mut self, t: &Term) -> Term {
        match t.node() {
            Node::Const(c, ls) if !ls.is_empty() && self.r.chance(40) => {
                let ls: Vec<Level> = ls.iter().map(|_| self.level()).collect();
                constant(c, &ls)
            }
            _ => change(t, |part, _| self.other_levels(part)),
        }
    }

    // ---- names for parts: `let x := part; ..`

    /// `t` with a name for one of its parts. Its type is a hole for `with_gaps`, so the
    /// text is right if `t` was, and often only since x is known to be the part.
    fn with_let(&mut self, t: &Term) -> Term {
        let mut at = self.r.below(size(t));
        self.put_let(t, &mut at, &new(Node::Hole("_".into())), None)
    }

    /// The same for a small type, such as `Nat`, which needs no solver.
    fn with_type_let(&mut self, t: &Term) -> Term {
        let (name, sort) = *self.r.pick(&[("Nat", 1), ("Bool", 1), ("claim", 0), ("True", 0)]);
        let mut at = self.r.below(size(t));
        self.put_let(t, &mut at, &new(Node::Sort(Level::num(sort))), Some(&constant(name, &[])))
    }

    fn put_let(&mut self, t: &Term, at: &mut usize, ty: &Term, part: Option<&Term>) -> Term {
        if *at == 0 {
            *at = usize::MAX;
            let part = match part {
                Some(part) => part.clone(),
                None => {
                    let mut i = self.r.below(size(t));
                    match part_under(t, &mut i, 0).and_then(|(part, under)| lowered(&part, under)) {
                        Some(part) => part,
                        None => return t.clone(),
                    }
                }
            };
            let often = [100, 60, 30][self.r.below(3)];
            let body = with_name(t, &part, 0, &mut || self.r.chance(often));
            return let_in(ty.clone(), part, body);
        }
        *at = at.saturating_sub(1).max((*at == usize::MAX) as usize * usize::MAX);
        change(t, |t, _| self.put_let(t, at, ty, part))
    }

    /// `(fun x => b) a` as `let x := a; b`, or the other way, here and there. The first
    /// is always right, and the second only if b doesn't need to know what x is.
    fn other_lets(&mut self, t: &Term) -> Term {
        let t = change(t, |part, _| self.other_lets(part));
        if self.r.chance(50) {
            return t;
        }
        match t.node() {
            Node::Let(_, a, v, b) => Term::app(lam(a.clone(), b.clone()), v.clone()),
            Node::App(f, v) => match f.node() {
                Node::Lam(_, a, b) => let_in(a.clone(), v.clone(), b.clone()),
                _ => t,
            },
            _ => t,
        }
    }

    /// `t` with more names for its variables: `fun (x : A) => b` as `fun (x : A) =>
    /// let y : A := x; b`, with y in some of the places of x. No solver has a part in
    /// this, so a mistake that it shares with the kernel can't hide here. Now and then
    /// the name is for the variable next to x, which is most often wrong.
    fn renamed(&mut self, t: &Term, depth: usize) -> Term {
        let t = change(t, |part, under| self.renamed(part, depth + under));
        let (make, a, b): (fn(Term, Term) -> Term, _, _) = match t.node() {
            Node::Lam(_, a, b) => (lam, a, b),
            Node::Pi(_, a, b) => (pi, a, b),
            _ => return t,
        };
        if self.r.chance(65) {
            return t;
        }
        let (count, wrong) = (1 + self.r.below(3), [0, 0, 50][self.r.below(3)]);
        let r = std::cell::RefCell::new(&mut self.r);
        let body = map(b, 0, &|i, d| {
            var(if i < d {
                i
            } else if i == d {
                d + r.borrow_mut().below(count + 1)
            } else {
                i + count
            })
        });
        let body = (0..count).rev().fold(body, |body, k| {
            let value = if depth > 0 && self.r.chance(wrong) { k + 1 } else { self.r.below(k + 1) };
            let_in(shift(a, k + 1), var(value), body)
        });
        make(a.clone(), body)
    }

    // ---- whole declarations

    /// A calculation with large numbers, what it comes to, and what it would come
    /// to if every operation in it were number `op`.
    fn sum(&mut self, depth: usize, op: usize) -> Option<(Term, Number, Number)> {
        if depth == 0 || self.r.chance(15) {
            let digits: String = (0..1 + self.r.below(40)).map(|_| (b'0' + self.r.below(10) as u8) as char).collect();
            let n = match self.r.below(8) {
                0 => Number::small(1 << (8 * self.r.below(8))),
                1 => Number::small(self.r.below(3) as u64),
                _ => Number::parse(&digits)?,
            };
            return Some((number(n.clone()), n.clone(), n));
        }
        let ((a, m, k), (b, n, l)) = (self.sum(depth - 1, op)?, self.sum(depth - 1, op)?);
        let compute = |op: usize, m: &Number, n: &Number| match op {
            0 => m.add(n),
            1 => m.mul(n),
            2 => Some(m.sub(n)),
            // As in Lean, what is divided by 0 is 0, and all of it is left.
            3 => Some(m.divide(n).map_or(Number::small(0), |(times, _)| times)),
            _ => Some(m.divide(n).map_or(m.clone(), |(_, rest)| rest)),
        };
        let real = self.r.below(6);
        if real == 5 {
            let one = Number::small(1);
            return Some((Term::app(constant("Nat.succ", &[]), a), m.add(&one)?, k.add(&one)?));
        }
        let name = ["big.add", "big.mul", "big.sub", "big.div", "big.rest"][real];
        Some((apps(constant(name, &[]), &[a, b]), compute(real, &m, &n)?, compute(op, &k, &l)?))
    }
    fn try_sum(&mut self, name: &str) -> Option<String> {
        let (nat, one) = (constant("Nat", &[]), Level::num(1));
        let op = self.r.below(5);
        let (sum, mut value, misread) = self.sum(4, op)?;
        match self.r.below(5) {
            4 => value = misread,
            0 => value = value.add(&Number::small(1))?,
            1 => value = value.sub(&Number::small(1 << 32)),
            _ => {}
        }
        let value = number(value);
        let ty = apps(constant("Eq", &[one.clone()]), &[nat.clone(), sum, value.clone()]);
        let proof = apps(constant("Eq.refl", &[one]), &[nat, value]);
        let verdict = self.env.add(name, Kind::Theorem, &[], &ty, Some(&proof), BUDGET).map(|_| ());
        Some(format!("{} {}", verdict_word(verdict)?, export::declaration("theorem", name, &[], &ty, Some(&proof))))
    }

    /// `f 5 2 = 3`, for an f that has a shortcut, or a theorem that must not be one.
    fn about_a_shortcut(&mut self) -> Option<(Term, Term)> {
        let one = Level::num(1);
        let f = self.r.pick(&self.ways.clone()).clone();
        let (m, n) = (self.r.below(7) as u64, self.r.below(5) as u64);
        let (of, answer) = if *f == *"way.is_zero" {
            ("Bool", constant(if self.r.chance(50) { "Bool.yes" } else { "Bool.no" }, &[]))
        } else {
            let answers = [m, n, n, m + n, m.saturating_sub(n), n.saturating_sub(m), m.pow(n as u32), n.pow(m as u32), m + 1];
            ("Nat", number(Number::small(*self.r.pick(&answers))))
        };
        let of = constant(of, &[]);
        let num = |n: u64| number(Number::small(n));
        let left = apps(constant(&f, &[]), &[num(m), num(n)]);
        let proof = apps(constant("Eq.refl", &[one.clone()]), &[of.clone(), answer.clone()]);
        Some((apps(constant("Eq", &[one]), &[of, left, answer]), proof))
    }

    /// `f 7 2 = 3`, for an f that is division or looks like it in one way or another.
    fn about_a_division(&mut self) -> Option<(Term, Term)> {
        let (nat, one) = (constant("Nat", &[]), Level::num(1));
        let f = self.r.pick(&self.divisions.clone()).clone();
        let (m, n) = (self.r.below(60) as u64, self.r.below(9) as u64);
        let (q, r) = (m.checked_div(n).unwrap_or(0), m.checked_rem(n).unwrap_or(m));
        let answer = match self.r.below(10) {
            0..=3 => q,
            4 | 5 => r,
            6 => n.saturating_sub(r + 1),
            7 => (m + r).checked_div(n).unwrap_or(0),
            8 => *self.r.pick(&[7, m, q + 1]),
            _ => self.r.below(9) as u64,
        };
        let num = |n: u64| number(Number::small(n));
        let left = apps(constant(&f, &[]), &[num(m), num(n)]);
        let proof = apps(constant("Eq.refl", &[one.clone()]), &[nat.clone(), num(answer)]);
        Some((apps(constant("Eq", &[one]), &[nat, left, num(answer)]), proof))
    }

    /// `let a := m; let b := n; (h : Eq b k)`, where a proof counts on what b stands for.
    /// It is right if k is n, and if b were taken for a, it would be right if k is m. If
    /// b stands for a variable, and that were read as the one next to it, it would be a.
    /// The statement may say `Eq k k`, since a kernel that takes b for k takes that as well.
    fn about_two_names(&mut self) -> Option<(Term, Term)> {
        let (nat, one) = (constant("Nat", &[]), Level::num(1));
        let mut ctx = vec![nat.clone()];
        let (m, n) = if self.r.chance(30) {
            (number(Number::small(self.r.below(3) as u64)), var(0))
        } else {
            (self.term(&mut ctx, &nat, 1)?, self.term(&mut ctx, &nat, 1)?)
        };
        let eq = |a: Term, b: Term| apps(constant("Eq", &[one.clone()]), &[nat.clone(), a, b]);
        let (last, k) = (self.r.chance(50), if self.r.chance(50) { &m } else { &n });
        let inside = shift(k, 2);
        let refl = apps(constant("Eq.refl", &[one.clone()]), &[nat.clone(), inside.clone()]);
        let proof = Term::app(lam(eq(var(if last { 0 } else { 1 }), inside), var(0)), refl);
        let named = let_in(nat.clone(), m.clone(), let_in(nat.clone(), shift(&n, 1), proof));
        let left = if self.r.chance(50) { k } else if last { &n } else { &m };
        Some((pi(nat.clone(), eq(left.clone(), k.clone())), lam(nat.clone(), named)))
    }

    /// For any z, `(fun x => let y := ..x..; ..x..y..) m` is what one gets by putting m
    /// in place of x. If a name is mistaken for the one next to it, z turns up instead.
    /// The kernel fills in a `let` at the top in one go, so it is mostly put further in.
    fn about_a_name(&mut self) -> Option<(Term, Term)> {
        let nat = constant("Nat", &[]);
        let mut ctx = vec![nat.clone()];
        let m = self.term(&mut ctx, &nat, 1)?;
        let (more, both, inside) = (self.r.chance(50), self.r.below(3), self.r.chance(75));
        let around = |t: Term| if inside { Term::app(constant("Nat.succ", &[]), t) } else { t };
        let value = |x: Term| if more { Term::app(constant("Nat.succ", &[]), x) } else { x };
        let body = |x: Term, y: Term| match both {
            0 => y,
            1 => x,
            _ => apps(constant("add", &[]), &[x, y]),
        };
        let mut one_of = || if self.r.chance(70) { m.clone() } else { var(0) };
        let right = around(body(one_of(), value(one_of())));
        let named = around(let_in(nat.clone(), value(var(0)), body(var(1), var(0))));
        let left = Term::app(lam(nat.clone(), named), m.clone());
        let one = Level::num(1);
        let proof = apps(constant("Eq.refl", &[one.clone()]), &[nat.clone(), left.clone()]);
        Some((pi(nat.clone(), apps(constant("Eq", &[one]), &[nat.clone(), left, right])), lam(nat, proof)))
    }

    fn letters(&mut self) -> String {
        let all = ['a', 'a', 'b', ' ', '\0', 'é', '\u{2260}', '\u{1f600}'];
        (0..self.r.below(5)).map(|_| *self.r.pick(&all)).collect()
    }
    /// A text that differs a little.
    fn other_letters(&mut self, s: &str) -> String {
        let mut all: Vec<char> = s.chars().collect();
        let i = self.r.below(all.len() + 1);
        match self.r.below(5) {
            0 => all.reverse(),
            1 => drop(all.pop()),
            2 => all.insert(i, 'a'),
            // As if a character had 16 bits only.
            3 if i < all.len() => all[i] = char::from_u32(all[i] as u32 & 0xffff).unwrap_or('b'),
            _ if i < all.len() => all[i] = 'b',
            _ => all.push('\0'),
        }
        all.into_iter().collect()
    }

    /// The characters from the first on, written out, with `rest` after them.
    fn list(&mut self, s: &str, rest: Term) -> Term {
        let char = constant("Char", &[]);
        s.chars().rev().fold(rest, |rest, c| {
            let mut n = number(Number::small(c as u64));
            if c > '\0' && self.r.chance(20) {
                n = Term::app(constant("Nat.succ", &[]), number(Number::small(c as u64 - 1)));
            }
            apps(constant("List.cons", &[Level::zero()]), &[char.clone(), Term::app(constant("Char.ofNat", &[]), n), rest])
        })
    }

    /// A claim that a text is one that is written out, in full or in part, or about
    /// what is computed from it.
    fn about_a_text(&mut self) -> Option<(Term, Term)> {
        let c = |n: &str| constant(n, &[]);
        let one = Level::num(1);
        let s = self.letters();
        let other = if self.r.chance(60) { s.clone() } else { self.other_letters(&s) };
        let chars = Term::app(constant("List", &[Level::zero()]), c("Char"));
        let inside = |t: Term| part_of(&"String".into(), 0, &t);
        let (of, a, b) = match self.r.below(6) {
            0 => (c("String"), quoted(&s), quoted(&other)),
            1 => {
                let nil = Term::app(constant("List.nil", &[Level::zero()]), c("Char"));
                let list = self.list(&other, nil);
                (c("String"), quoted(&s), Term::app(c("String.ofList"), list))
            }
            // Some letters written out, and the rest taken out of a text.
            2 => {
                let k = self.r.below(other.chars().count() + 1);
                let (first, last): (String, String) = (other.chars().take(k).collect(), other.chars().skip(k).collect());
                let list = self.list(&first, inside(quoted(&last)));
                (chars, inside(quoted(&s)), list)
            }
            3 => {
                let list = self.list(&other, inside(var(0)));
                let joined = Term::app(c("String.ofList"), list);
                // For any text that comes after s.
                let on = |t: Term| Term::app(lam(c("String"), t), quoted(""));
                (c("String"), quoted(&s), on(joined))
            }
            4 => {
                let count = apps(constant("length", &[Level::zero()]), &[c("Char"), inside(quoted(&s))]);
                (c("Nat"), count, number(Number::small(other.chars().count() as u64)))
            }
            _ => {
                let motive = lam(c("String"), chars.clone());
                let rec = apps(constant("String.rec", &[one.clone()]), &[motive, lam(chars.clone(), var(0)), quoted(&s)]);
                (chars, rec, inside(quoted(&other)))
            }
        };
        let (a, b) = if self.r.chance(50) { (a, b) } else { (b, a) };
        let proof = Term::app(Term::app(constant("Eq.refl", &[one.clone()]), of.clone()), if self.r.chance(50) { a.clone() } else { b.clone() });
        Some((apps(constant("Eq", &[one]), &[of, a, b]), proof))
    }

    /// Claims, most of them of equality, that hold for some choices only.
    fn try_equal(&mut self, name: &str) -> Option<String> {
        let c = |n: &str| constant(n, &[]);
        let eq = |l: &Level, t: &Term, a: Term, b: Term| apps(constant("Eq", &[l.clone()]), &[t.clone(), a, b]);
        let refl = |l: &Level, t: &Term, a: Term| apps(constant("Eq.refl", &[l.clone()]), &[t.clone(), a]);
        let one = Level::num(1);
        let (ty, value) = match self.r.below(29) {
            27 | 28 => self.about_a_shortcut()?,
            26 => self.about_two_names()?,
            24 | 25 => self.about_a_division()?,
            23 => self.about_a_name()?,
            20..=22 => self.about_a_text()?,
            14..=19 => self.about_a_rule()?,
            4..=11 => self.about_a_record()?,
            // Two levels that may be the same: a function on one universe is used on the other.
            12 | 13 => {
                let a = self.level();
                let b = match self.r.below(4) {
                    0 => a.clone().max(self.level()),
                    1 => a.clone().imax(self.level()),
                    _ => self.level(),
                };
                let (a, b) = if self.r.chance(50) { (a, b) } else { (b, a) };
                let on = |l: Level| pi(new(Node::Sort(l)), c("Nat"));
                (pi(on(a.clone()), on(b)), lam(on(a), var(0)))
            }
            // Two types, or two functions, that differ in one place or none.
            3 => {
                let doms: Vec<Term> = (0..3).map(|_| self.a_type(&mut vec![], &one, 1)).collect();
                let t = pi(doms[0].clone(), pi(doms[1].clone(), doms[2].clone()));
                let other = match self.r.below(4) {
                    0 => t.clone(),
                    i => {
                        let mut doms = doms;
                        doms[i - 1] = self.a_type(&mut vec![], &one, 1);
                        pi(doms[0].clone(), pi(doms[1].clone(), doms[2].clone()))
                    }
                };
                let types = new(Node::Sort(one.clone()));
                (eq(&Level::num(2), &types, t.clone(), other), refl(&Level::num(2), &types, t))
            }
            // Two values that are the same, or only look as if they had to be.
            0 if self.r.chance(50) => {
                let zero = c("Nat.zero");
                let types = [
                    (c("One"), 1),
                    (Term::app(c("Here"), zero.clone()), 1),
                    (constant("Tag", &[Level::zero()]), 1),
                    (Term::app(c("Even"), zero), 0),
                    (Term::app(constant("List", &[Level::zero()]), c("False")), 1),
                    (Term::app(constant("Box", &[Level::num(1)]), constant("Tag", &[Level::zero()])), 1),
                ];
                let (t, l) = self.r.pick(&types).clone();
                let wrap = |b: Term, make: fn(Term, Term) -> Term| make(t.clone(), make(t.clone(), b));
                (wrap(eq(&Level::num(l), &t, var(1), var(0)), pi), wrap(refl(&Level::num(l), &t, var(1)), lam))
            }
            // Two names that differ in their levels only.
            2 if self.r.chance(50) => {
                let (a, b) = (self.level(), self.level());
                let (a, b) = (constant("Tag", &[a]), constant("Tag", &[b]));
                if self.r.chance(50) {
                    (pi(a.clone(), b), lam(a, var(0)))
                } else {
                    let types = new(Node::Sort(one.clone()));
                    (eq(&Level::num(2), &types, a.clone(), b), refl(&Level::num(2), &types, a))
                }
            }
            // Two variables of a type that may be a statement.
            0 => {
                let l = self.level();
                let doms = [new(Node::Sort(l.clone())), var(0), var(1)];
                let wrap = |t: Term, make: fn(Term, Term) -> Term| doms.iter().rev().fold(t, |t, d| make(d.clone(), t));
                (wrap(eq(&l, &var(2), var(1), var(0)), pi), wrap(refl(&l, &var(2), var(1)), lam))
            }
            // A cast along m = n, which is nothing if they are the same.
            1 => {
                let mut ctx = vec![c("Nat")];
                let m = self.term(&mut ctx, &c("Nat"), 2)?;
                let n = if self.r.chance(50) { m.clone() } else { self.term(&mut ctx, &c("Nat"), 2)? };
                let x = self.term(&mut ctx, &c("Nat"), 2)?;
                let h = apps(c("all_same"), &[m.clone(), n.clone()]);
                let there = apps(c("along"), &[m, n, h, x.clone()]);
                (pi(c("Nat"), eq(&one, &c("Nat"), there, x.clone())), lam(c("Nat"), refl(&one, &c("Nat"), x)))
            }
            // Which of two variables comes first matters, unless they are proofs.
            _ => {
                let kinds = [("claim", 0), ("Nat", 1), ("True", 0), ("Bool", 1)];
                let picks = [*self.r.pick(&kinds), *self.r.pick(&kinds)];
                let both = |f: &str| {
                    let side = |(t, l): (&str, u32)| apps(constant(f, &[Level::num(l)]), &[c(t)]);
                    apps(c("And"), &[side(picks[0]), side(picks[1])])
                };
                let (a, b) = (both("each_two"), both(if self.r.chance(80) { "each_other" } else { "each_two" }));
                let prop = new(Node::Sort(Level::zero()));
                (eq(&one, &prop, a.clone(), b), refl(&one, &prop, a))
            }
        };
        let levels: Vec<Rc<str>> = vec!["u".into(), "v".into()];
        let (ty, value) = self.solved(&levels, &ty, &value);
        let verdict = self.env.add(name, Kind::Def, &levels, &ty, Some(&value), BUDGET).map(|_| ());
        Some(format!("{} {}", verdict_word(verdict)?, export::declaration("def", name, &levels, &ty, Some(&value))))
    }

    /// A claim about an unknown record p: that it is made of these parts, that it
    /// equals another one, or that a recursor gets its parts. With its proof.
    fn about_a_record(&mut self) -> Option<(Term, Term)> {
        let nat = constant("Nat", &[]);
        let of = match self.r.below(10) {
            // Two parts of the same type, which are easy to mix up.
            0..=2 => apps(constant("Pair", &[Level::zero(), Level::zero()]), &[nat.clone(), nat]),
            // A proof, whose parts stay hidden.
            3 => apps(constant("And", &[]), &[constant("claim", &[]), constant("True", &[])]),
            i => {
                let level = if i == 4 { Level::zero() } else { self.unknown() };
                self.record_type(&mut vec![], &level, 2)?
            }
        };
        let (name, fields) = self.fields(&of)?;
        let (_, constructor, params) = self.records.iter().find(|r| r.0 == name)?.clone();
        // p and q, and maybe the claim is about a part of p.
        let mut ctx = vec![of.clone(), of.clone()];
        let parts = self.parts(&var(1), &of);
        let (f, args) = spine(&of);
        let Node::Const(_, ls) = f.node() else { return None };
        let args = &args[..params];
        if self.r.chance(20) && !parts.is_empty() {
            // A part, and the type of the same or another part.
            let (i, j) = (self.r.below(parts.len()), self.r.below(parts.len()));
            let ty = pi(of.clone(), pi(of.clone(), parts[j].1.clone()));
            return Some((ty, lam(of.clone(), lam(of, parts[i].0.clone()))));
        }
        if self.r.chance(30) && !parts.is_empty() {
            // Of unknown fields, part i is field i, or another one of the same type.
            // There are more such fields if the parameters are alike.
            let mut args = args.to_vec();
            if self.r.chance(60) && !args.is_empty() {
                args = vec![args[0].clone(); params];
            }
            let (_, mut rest) = self.fields(&apps(f.clone(), &args))?;
            let mut doms = vec![];
            while let Node::Pi(_, a, b) = rest.clone().node() {
                doms.push(a.clone());
                rest = b.clone();
            }
            let n = doms.len();
            let ty_of = |i: usize| shift(&doms[i], n - i);
            let i = self.r.below(n);
            let others: Vec<usize> = (0..n).filter(|&j| j != i && same(&ty_of(j), &ty_of(i))).collect();
            let j = if others.is_empty() || self.r.chance(40) { i } else { *self.r.pick(&others) };
            let params: Vec<Term> = args.iter().map(|a| shift(a, n)).collect();
            let fields: Vec<Term> = (0..n).map(|k| var(n - 1 - k)).collect();
            let left = part_of(&name, i, &apps(apps(constant(&constructor, ls), &params), &fields));
            let at = self.unknown();
            let wrap = |t: Term, make: fn(Term, Term) -> Term| doms.iter().rev().fold(t, |t, d| make(d.clone(), t));
            let claim = apps(constant("Eq", &[at.clone()]), &[ty_of(i), left, fields[j].clone()]);
            let proof = apps(constant("Eq.refl", &[at]), &[ty_of(i), fields[j].clone()]);
            return Some((wrap(claim, pi), wrap(proof, lam)));
        }
        let (at, ty, left, right) = match self.r.below(7) {
            // A part of a record that is right there.
            5 | 6 => {
                let (mut rest, mut given) = (fields, vec![]);
                while let Node::Pi(_, a, b) = rest.clone().node() {
                    let x = self.term(&mut ctx, a, 2)?;
                    given.push((x.clone(), a.clone()));
                    rest = put(b, &x);
                }
                if given.is_empty() {
                    return None;
                }
                let i = self.r.below(given.len());
                // Itself, or another one that could be taken for it.
                let alike: Vec<usize> = (0..given.len()).filter(|&j| same(&given[j].1, &given[i].1)).collect();
                let j = *self.r.pick(&alike);
                let all: Vec<Term> = given.iter().map(|g| g.0.clone()).collect();
                let made = apps(apps(constant(&constructor, ls), args), &all);
                (self.unknown(), given[i].1.clone(), part_of(&name, i, &made), all[j].clone())
            }
            0 => (self.unknown(), of.clone(), var(0), var(1)),
            1 | 2 => {
                let mut inside = ctx.clone();
                let (mut rest, mut doms) = (fields, vec![]);
                while let Node::Pi(_, a, b) = rest.clone().node() {
                    doms.push(a.clone());
                    inside.push(a.clone());
                    rest = b.clone();
                }
                // The body also sees p and q, which the closed types above don't mention.
                let nat = constant("Nat", &[]);
                let body = self.term(&mut inside, &nat, 3)?;
                let levels = self.env.get(&format!("{name}.rec"))?.levels.len();
                let ls: Vec<Level> = (0..levels).map(|_| self.unknown()).collect();
                let minor = doms.iter().rev().fold(body.clone(), |t, d| lam(d.clone(), t));
                let rec = apps(constant(&format!("{name}.rec"), &ls), args);
                let left = apps(rec, &[lam(of.clone(), nat.clone()), minor, var(1)]);
                let parts: Vec<Term> = parts.into_iter().map(|p| p.0).collect();
                (Level::num(1), nat, left, fill(&body, &parts))
            }
            _ => {
                let mut given = vec![];
                let from_q = if self.r.chance(40) { self.r.below(parts.len().max(1)) } else { parts.len() };
                for (i, (p, ty)) in parts.iter().enumerate() {
                    given.push(match self.r.below(12) {
                        _ if i == from_q => fill(p, &[var(0), var(0)]),
                        0 => self.term(&mut ctx, ty, 2)?,
                        1 => self.r.pick(&parts).0.clone(),
                        2 => fill(p, &[var(0), var(0)]),
                        _ => p.clone(),
                    });
                }
                (self.unknown(), of.clone(), apps(apps(constant(&constructor, ls), args), &given), var(1))
            }
        };
        let right = if self.r.chance(8) { self.spoiled(&right) } else { right };
        let claim = apps(constant("Eq", &[at.clone()]), &[ty.clone(), left.clone(), right.clone()]);
        let proof = apps(constant("Eq.refl", &[at]), &[ty, if self.r.chance(50) { left } else { right }]);
        Some((pi(of.clone(), pi(of.clone(), claim)), lam(of.clone(), lam(of, proof))))
    }

    /// Finds the levels, and what was left out in some of the texts. Whatever the
    /// search comes up with is judged like any other term.
    fn solved(&mut self, levels: &[Rc<str>], ty: &Term, value: &Term) -> (Term, Term) {
        let (mut t, mut v) = self.with_solver(levels, ty, value);
        if self.r.chance(25) {
            (t, v) = (self.renamed(&t, 0), self.renamed(&v, 0));
        }
        if self.r.chance(8) {
            v = self.with_type_let(&v);
        }
        (t, v)
    }

    fn with_solver(&mut self, levels: &[Rc<str>], ty: &Term, value: &Term) -> (Term, Term) {
        if self.r.chance(40) {
            let (mut t, mut v) = (ty.clone(), value.clone());
            for _ in 0..1 + self.r.below(3) {
                if self.r.chance(30) { t = self.with_let(&t) } else { v = self.with_let(&v) }
            }
            let mut gaps = 0;
            t = self.with_gaps(&t, 0, 0, &mut gaps);
            let whole = self.with_gaps(&v, 0, 0, &mut gaps);
            v = self.with_gaps(&v, 0, 6, &mut gaps);
            for v in [v, whole] {
                if let Ok((t, Some(v))) = self.env.solve(levels, &t, Some(&v), BUDGET) {
                    self.lets += 1;
                    return if self.r.chance(10) { (self.other_lets(&t), self.other_lets(&v)) } else { (t, v) };
                }
            }
            self.no_lets += 1;
        }
        if self.r.chance(40) {
            let mut gaps = 0;
            let t = if self.r.chance(30) { self.with_gaps(ty, 0, 6, &mut gaps) } else { ty.clone() };
            let v = self.with_gaps(value, 0, 6, &mut gaps);
            if let Ok((t, Some(v))) = self.env.solve(levels, &t, Some(&v), BUDGET) {
                return (t, v);
            }
        }
        match self.env.solve(levels, ty, Some(value), BUDGET) {
            Ok((t, v)) => (t, v.unwrap()),
            Err(_) => (guess(ty, &mut self.r), guess(value, &mut self.r)),
        }
    }

    /// Leaves out what is a hole, and other parts at random.
    fn with_gaps(&mut self, t: &Term, depth: usize, percent: usize, gaps: &mut u32) -> Term {
        if matches!(t.node(), Node::Hole(_)) || self.r.chance(percent) {
            *gaps += 1;
            let scope: Vec<Term> = (0..depth).rev().map(var).collect();
            return apps(new(Node::Unknown(*gaps, "_".into())), &scope);
        }
        change(t, |part, under| self.with_gaps(part, depth + under, percent, gaps))
    }

    fn try_term(&mut self, name: &str) -> Option<String> {
        let levels: Vec<Rc<str>> = vec!["u".into(), "v".into()];
        let mut ctx = vec![];
        let (ty, value) = if self.r.chance(45) {
            // Two terms, and the claim that they compute to the same.
            let any = self.unknown();
            let of = match self.r.below(12) {
                10 | 11 => self.record_type(&mut ctx, &any, 2)?,
                8 => constant("claim", &[]),
                9 => self.a_type(&mut ctx, &Level::zero(), 1),
                0..=2 => constant("Bool", &[]),
                3..=5 => constant("Nat", &[]),
                6 => Term::app(constant("List", &[Level::zero()]), constant("Bool", &[])),
                _ => pi(constant("Bool", &[]), constant("Bool", &[])),
            };
            let binders = self.r.below(3);
            let mut doms: Vec<Term> = vec![];
            for _ in 0..binders {
                let fuel = self.r.below(2);
                doms.push(self.a_type(&mut ctx, &Level::num(1), fuel));
                ctx.push(doms.last().unwrap().clone());
            }
            let of = shift(&of, binders);
            let one = self.unknown();
            let a = self.term(&mut ctx, &of, 5)?;
            let b = if self.r.chance(15) { self.spoiled(&a) } else { self.term(&mut ctx, &of, 3)? };
            let ty = apps(constant("Eq", &[one.clone()]), &[of.clone(), a.clone(), b.clone()]);
            let proof = apps(constant("Eq.refl", &[one]), &[of, if self.r.chance(50) { a } else { b }]);
            let wrap = |t: Term, make: fn(Term, Term) -> Term| doms.iter().rev().fold(t, |t, d| make(d.clone(), t));
            (wrap(ty, pi), wrap(proof, lam))
        } else {
            let any = self.level();
            let ty = self.a_type(&mut ctx, &any, 4);
            let value = self.term(&mut ctx, &ty, 5)?;
            (ty, value)
        };
        if size(&ty) + size(&value) > 400 {
            return None;
        }
        let (mut ty, mut value) = self.solved(&levels, &ty, &value);
        match self.r.below(12) {
            0 | 1 => value = self.spoiled(&value),
            2 => ty = self.spoiled(&ty),
            3 => value = self.other_levels(&value),
            4 => ty = self.other_levels(&ty),
            _ => {}
        }
        let kind = if self.r.chance(50) { Kind::Def } else { Kind::Theorem };
        let word = if kind == Kind::Def { "def" } else { "theorem" };
        let verdict = self.env.add(name, kind, &levels, &ty, Some(&value), BUDGET).map(|_| ());
        Some(format!("{} {}", verdict_word(verdict)?, export::declaration(word, name, &levels, &ty, Some(&value))))
    }

    /// `T.rec .. (c fields)` for any constructor c, and what the rule says that it is.
    fn about_a_rule(&mut self) -> Option<(Term, Term)> {
        let mut name = self.r.pick(&self.recursors).clone();
        if self.r.chance(10) {
            name = ["Quot.lift", "Quot.ind"][self.r.below(2)].into();
        } else if self.r.chance(50) {
            // One for a type that is held, such as `Rose.rec_1`.
            let held: Vec<_> = self.recursors.iter().filter(|n| n.contains(".rec_")).cloned().collect();
            name = self.r.pick(&held).clone();
        }
        let d = self.env.get(&name)?;
        let (names, ty, rules) = (d.levels.clone(), d.ty.clone(), d.rules().len());
        if rules == 0 {
            return None;
        }
        let at = self.r.below(rules);
        let levels: Vec<Level> = names.iter().map(|_| self.level()).collect();
        let rule = &self.env.get(&name)?.rules()[at];
        let (mut doms, mut right) = (vec![], with_levels(&rule.result, &names, &levels));
        while let Node::Lam(_, a, b) = right.clone().node() {
            doms.push(a.clone());
            right = b.clone();
        }
        let (n, fields) = (doms.len(), rule.fields);
        let vars = |from: usize, to: usize| -> Vec<Term> { (from..to).map(|i| var(n - 1 - i)).collect() };
        let mut left = apps(constant(&name, &levels), &vars(0, n - fields));
        let mut rest = with_levels(&ty, &names, &levels);
        for x in vars(0, n - fields) {
            let Node::Pi(_, _, b) = rest.node() else { return None };
            rest = put(b, &x);
        }
        // The indices, and then the value: `(i : ..) -> (t : M params i) -> motive i t`
        let (mut end, mut indices) = (rest.clone(), 0);
        let major = loop {
            let now = end.clone();
            let Node::Pi(_, a, b) = now.node() else { return None };
            if !matches!(b.node(), Node::Pi(..)) {
                break a.clone();
            }
            (end, indices) = (put(b, &var(0)), indices + 1);
        };
        let (family, args) = spine(&major);
        let Node::Const(_, ls) = family.node() else { return None };
        let params = &args[..args.len() - indices];
        let made = self.env.get(&rule.constructor)?;
        let mut whole = constant(&rule.constructor, ls);
        let mut made_ty = with_levels(&made.ty, &made.levels, ls);
        for x in params.iter().cloned().chain(vars(n - fields, n)) {
            let Node::Pi(_, _, b) = made_ty.node() else { return None };
            made_ty = put(b, &x);
            whole = Term::app(whole, x);
        }
        for x in spine(&made_ty).1.get(params.len()..)?.iter().cloned().chain([whole]) {
            let Node::Pi(_, _, b) = rest.node() else { return None };
            rest = put(b, &x);
            left = Term::app(left, x);
        }
        if self.r.chance(40) {
            right = self.spoiled(&right);
        }
        let one = self.unknown();
        let wrap = |t: Term, make: fn(Term, Term) -> Term| doms.iter().rev().fold(t, |t, d| make(d.clone(), t));
        let ty = apps(constant("Eq", &[one.clone()]), &[rest.clone(), left, right.clone()]);
        Some((wrap(ty, pi), wrap(apps(constant("Eq.refl", &[one]), &[rest, right]), lam)))
    }

    /// Another data type that holds one of `own`, such as `List T`.
    fn holding(&mut self, ctx: &Ctx, own: &Own, fuel: usize) -> Term {
        let (name, params) = self.r.pick(&self.families).clone();
        let d = self.env.get(&name).unwrap();
        let (names, ty) = (d.levels.clone(), d.ty.clone());
        let levels: Vec<Level> = names.iter().map(|_| if self.r.chance(80) { self.unknown() } else { self.level() }).collect();
        let (mut t, mut rest) = (constant(&name, &levels), with_levels(&ty, &names, &levels));
        for i in 0.. {
            let now = head(&rest);
            let Node::Pi(_, a, b) = now.node() else { break };
            let a = head(a);
            let x = match a.node() {
                Node::Sort(_) if i < params && self.r.chance(75) => self.own(ctx, own),
                Node::Sort(_) => self.field(ctx, own, fuel),
                Node::Pi(_, x, y) if matches!(head(y).node(), Node::Sort(_)) => {
                    let mut inner = ctx.clone();
                    inner.push(x.clone());
                    lam(x.clone(), if self.r.chance(50) { self.own(&inner, own) } else { self.field(&inner, own, 0) })
                }
                _ => {
                    let mut all: Vec<Term> =
                        (0..ctx.len()).filter(|i| same(&shift(&ctx[ctx.len() - 1 - i], i + 1), &a)).map(var).collect();
                    if same(&a, &constant("Nat", &[])) {
                        all.push(constant("Nat.zero", &[]));
                    }
                    if all.is_empty() { constant("Nat.zero", &[]) } else { self.r.pick(&all).clone() }
                }
            };
            rest = put(b, &x);
            t = Term::app(t, x);
        }
        t
    }

    /// A type for a parameter, index or field of the data types `own`.
    fn field(&mut self, ctx: &Ctx, own: &Own, fuel: usize) -> Term {
        let of_type = |ctx: &Ctx, t: &Term| -> Vec<Term> {
            (0..ctx.len()).filter(|i| same(&shift(&ctx[ctx.len() - 1 - i], i + 1), t)).map(var).collect()
        };
        match self.r.below(if fuel == 0 { 8 } else { 17 }) {
            0 => constant("Nat", &[]),
            1 => constant("Bool", &[]),
            2 if !self.neat => new(Node::Sort(self.level())),
            2..=4 => {
                // A type variable, or a family applied to something in scope.
                let mut all = vec![];
                for i in 0..ctx.len() {
                    match shift(&ctx[ctx.len() - 1 - i], i + 1).node() {
                        Node::Sort(_) => all.push(var(i)),
                        Node::Pi(_, a, b) if matches!(b.node(), Node::Sort(_)) => {
                            all.extend(of_type(ctx, a).into_iter().map(|x| Term::app(var(i), x)));
                        }
                        _ => {}
                    }
                }
                if all.is_empty() { constant("Nat", &[]) } else { self.r.pick(&all).clone() }
            }
            5..=7 => self.own(ctx, own),
            8..=10 => {
                let a = self.field(ctx, own, fuel - 1);
                let mut inner = ctx.clone();
                inner.push(a.clone());
                pi(a, self.field(&inner, own, fuel - 1))
            }
            11 => Term::app(constant("List", &[self.unknown()]), self.field(ctx, own, fuel - 1)),
            14..=16 if !own.is_empty() => self.holding(ctx, own, fuel - 1),
            12 => {
                let i = self.r.below(ctx.len().max(1));
                if ctx.is_empty() {
                    return constant("True", &[]);
                }
                let a = shift(&ctx[ctx.len() - 1 - i], i + 1);
                let other = self.r.pick(&of_type(ctx, &a)).clone();
                apps(constant("Eq", &[self.level()]), &[a, var(i), other])
            }
            // Something that computes to a type.
            _ => {
                let b = self.field(ctx, own, fuel - 1);
                let a = constant("Nat", &[]);
                Term::app(lam(a, shift(&b, 1)), constant("Nat.zero", &[]))
            }
        }
    }

    /// One of the types themselves, most often with the right parameters.
    fn own(&mut self, ctx: &Ctx, own: &Own) -> Term {
        if own.is_empty() {
            return constant("Nat", &[]);
        }
        let (name, params, indices) = self.r.pick(own);
        let mut args: Vec<Term> = (0..*params).map(|i| var(ctx.len() - 1 - i)).collect();
        for want in indices {
            let want = fill(want, &args);
            let mut all: Vec<Term> =
                (0..ctx.len()).filter(|i| same(&shift(&ctx[ctx.len() - 1 - i], i + 1), &want)).map(var).collect();
            if same(&want, &new(Node::Sort(Level::num(1)))) {
                all.push(constant("Nat", &[]));
                if self.r.chance(20) {
                    // The type in its own index, which no field and no result may have.
                    all = vec![self.own(ctx, own)];
                }
            }
            if same(&want, &constant("Nat", &[])) {
                all.push(constant("Nat.zero", &[]));
                if let Some(x) = all.first().cloned() {
                    all.push(Term::app(constant("Nat.succ", &[]), x));
                }
            }
            args.push(if all.is_empty() { var(0) } else { self.r.pick(&all).clone() });
        }
        if *params > 0 && self.r.chance(6) {
            // Another term of the parameter's type, which is wrong in any place.
            let i = self.r.below(*params);
            let want = shift(&ctx[i], ctx.len() - i);
            let small = constant("Nat", &[]);
            args[i] = match want.node() {
                Node::Sort(_) => [pi(args[i].clone(), shift(&args[i], 1)), small][self.r.below(2)].clone(),
                _ if same(&want, &small) => Term::app(constant("Nat.succ", &[]), args[i].clone()),
                _ => args[i].clone(),
            };
        }
        let mut levels = vec![Level::param("u"), Level::param("v")];
        if self.r.chance(2) {
            levels.swap(0, 1);
        }
        apps(constant(name, &levels), &args)
    }

    /// `(doms) -> end`, with a part that shows only after computing.
    fn hidden(&mut self, end: Term, doms: &[Term]) -> Term {
        let at = self.r.below(doms.len() + 1);
        let arrows = |end: Term, doms: &[Term]| doms.iter().rev().fold(end, |t, d| pi(d.clone(), t));
        let inner = lam(constant("Nat", &[]), shift(&arrows(end, &doms[at..]), 1));
        arrows(Term::app(inner, constant("Nat.zero", &[])), &doms[..at])
    }

    /// The types of `count` more binders after those in `ctx`.
    fn binders(&mut self, ctx: &mut Ctx, count: usize) {
        for _ in 0..count {
            let family = self.r.chance(25) && !ctx.is_empty();
            let t = if self.neat && self.r.chance(80) {
                [constant("Nat", &[]), new(Node::Sort(Level::num(1)))][(ctx.len() == 0) as usize].clone()
            } else if family {
                let i = self.r.below(ctx.len());
                let a = if matches!(ctx[ctx.len() - 1 - i].node(), Node::Sort(_)) { var(i) } else { constant("Nat", &[]) };
                pi(a, new(Node::Sort(self.level())))
            } else if self.r.chance(60) {
                new(Node::Sort(self.level()))
            } else if self.r.chance(35) {
                constant("claim", &[])
            } else {
                self.field(ctx, &[], 1)
            };
            ctx.push(t);
        }
    }

    fn try_data(&mut self, name: &str) -> Option<String> {
        self.neat = self.r.chance(50);
        let line = self.random_data(name);
        self.neat = false;
        line
    }

    fn random_data(&mut self, name: &str) -> Option<String> {
        let levels: Vec<Rc<str>> = vec!["u".into(), "v".into()];
        let telescope = |end: Term, doms: &[Term]| doms.iter().rev().fold(end, |t, d| pi(d.clone(), t));
        let params = self.r.below(3);
        let mut shared: Ctx = vec![];
        self.binders(&mut shared, params);
        let on_types = self.r.chance(6);
        let sort = match self.r.below(4) {
            _ if on_types => Level::num(1),
            0 => Level::zero(),
            1 => Level::num(1),
            _ => self.level(),
        };
        let count = [1, 1, 1, 2, 2, 3][self.r.below(6)];
        let (mut own, mut tys) = (vec![], vec![]);
        for k in 0..count {
            let mut ctx = shared.clone();
            let indices = if self.neat { [0, 0, 1][self.r.below(3)] } else { self.r.below(3) };
            if on_types {
                ctx.push(new(Node::Sort(Level::num(1))));
            } else {
                self.binders(&mut ctx, indices);
            }
            let sort = if k > 0 && self.r.chance(6) { self.level() } else { sort.clone() };
            tys.push(if self.r.chance(6) { self.hidden(new(Node::Sort(sort)), &ctx) } else { telescope(new(Node::Sort(sort)), &ctx) });
            let called = if k == 0 { name.to_string() } else { format!("{name}{}", ["b", "c"][k - 1]) };
            own.push((called, params, ctx[params..].to_vec()));
        }
        let mut types = vec![];
        for (k, ty) in tys.into_iter().enumerate() {
            let mut constructors = vec![];
            for i in 0..self.r.below(if count == 1 { 4 } else { 3 }) {
                let mut inside = shared.clone();
                for _ in 0..self.r.below(4) {
                    let f = self.field(&inside, &own, 2);
                    inside.push(f);
                }
                // Now and then something is said about a value of the type itself.
                if self.r.chance(6) {
                    let t = self.own(&inside, &own[k..=k]);
                    inside.push(t.clone());
                    inside.push(apps(constant("At", &[self.unknown()]), &[shift(&t, 1), var(0)]));
                } else if self.r.chance(2) {
                    // Or it is held by a quotient, which is no data type.
                    let t = self.own(&inside, &own[k..=k]);
                    let all = lam(t.clone(), lam(shift(&t, 1), constant("True", &[])));
                    inside.push(apps(constant("Quot", &[self.unknown()]), &[t, all]));
                }
                // Now and then a field takes the place of a parameter of its type.
                // An equal value is not enough, and any two proofs are equal.
                let proofs: Vec<usize> = (0..params).filter(|&p| same(&shared[p], &constant("claim", &[]))).collect();
                let stand_in = match self.r.below(100) {
                    0..=9 if params > 0 => Some(self.r.below(params)),
                    10..=39 if !proofs.is_empty() => Some(*self.r.pick(&proofs)),
                    _ => None,
                };
                if let Some(p) = stand_in {
                    inside.push(shift(&inside[p], inside.len() - p));
                }
                let mut end = match self.r.below(100) {
                    0..=2 => constant("Nat", &[]),
                    3 | 4 => self.own(&inside, &own),
                    _ => self.own(&inside, &own[k..=k]),
                };
                if let Some(p) = stand_in {
                    let (head, mut args) = spine(&end);
                    if p < args.len() {
                        args[p] = var(0);
                        end = apps(head, &args);
                    }
                }
                let written = if self.r.chance(6) { self.hidden(end, &inside) } else { telescope(end, &inside) };
                constructors.push((Rc::from(format!("{}.c{i}", own[k].0)), written));
            }
            types.push(DataType { name: own[k].0.as_str().into(), ty, constructors });
        }
        if self.r.chance(6) {
            let t = self.r.below(count);
            types[t].ty = self.spoiled(&types[t].ty);
        }
        if self.r.chance(12) {
            let t = self.r.below(count);
            if !types[t].constructors.is_empty() {
                let c = self.r.below(types[t].constructors.len());
                types[t].constructors[c].1 = self.spoiled(&types[t].constructors[c].1);
            }
        }
        if self.r.chance(15) {
            let t = self.r.below(count);
            types[t].ty = self.with_type_let(&types[t].ty);
        }
        for (_, c) in types.iter_mut().flat_map(|t| &mut t.constructors) {
            if self.r.chance(15) {
                *c = self.with_type_let(c);
            }
            if self.r.chance(8) {
                *c = self.renamed(c, 0);
            }
        }
        let mut result = self.env.add_data(&DataDecl { levels: &levels, params, types: &types }, BUDGET);
        if result.is_err() {
            // Levels that were left out can't be shown to Lean.
            for t in &mut types {
                t.ty = guess(&t.ty, &mut self.r);
                for (_, c) in &mut t.constructors {
                    *c = guess(c, &mut self.r);
                }
            }
            result = self.env.add_data(&DataDecl { levels: &levels, params, types: &types }, BUDGET);
        }
        let d = DataDecl { levels: &levels, params, types: &types };
        match result {
            Ok(added) => {
                self.note(&d, added.names);
                Some(format!("yes {}", export::data(&self.env, &d).unwrap()))
            }
            Err(f) => Some(format!("{} {}", verdict_word(Err(f))?, export::data_head(&d))),
        }
    }
}

/// The types of one declaration: name, number of parameters, and types of the indices.
type Own = [(String, usize, Vec<Term>)];

/// These leave nothing out, so the kernel gets them as they are written.
fn trap(env: &mut Env, mut p: syntax::Parsed) -> String {
    let known = |n: &str| Some(syntax::Known { levels: env.get(n)?.levels.len(), ..Default::default() });
    if p.keyword == "data" {
        let types = p.resolve_data(&known).ok().unwrap();
        let d = DataDecl { levels: &p.levels, params: p.params, types: &types };
        env.add_data(&d, DEFAULT_BUDGET).ok().unwrap();
        return format!("yes {}", export::data(env, &d).unwrap());
    }
    let (ty, value) = p.resolve(&known).ok().unwrap();
    let verdict = env.add(&p.name, Kind::Theorem, &p.levels, &ty, value.as_ref(), DEFAULT_BUDGET);
    format!("{} {}", verdict_word(verdict.map(|_| ())).unwrap(), export::declaration("theorem", &p.name, &p.levels, &ty, value.as_ref()))
}

fn verdict_word(v: Result<(), Failure>) -> Option<String> {
    match v {
        Ok(()) => Some("yes".into()),
        Err(Failure::Rejected(r)) => Some(format!("no:{}", r.code)),
        Err(Failure::Limit) => Some("no:limit".into()),
        Err(Failure::Incomplete(_) | Failure::Unreadable) => None,
    }
}

fn part(t: &Term, at: &mut usize) -> Option<Term> {
    part_under(t, at, 0).map(|(part, _)| part)
}
/// Part number `at`, and how many binders it is under.
fn part_under(t: &Term, at: &mut usize, depth: usize) -> Option<(Term, usize)> {
    if *at == 0 {
        return Some((t.clone(), depth));
    }
    *at -= 1;
    t.node().parts().find_map(|(part, under)| part_under(part, at, depth + under as usize))
}

fn change_levels(t: &Term, f: &mut impl FnMut(&Level) -> Level) -> Term {
    match t.node() {
        Node::Sort(l) => new(Node::Sort(f(l))),
        Node::Const(c, ls) => new(Node::Const(c.clone(), ls.iter().map(f).collect())),
        _ => change(t, |part, _| change_levels(part, f)),
    }
}
fn with_levels(t: &Term, names: &[Rc<str>], levels: &[Level]) -> Term {
    use lunna::kernel::Shape::Param;
    let new = |s: &_| if let Param(p) = s { names.iter().position(|n| n == p).map(|i| levels[i].clone()) } else { None };
    change_levels(t, &mut |l| l.replace(&new))
}
fn guess(t: &Term, r: &mut Rng) -> Term {
    use lunna::kernel::Shape::Meta;
    change_levels(t, &mut |l| {
        let n = r.below(2) as u32;
        l.replace(&|s| matches!(s, Meta(_)).then(|| Level::num(n)))
    })
}

/// Puts arguments for the variables of a telescope, given from the outside in.
fn fill(t: &Term, args: &[Term]) -> Term {
    let n = args.len();
    map(t, 0, &|i, d| {
        if i < d {
            var(i)
        } else if i - d < n {
            shift(&args[n - 1 - (i - d)], d)
        } else {
            var(i - n)
        }
    })
}

fn same(a: &Term, b: &Term) -> bool {
    matches(a, b, 0, 0, &mut vec![])
}

/// Is `t` an instance of `pattern`, whose variables from `depth` to
/// `depth + n` stand for anything? Levels are left for the solver.
fn matches(pattern: &Term, t: &Term, n: usize, depth: usize, found: &mut Vec<Option<Term>>) -> bool {
    match (pattern.node(), t.node()) {
        (Node::Var(i), _) if (depth..depth + n).contains(&(*i as usize)) => {
            if depth > 0 {
                return false; // under a binder: not needed here
            }
            let slot = &mut found[*i as usize];
            match slot {
                Some(old) => same(&old.clone(), t),
                None => {
                    *slot = Some(t.clone());
                    true
                }
            }
        }
        (Node::Var(i), Node::Var(j)) => (if *i as usize >= depth + n { *i as usize - n } else { *i as usize }) == *j as usize,
        (Node::Sort(_), Node::Sort(_)) => true,
        (Node::Num(_, a), Node::Num(_, b)) => a == b,
        (Node::Text(a), Node::Text(b)) => a == b,
        (Node::Const(a, _), Node::Const(b, _)) => a == b,
        (Node::Part(s, i, a), Node::Part(t, j, b)) => s == t && i == j && matches(a, b, n, depth, found),
        (Node::App(a, b), Node::App(c, d)) => matches(a, c, n, depth, found) && matches(b, d, n, depth, found),
        (Node::Lam(_, a, b), Node::Lam(_, c, d)) | (Node::Pi(_, a, b), Node::Pi(_, c, d)) => {
            matches(a, c, n, depth, found) && matches(b, d, n, depth + 1, found)
        }
        (Node::Let(_, a, v, b), Node::Let(_, c, w, d)) => {
            matches(a, c, n, depth, found) && matches(v, w, n, depth, found) && matches(b, d, n, depth + 1, found)
        }
        _ => false,
    }
}

fn main() {
    let all_good = std::thread::Builder::new().stack_size(1 << 30).spawn(run).unwrap().join().unwrap();
    std::process::exit(if all_good { 0 } else { 1 });
}

fn run() -> bool {
    let arg = |i: usize, or: u64| std::env::args().nth(i).and_then(|a| a.parse().ok()).unwrap_or(or);
    let (seed, count) = (arg(1, 1), arg(2, 1000));
    let mut g = Gen { r: Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1), env: Env::default(), pool: vec![], records: vec![], families: vec![], recursors: vec![], divisions: vec![], ways: vec![], unknowns: 0, neat: false, lets: 0, no_lets: 0 };
    // The same declarations go through the engine for the text and through `env`.
    let (mut engine, mut all_good) = (Engine::default(), true);
    // From here on, some shortcuts are refused.
    let proofs = DIVISION.find("theorem chain").and_then(|a| DIVISION[a..].split("-- These need").next()).unwrap();
    let all = [START, proofs, SHORTCUTS].map(syntax::split);
    let start = all[0].len();
    for (i, (_, mut source)) in all.into_iter().flatten().enumerate() {
        let mut declare = |source: &str| {
            engine.apply(&obj([("op", "declare".into()), ("source", source.into()), ("budget", DEFAULT_BUDGET.into())])).unwrap()
        };
        let mut r = declare(&source);
        // What must not be a shortcut is still true.
        if matches!(r.str("code"), Some("not-a-shortcut" | "shortcut-on-trust" | "shortcut-too-slow")) {
            source = source.replacen("shortcut", "theorem", 1);
            r = declare(&source);
        }
        // Only with a planted bug. The comparison should still get to see that one.
        if r.str("verdict") != Some("admitted") {
            eprintln!("{r}");
            all_good = false;
            continue;
        }
        let mut p = syntax::parse(&source).ok().unwrap();
        let env = &mut g.env;
        let known = |n: &str| engine.known(n);
        if let Some((eq, _)) = p.equality() {
            let names = env.add_quotient(&p.name, eq, DEFAULT_BUDGET).ok().unwrap().names;
            g.know(names);
        } else if p.keyword == "data" {
            let types = p.resolve_data(&known).ok().unwrap();
            let d = DataDecl { levels: &p.levels, params: p.params, types: &types };
            let names = env.add_data(&d, DEFAULT_BUDGET).ok().unwrap().names;
            g.note(&d, names);
        } else {
            let (ty, value) = p.resolve(&known).ok().unwrap();
            let (ty, value) = engine.solve(&p, &ty, value.as_ref(), DEFAULT_BUDGET).ok().unwrap();
            let kind = if p.keyword == "def" { Kind::Def } else if p.has_value { Kind::Theorem } else { Kind::Axiom };
            match &value {
                Some(proof) if p.keyword == "shortcut" => env.add_shortcut(&p.name, &p.levels, &ty, proof, DEFAULT_BUDGET),
                _ => env.add(&p.name, kind, &p.levels, &ty, value.as_ref(), DEFAULT_BUDGET),
            }
            .ok()
            .unwrap();
            // These names are kept for claims about them.
            if i < start {
                g.pool.push((p.name.as_str().into(), p.levels.len()));
            } else if kind == Kind::Def && p.name.starts_with("way.") {
                g.ways.push(p.name.as_str().into());
            } else if kind == Kind::Def && p.name != "rounds" {
                g.divisions.push(p.name.as_str().into());
            }
        }
    }
    for line in engine.export().unwrap() {
        println!("yes {line}");
    }
    for (_, source) in syntax::split(TRAPS) {
        println!("{}", trap(&mut g.env, syntax::parse(&source).ok().unwrap()));
    }
    let mut made = 0;
    while made < count {
        let name = format!("t{made}");
        let line = match g.r.below(20) {
            0..=5 => g.try_data(&name),
            6 | 7 => g.try_sum(&name),
            8..=12 => g.try_equal(&name),
            _ => g.try_term(&name),
        };
        if let Some(line) = line {
            println!("{line}");
            made += 1;
        }
    }
    eprintln!("seed {seed}: {} texts with `let`, and {} more that the solver gave up on", g.lets, g.no_lets);
    all_good
}
