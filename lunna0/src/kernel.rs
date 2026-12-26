//! The trusted core. If this file is right, nothing false gets admitted
//! (beyond what the axioms already say). It knows nothing about files, agents
//! or logs, and `Env::add` is the only way into the environment.
//!
//! The logic is a subset of Lean's: dependent functions, definitions, an
//! impredicative `Prop`, universes with parameters, and data types (`data.rs`).
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

mod data;
mod fill;
mod level;
mod number;
mod quotient;
mod record;
mod shortcut;
mod steps;
mod text;
pub use data::{Added, DataDecl, DataType, Rule};
pub use level::{Level, MAX_SIZE, Shape};
pub use number::Number;
pub use steps::{Author, Does, Step, Unread};

// ---------------------------------------------------------------- terms

/// Variables are de Bruijn indices: `Var(0)` is the nearest binder. The names
/// kept in binders are only for printing.
pub enum Node {
    Var(u32),
    Sort(Level),
    /// A declared name, with a level for each of its level parameters.
    Const(Rc<str>, Rc<[Level]>),
    App(Term, Term),
    Lam(Rc<str>, Term, Term),
    Pi(Rc<str>, Term, Term),
    /// `let x : A := v; b`: b, where x is a short name for v.
    Let(Rc<str>, Term, Term, Term),
    Hole(Rc<str>),
    /// Left out by the author, and still to be found. See `fill.rs`.
    Unknown(u32, Rc<str>),
    /// `100`, short for that many `succ` around `zero`, and its data type.
    Num(Rc<str>, Rc<Number>),
    /// `"ab"`, short for the `String` of these characters. See `text.rs`.
    Text(Rc<str>),
    /// `Pair.1 p`: a part of a record, counted from 0 here.
    Part(Rc<str>, u32, Term),
    /// A variable that the kernel opened while it builds a recursor. Source
    /// text can't contain one, and `infer` refuses any that it didn't make.
    Free(u32, Rc<str>),
}

#[derive(Clone)]
pub struct Term(Rc<Cell>);

struct Cell {
    node: Node,
    /// Bounds the free variables: all are below it. Closed terms have 0, so
    /// substitution can skip them.
    loose: u32,
    /// Has level parameters or unknown levels.
    poly: bool,
    has_hole: bool,
    has_unknown: bool,
    /// Has a variable that `data.rs` opened.
    has_free: bool,
}

impl Node {
    /// The declarations that this refers to.
    fn names(&self) -> impl Iterator<Item = &str> {
        let one = match self {
            Node::Const(c, _) | Node::Part(c, ..) | Node::Num(c, _) => Some(&**c),
            _ => None,
        };
        let all: &[&str] = if let Node::Text(_) = self { &text::TEXT_NAMES } else { &[] };
        one.into_iter().chain(all.iter().copied())
    }

    /// The terms that this one is made of, and how many binders of its own each is
    /// under. This and `map` are the only places that say so.
    pub fn parts(&self) -> impl Iterator<Item = (&Term, u32)> {
        let all = match self {
            Node::App(a, b) => [Some((a, 0)), Some((b, 0)), None],
            Node::Lam(_, a, b) | Node::Pi(_, a, b) => [Some((a, 0)), Some((b, 1)), None],
            Node::Let(_, a, v, b) => [Some((a, 0)), Some((v, 0)), Some((b, 1))],
            Node::Part(_, _, a) => [Some((a, 0)), None, None],
            Node::Var(_) | Node::Sort(_) | Node::Const(..) | Node::Num(..) | Node::Text(_) => [None; 3],
            Node::Hole(_) | Node::Unknown(..) | Node::Free(..) => [None; 3],
        };
        all.into_iter().flatten()
    }
}

impl Term {
    pub fn new(node: Node) -> Term {
        let mut cell = Cell {
            loose: if let Node::Var(i) = node { i + 1 } else { 0 },
            poly: match &node {
                Node::Sort(l) => !l.is_fixed(),
                Node::Const(_, ls) => ls.iter().any(|l| !l.is_fixed()),
                _ => false,
            },
            has_hole: matches!(node, Node::Hole(_)),
            has_unknown: matches!(node, Node::Unknown(..)),
            has_free: matches!(node, Node::Free(..)),
            node: Node::Var(0),
        };
        for (part, under) in node.parts() {
            cell.loose = cell.loose.max(part.loose().saturating_sub(under));
            cell.poly |= part.0.poly;
            cell.has_hole |= part.0.has_hole;
            cell.has_unknown |= part.0.has_unknown;
            cell.has_free |= part.0.has_free;
        }
        Term(Rc::new(Cell { node, ..cell }))
    }

    /// The same kind of term, made of what `f` makes of each part.
    pub fn map<E>(&self, mut f: impl FnMut(&Term, u32) -> Result<Term, E>) -> Result<Term, E> {
        Ok(Term::new(match self.node() {
            Node::App(a, b) => Node::App(f(a, 0)?, f(b, 0)?),
            Node::Lam(x, a, b) => Node::Lam(x.clone(), f(a, 0)?, f(b, 1)?),
            Node::Pi(x, a, b) => Node::Pi(x.clone(), f(a, 0)?, f(b, 1)?),
            Node::Let(x, a, v, b) => Node::Let(x.clone(), f(a, 0)?, f(v, 0)?, f(b, 1)?),
            Node::Part(of, i, a) => Node::Part(of.clone(), *i, f(a, 0)?),
            Node::Var(_) | Node::Sort(_) | Node::Const(..) | Node::Num(..) | Node::Text(_) => return Ok(self.clone()),
            Node::Hole(_) | Node::Unknown(..) | Node::Free(..) => return Ok(self.clone()),
        }))
    }
    pub fn node(&self) -> &Node {
        &self.0.node
    }
    pub fn loose(&self) -> u32 {
        self.0.loose
    }
    pub fn app(f: Term, a: Term) -> Term {
        Term::new(Node::App(f, a))
    }
    fn apps<'a>(self, args: impl IntoIterator<Item = &'a Term>) -> Term {
        args.into_iter().fold(self, |f, a| Term::app(f, a.clone()))
    }
    /// `f a b` as `f` and `[a, b]`.
    fn spine(&self) -> (&Term, Vec<&Term>) {
        let (mut head, mut args) = (self, vec![]);
        while let Node::App(f, a) = head.node() {
            args.push(a);
            head = f;
        }
        args.reverse();
        (head, args)
    }
    pub fn has_unknown_level(&self) -> bool {
        let mut found = false;
        self.visit(&mut |n| match n {
            Node::Sort(l) => found |= l.has_meta(),
            Node::Const(_, ls) => found |= ls.iter().any(Level::has_meta),
            _ => {}
        });
        found
    }

    /// Shows every part to `f`. A part that is shared by many places is seen
    /// once: a short text can compute to one that is astronomically long.
    fn visit(&self, f: &mut impl FnMut(&Node)) {
        let (mut seen, mut todo) = (HashSet::new(), vec![self]);
        while let Some(t) = todo.pop() {
            if t.node().parts().next().is_some() && !seen.insert(Rc::as_ptr(&t.0)) {
                continue;
            }
            todo.extend(t.node().parts().map(|(part, _)| part));
            f(t.node());
        }
    }
    fn has_hole(&self) -> bool {
        self.0.has_hole
    }
    /// Has an argument that was left out?
    fn has_unknown(&self) -> bool {
        self.0.has_unknown
    }
}

/// `Term::map`, where `f` may find that there is no such term.
fn map_if(t: &Term, mut f: impl FnMut(&Term, u32) -> Res<Option<Term>>) -> Res<Option<Term>> {
    match t.map(|part, under| f(part, under).map_err(Some)?.ok_or(None)) {
        Ok(t) => Ok(Some(t)),
        Err(None) => Ok(None),
        Err(Some(failure)) => Err(failure),
    }
}

// ---------------------------------------------------------- environment

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// Assumed, with no proof.
    Axiom,
    /// Assumed because a recorded run succeeded. Logically also an axiom.
    Attested,
    /// Has a value that conversion may unfold.
    Def,
    /// Proves a `Prop`. Its proof is checked, then never unfolded.
    Theorem,
    /// A data type, and what comes with it.
    Data,
    Constructor,
    Recursor,
}

pub struct Decl {
    pub kind: Kind,
    /// Its level parameters.
    pub levels: Vec<Rc<str>>,
    pub ty: Term,
    value: Option<Term>,
    recursor: Option<Rc<data::Recursor>>,
    family: Option<Rc<data::Family>>,
    role: Option<number::Role>,
    shortcut: Option<Rc<shortcut::Shortcut>>,
    record: Option<Rc<record::Record>>,
    order: usize,
    /// Every axiom and attested fact this rests on, at any depth.
    pub assumptions: BTreeSet<Rc<str>>,
}

/// A variable in scope.
#[derive(Clone)]
pub struct Local {
    pub name: Rc<str>,
    pub ty: Term,
    /// If `let` brought it in: what it is a name for.
    pub value: Option<Term>,
}

pub type Context = Vec<Local>;

/// `t` under these variables: `make` says if it is a `fun` or a type. Those that have
/// a value stay a `let`.
fn close_over(ctx: &[Local], make: fn(Rc<str>, Term, Term) -> Node, t: Term) -> Term {
    ctx.iter().rev().fold(t, |t, x| {
        let (name, ty) = (x.name.clone(), x.ty.clone());
        Term::new(match &x.value {
            Some(v) => Node::Let(name, ty, v.clone(), t),
            None => make(name, ty, t),
        })
    })
}

/// Where in a declaration something happened, such as `value`, `body`, `arg`.
pub type Path = Vec<Turn>;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Turn {
    To(&'static str),
    /// To a term of a proof by steps, by its number. This replaces all turns before it.
    Words(u32),
}

impl From<&'static str> for Turn {
    fn from(to: &'static str) -> Turn {
        Turn::To(to)
    }
}

pub struct Reason {
    pub code: &'static str,
    pub path: Path,
    pub context: Context,
    pub expected: Option<Term>,
    pub found: Option<Term>,
    /// Where these two part ways, computed: the innermost pair that differs.
    pub inside: Option<(Term, Term)>,
    /// If a step failed: the names of the goals that were open.
    pub open: Vec<Rc<str>>,
}

/// Why something is missing.
#[derive(Clone, Copy, PartialEq)]
pub enum Gap {
    /// A hole, which the author left on purpose.
    Hole,
    /// Left out, and nothing says what it is.
    LeftOut,
    /// The steps of a proof end before this is shown.
    Open,
    /// `auto` found nothing, or had no steps left.
    NotFound,
    Spent,
}

/// How many goals a report shows. Each comes with all its variables, so a long text
/// could make it grow without end.
pub const SHOWN_GOALS: usize = 40;

pub struct Goal {
    pub name: Rc<str>,
    pub gap: Gap,
    pub path: Path,
    pub context: Context,
    pub ty: Term,
    /// The first step that wasn't run, since `auto` gave up on all goals that were left.
    pub skipped: Option<Turn>,
}

/// The three ways to not be admitted. They call for different next moves, so
/// they are never merged: only `Rejected` says that the text is wrong.
pub enum Failure {
    Rejected(Box<Reason>),
    Incomplete(Vec<Goal>),
    Limit,
    /// A term in a step can't be read. The author knows why.
    Unreadable,
}

#[derive(Default)]
pub struct Env {
    decls: HashMap<Rc<str>, Decl>,
    /// How many were ever admitted, so that ages stay distinct.
    count: usize,
}

impl Env {
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.decls.keys().map(|n| &**n)
    }

    pub fn get(&self, name: &str) -> Option<&Decl> {
        self.decls.get(name)
    }

    /// Checks a declaration and admits it. Returns the steps used.
    pub fn add(
        &mut self,
        name: &str,
        kind: Kind,
        levels: &[Rc<str>],
        ty: &Term,
        value: Option<&Term>,
        budget: u64,
    ) -> Result<u64, Failure> {
        let mut c = Checker::new(self, levels, budget);
        if self.decls.contains_key(name) {
            return Err(c.reject("name-taken", None, None));
        }
        let needs_value = matches!(kind, Kind::Def | Kind::Theorem);
        let of_data = matches!(kind, Kind::Data | Kind::Constructor | Kind::Recursor);
        if needs_value != value.is_some() || of_data || !distinct(levels) {
            return Err(c.reject("malformed-declaration", None, None));
        }
        let prop_only = matches!(kind, Kind::Theorem | Kind::Attested);
        c.at("type", |c| c.statement(ty, prop_only))?;
        if let Some(v) = value {
            c.at("value", |c| c.check(v, ty))?;
        }
        if !c.goals.is_empty() {
            return Err(Failure::Incomplete(c.goals));
        }
        // Holes make conversion lenient, so this second, independent test
        // makes sure that no term with a hole gets past here.
        let open = |t: &Term| t.has_hole() || t.has_unknown();
        if open(ty) || value.is_some_and(open) {
            return Err(c.reject("hole-left", None, None));
        }
        let steps = c.steps;

        let mut assumptions = self.assumptions([ty].into_iter().chain(value));
        if !needs_value {
            assumptions.insert(name.into());
        }
        let value = value.filter(|_| kind == Kind::Def).cloned();
        let role = value.as_ref().and_then(|v| self.recognize(ty, v));
        self.insert(name, Decl { value, assumptions, role, ..Decl::new(kind, levels, ty) });
        Ok(steps)
    }

    fn insert(&mut self, name: &str, decl: Decl) {
        self.decls.insert(name.into(), Decl { order: self.count, ..decl });
        self.count += 1;
    }

    fn assumptions<'a>(&self, terms: impl IntoIterator<Item = &'a Term>) -> BTreeSet<Rc<str>> {
        let mut all = BTreeSet::new();
        for t in terms {
            t.visit(&mut |n| {
                for k in n.names() {
                    all.extend(self.decls[k].assumptions.iter().cloned());
                }
            });
        }
        all
    }

    /// Takes back an attested fact and everything that rests on it, and returns
    /// their names. What stays never mentions what went: a declaration's
    /// assumptions include those of all that it names.
    pub fn revoke(&mut self, fact: &str) -> Vec<Rc<str>> {
        if self.get(fact).is_none_or(|d| d.kind != Kind::Attested) {
            return vec![];
        }
        let mut gone: Vec<Rc<str>> = vec![];
        self.decls.retain(|name, d| {
            let keep = !d.assumptions.contains(fact);
            if !keep {
                gone.push(name.clone());
            }
            keep
        });
        gone.sort();
        gone
    }

    /// Does a term mention an attested fact, directly or through a definition?
    pub fn uses_evidence(&self, t: &Term) -> bool {
        let attested = |n: &Rc<str>| self.get(n).is_some_and(|d| d.kind == Kind::Attested);
        let mut found = false;
        t.visit(&mut |n| {
            for k in n.names() {
                found |= self.get(k).is_some_and(|d| d.assumptions.iter().any(attested));
            }
        });
        found
    }

    /// Checks that `ty` is a statement, without admitting anything.
    pub fn check_statement(
        &self,
        levels: &[Rc<str>],
        ty: &Term,
        prop_only: bool,
        budget: u64,
    ) -> Result<u64, Failure> {
        let mut c = Checker::new(self, levels, budget);
        if !distinct(levels) {
            return Err(c.reject("malformed-declaration", None, None));
        }
        c.at("type", |c| c.statement(ty, prop_only))?;
        if c.goals.is_empty() { Ok(c.steps) } else { Err(Failure::Incomplete(c.goals)) }
    }

    /// Checks that `ty` is a type and means the same as `wanted`.
    pub fn check_same(
        &self,
        levels: &[Rc<str>],
        ty: &Term,
        wanted: &Term,
        budget: u64,
    ) -> Result<(), Failure> {
        let mut c = Checker::new(self, levels, budget);
        c.path.push("type".into());
        c.statement(ty, false)?;
        if !c.goals.is_empty() {
            return Err(Failure::Incomplete(c.goals));
        }
        if c.equal(ty, wanted)? {
            return Ok(());
        }
        Err(c.reject("goal-changed", Some(wanted.clone()), Some(ty.clone())))
    }
}

// -------------------------------------------------------------- checker

impl Decl {
    /// The operation that the kernel computes at once for this definition.
    pub fn fast(&self) -> Option<&'static str> {
        self.role.as_ref().and_then(number::Role::operation)
    }

    /// The definition that this theorem is a shortcut for.
    pub fn shortcut_for(&self) -> Option<&str> {
        if let Some(number::Role::Shortcut(f)) = &self.role { Some(f) } else { None }
    }

    /// If this is a recursor, how it computes: one rule for each constructor.
    pub fn rules(&self) -> &[Rule] {
        self.recursor.as_ref().map_or(&[], |r| &r.rules)
    }

    fn new(kind: Kind, levels: &[Rc<str>], ty: &Term) -> Decl {
        Decl {
            kind,
            levels: levels.to_vec(),
            ty: ty.clone(),
            value: None,
            recursor: None,
            family: None,
            role: None,
            shortcut: None,
            record: None,
            order: 0,
            assumptions: BTreeSet::new(),
        }
    }
}

fn distinct(names: &[Rc<str>]) -> bool {
    names.iter().collect::<HashSet<_>>().len() == names.len()
}

struct Checker<'e> {
    env: &'e Env,
    /// The level parameters of the declaration.
    levels: Vec<Rc<str>>,
    /// Only while looking for what was left out, when nothing can be admitted.
    solver: Option<fill::Solver>,
    author: Option<&'e dyn Author>,
    /// Name and type of each `Free` variable.
    frees: Vec<(Rc<str>, Term)>,
    /// Results of `whnf` and `proof_type`, by the address of the term and the
    /// context it stands in. The term is kept, so that the address stays its own.
    seen: HashMap<Place, (Term, Term)>,
    /// What shortcuts gave, by function and inputs.
    values: HashMap<(Rc<str>, Vec<Rc<Number>>), Term>,
    proofs: HashMap<Place, (Term, Option<Term>)>,
    ctx: Context,
    /// A number for each context that was entered, to tell them apart.
    ctx_id: u64,
    last_ctx_id: u64,
    path: Path,
    goals: Vec<Goal>,
    /// Texts in quotes were found to fit.
    has_texts: bool,
    steps: u64,
    budget: u64,
}

type Res<T> = Result<T, Failure>;
type Place = (*const Cell, u64);

const EXPLAIN_BUDGET: u64 = 20_000;

impl<'e> Checker<'e> {
    fn new(env: &'e Env, levels: &[Rc<str>], budget: u64) -> Self {
        Checker {
            env,
            levels: levels.to_vec(),
            solver: None,
            author: None,
            frees: vec![],
            seen: HashMap::new(),
            values: HashMap::new(),
            proofs: HashMap::new(),
            ctx: vec![],
            ctx_id: 0,
            last_ctx_id: 0,
            path: vec![],
            goals: vec![],
            has_texts: false,
            steps: 0,
            budget,
        }
    }

    /// Every recursive call pays here, so the budget bounds time, memory and
    /// stack depth together. It counts work, not seconds, so it is repeatable.
    fn tick(&mut self) -> Res<()> {
        self.steps += 1;
        if self.steps > self.budget { Err(Failure::Limit) } else { Ok(()) }
    }

    fn reject(&self, code: &'static str, expected: Option<Term>, found: Option<Term>) -> Failure {
        Failure::Rejected(Box::new(Reason {
            code,
            path: self.path.clone(),
            context: self.ctx.clone(),
            expected,
            found,
            inside: None,
            open: vec![],
        }))
    }

    fn mismatch(&self, expected: &Term, found: &Term) -> Failure {
        // Only an explanation, so it has its own small budget and may fail.
        let mut c = Checker::new(self.env, &self.levels, EXPLAIN_BUDGET);
        c.frees = self.frees.clone();
        c.ctx = self.ctx.clone();
        // What is still unknown here is not what is wrong. On the way to the part that
        // is off, more of it turns up, which makes the explanation clearer.
        c.solver = Some(self.solver.clone().unwrap_or_default());
        let inside = c.difference(expected, found).unwrap_or(None).map(|(a, b)| (c.known(&a), c.known(&b)));
        let (expected, found) = (c.known(expected), c.known(found));
        match self.reject("type-mismatch", Some(expected), Some(found)) {
            Failure::Rejected(r) => Failure::Rejected(Box::new(Reason { inside, ..*r })),
            f => f,
        }
    }

    /// Follows two different terms inward for as long as only one part differs.
    fn difference(&mut self, a: &Term, b: &Term) -> Res<Option<(Term, Term)>> {
        let (mut a, mut b, mut deeper) = (self.whnf(a)?, self.whnf(b)?, false);
        loop {
            let ((f, xs), (g, ys)) = (a.spine(), b.spine());
            if xs.is_empty() || xs.len() != ys.len() || !self.same_shape(f, g)? {
                return Ok(deeper.then_some((a, b)));
            }
            let mut parts = None;
            for (x, y) in xs.into_iter().zip(ys) {
                if !self.equal(x, y)? {
                    parts = Some((self.whnf(x)?, self.whnf(y)?));
                    break;
                }
            }
            let Some(parts) = parts else { return Ok(None) };
            ((a, b), deeper) = (parts, true);
        }
    }

    fn at<T>(&mut self, step: &'static str, f: impl FnOnce(&mut Self) -> Res<T>) -> Res<T> {
        self.path.push(step.into());
        let r = f(self)?;
        self.path.pop();
        Ok(r)
    }

    fn under<T>(&mut self, name: &Rc<str>, ty: &Term, f: impl FnOnce(&mut Self) -> Res<T>) -> Res<T> {
        self.under_local(Local { name: name.clone(), ty: ty.clone(), value: None }, f)
    }

    fn under_let<T>(&mut self, name: &Rc<str>, ty: &Term, value: &Term, f: impl FnOnce(&mut Self) -> Res<T>) -> Res<T> {
        self.under_local(Local { name: name.clone(), ty: ty.clone(), value: Some(value.clone()) }, f)
    }

    fn under_local<T>(&mut self, x: Local, f: impl FnOnce(&mut Self) -> Res<T>) -> Res<T> {
        let outer = self.ctx_id;
        self.last_ctx_id += 1;
        self.ctx_id = self.last_ctx_id;
        self.ctx.push(x);
        let r = f(self)?;
        self.ctx.pop();
        self.ctx_id = outer;
        Ok(r)
    }

    /// Where we are in the text, for later. A copy costs its size.
    fn here(&mut self) -> Res<(Path, Context)> {
        self.steps += (self.path.len() + self.ctx.len()) as u64;
        self.tick()?;
        Ok((self.path.clone(), self.ctx.clone()))
    }

    /// Closed terms mean the same in every context.
    fn place(&self, t: &Term) -> Place {
        (Rc::as_ptr(&t.0), if t.loose() == 0 { 0 } else { self.ctx_id })
    }

    // ---- typing rules

    fn statement(&mut self, ty: &Term, prop_only: bool) -> Res<()> {
        let sort = self.sort_of(ty)?;
        if prop_only && !self.same_level(&sort, &Level::zero())? {
            let (want, got) = (Term::new(Node::Sort(Level::zero())), Term::new(Node::Sort(sort)));
            return Err(self.reject("not-a-proposition", Some(want), Some(got)));
        }
        Ok(())
    }

    /// Requires `t` to be a type and returns its universe.
    fn sort_of(&mut self, t: &Term) -> Res<Level> {
        let ty = self.infer(t)?;
        let ty = self.whnf(&ty)?;
        if let Node::Sort(s) = ty.node() {
            return Ok(s.clone());
        }
        if self.solver.is_some() {
            // Its type may still be unknown. Being a type says something about it.
            if let Some(level) = self.universe(&ty)? {
                return Ok(level);
            }
        }
        Err(self.reject("not-a-type", None, Some(ty)))
    }

    fn infer(&mut self, t: &Term) -> Res<Term> {
        self.tick()?;
        match t.node() {
            // A variable has the type its binder gave it.
            Node::Var(i) => {
                let Some(pos) = self.ctx.len().checked_sub(*i as usize + 1) else {
                    return Err(self.reject("unbound-variable", None, None));
                };
                let ty = self.ctx[pos].ty.clone();
                self.shift(&ty, i + 1, 0)
            }
            // The value is part of what the body may use: `let n := 2; b` can be right
            // where `(fun n => b) 2` is not.
            Node::Let(x, ty, value, body) => {
                self.let_value(ty, value)?;
                let found = self.under_let(x, ty, value, |c| c.at("body", |c| c.infer(body)))?;
                self.let_type(x, ty, value, found)
            }
            // Each universe lives in the next one, never in itself.
            Node::Sort(l) => {
                self.check_level(l)?;
                Ok(Term::new(Node::Sort(l.clone().succ())))
            }
            Node::Const(name, ls) => {
                let Some(d) = self.env.get(name) else {
                    return Err(self.reject("unknown-name", None, None));
                };
                if d.levels.len() != ls.len() {
                    return Err(self.reject("level-count", None, None));
                }
                for l in &**ls {
                    self.check_level(l)?;
                }
                self.with_levels(&d.ty, &d.levels, ls)
            }
            Node::Free(i, _) => match self.frees.get(*i as usize) {
                Some((_, ty)) => Ok(ty.clone()),
                None => Err(self.reject("unbound-variable", None, None)),
            },
            // f : (x : A) -> B and a : A give f a : B[x := a]. For `f a b c`, the
            // type `ty` waits for all the arguments in `given`, to put them in at once.
            Node::App(..) => {
                let (head, args) = t.spine();
                let here = self.path.len();
                self.path.resize(here + args.len(), "fn".into());
                let (mut ty, mut given) = (self.infer(head)?, vec![]);
                for a in args {
                    self.path.pop();
                    if !matches!(ty.node(), Node::Pi(..)) {
                        ty = self.instantiate(&ty, &std::mem::take(&mut given), 0)?;
                        ty = self.whnf(&ty)?;
                    }
                    let Node::Pi(_, dom, cod) = ty.node() else {
                        return Err(self.reject("not-a-function", None, Some(ty)));
                    };
                    let dom = self.instantiate(dom, &given, 0)?;
                    self.at("arg", |c| c.check(a, &dom))?;
                    given.push(a.clone());
                    ty = cod.clone();
                }
                self.instantiate(&ty, &given, 0)
            }
            Node::Lam(x, dom, body) => {
                self.at("domain", |c| c.sort_of(dom))?;
                let cod = self.under(x, dom, |c| c.at("body", |c| c.infer(body)))?;
                Ok(Term::new(Node::Pi(x.clone(), dom.clone(), cod)))
            }
            // A statement "for all x, B" is a Prop whenever B is.
            Node::Pi(x, dom, cod) => {
                let u = self.at("domain", |c| c.sort_of(dom))?;
                let v = self.under(x, dom, |c| c.at("codomain", |c| c.sort_of(cod)))?;
                Ok(Term::new(Node::Sort(u.imax(v))))
            }
            Node::Num(t, _) => self.infer_number(t),
            Node::Text(_) => self.infer_text(),
            Node::Part(of, i, whole) => {
                let ty = self.at("arg", |c| c.infer(whole))?;
                self.part_type(of, *i, whole, &ty)
            }
            Node::Hole(_) => Err(self.reject("hole-without-type", None, None)),
            Node::Unknown(m, _) => self.type_of_unknown(*m),
        }
    }

    fn check(&mut self, t: &Term, expected: &Term) -> Res<()> {
        self.tick()?;
        if let Node::Hole(name) = t.node() {
            let (path, context) = self.here()?;
            self.goals.push(Goal { name: name.clone(), gap: Gap::Hole, path, context, ty: expected.clone(), skipped: None });
            return Ok(());
        }
        // Going under a `fun` with its expected type gives holes and errors in
        // the body a precise goal.
        if let Node::Lam(x, dom, body) = t.node() {
            let want = self.whnf(expected)?;
            if let Node::Pi(_, want_dom, want_cod) = want.node() {
                self.at("domain", |c| {
                    c.sort_of(dom)?;
                    if c.equal(dom, want_dom)? {
                        return Ok(());
                    }
                    Err(c.mismatch(want_dom, dom))
                })?;
                return self.under(x, dom, |c| c.at("body", |c| c.check(body, want_cod)));
            }
        }
        if let Node::Let(x, ty, value, body) = t.node() {
            self.let_value(ty, value)?;
            let want = self.shift(expected, 1, 0)?;
            return self.under_let(x, ty, value, |c| c.at("body", |c| c.check(body, &want)));
        }
        let found = self.infer(t)?;
        if self.equal(&found, expected)? {
            return Ok(());
        }
        Err(self.mismatch(expected, &found))
    }

    /// What a `let` gives a name to must have the type that is written there.
    fn let_value(&mut self, ty: &Term, value: &Term) -> Res<()> {
        self.at("domain", |c| c.sort_of(ty))?;
        self.at("value", |c| c.check(value, ty))
    }

    /// The type of `let x := value; b`, where `found` is that of b.
    fn let_type(&mut self, x: &Rc<str>, ty: &Term, value: &Term, found: Term) -> Res<Term> {
        if self.uses(&found, 0)? {
            return Ok(Term::new(Node::Let(x.clone(), ty.clone(), value.clone(), found)));
        }
        self.instantiate(&found, std::slice::from_ref(value), 0)
    }

    // ---- types of what is already checked

    /// The type of a well-typed term, found without checking it again.
    fn type_of(&mut self, t: &Term) -> Res<Term> {
        self.tick()?;
        match t.node() {
            Node::App(..) => {
                let (head, args) = t.spine();
                let (mut ty, mut given) = match head.node() {
                    Node::Unknown(m, _) => self.in_its_scope(*m, &args)?,
                    _ => (self.type_of(head)?, vec![]),
                };
                for a in args.into_iter().skip(given.len()) {
                    if !matches!(ty.node(), Node::Pi(..)) {
                        ty = self.instantiate(&ty, &std::mem::take(&mut given), 0)?;
                        ty = self.whnf(&ty)?;
                    }
                    let Node::Pi(_, _, cod) = ty.node() else {
                        return Err(self.reject("internal", None, Some(ty)));
                    };
                    given.push(a.clone());
                    ty = cod.clone();
                }
                self.instantiate(&ty, &given, 0)
            }
            Node::Lam(x, dom, body) => {
                let cod = self.under(x, dom, |c| c.type_of(body))?;
                Ok(Term::new(Node::Pi(x.clone(), dom.clone(), cod)))
            }
            Node::Pi(x, dom, cod) => {
                let u = self.universe_of(dom)?;
                let v = self.under(x, dom, |c| c.universe_of(cod))?;
                Ok(Term::new(Node::Sort(u.imax(v))))
            }
            Node::Let(x, ty, value, body) => {
                let found = self.under_let(x, ty, value, |c| c.type_of(body))?;
                self.let_type(x, ty, value, found)
            }
            Node::Part(of, i, whole) => {
                let ty = self.type_of(whole)?;
                self.part_type(of, *i, whole, &ty)
            }
            // For the rest, `infer` has nothing to check either.
            _ => self.infer(t),
        }
    }

    fn universe_of(&mut self, ty: &Term) -> Res<Level> {
        let sort = self.type_of(ty)?;
        let sort = self.whnf(&sort)?;
        match self.universe(&sort)? {
            Some(l) => Ok(l),
            None => Err(self.reject("internal", None, Some(sort))),
        }
    }

    /// Is a type a statement? None as long as a level is unknown.
    fn is_prop(&mut self, ty: &Term) -> Res<Option<bool>> {
        let level = self.universe_of(ty)?;
        let level = self.solver.as_ref().map_or(level.clone(), |s| s.fill(&level));
        if level.never_zero() {
            return Ok(Some(false));
        }
        if level.has_meta() {
            return Ok(None);
        }
        self.spending(|fuel| level.same(&Level::zero(), fuel)).map(Some)
    }

    /// If `t` is a proof: the statement that it proves.
    fn proof_type(&mut self, t: &Term) -> Res<Option<Term>> {
        self.tick()?;
        // A type or a number is never a proof, and a hole has no type of its own.
        if t.has_hole() || matches!(t.node(), Node::Sort(_) | Node::Pi(..) | Node::Num(..) | Node::Text(_)) {
            return Ok(None);
        }
        let place = self.place(t);
        if let Some((_, known)) = self.proofs.get(&place) {
            return Ok(known.clone());
        }
        let ty = self.type_of(t)?;
        // Once more is known, the answer may be another one.
        let is_prop = self.is_prop(&ty)?;
        let final_answer = !t.has_unknown() && !ty.has_unknown() && is_prop.is_some();
        let found = (is_prop == Some(true)).then_some(ty);
        if final_answer {
            self.proofs.insert(place, (t.clone(), found.clone()));
        }
        Ok(found)
    }

    /// All proofs of one statement are equal: what counts is that there is one.
    fn same_proofs(&mut self, a: &Term, b: &Term) -> Res<bool> {
        let Some(p) = self.proof_type(a)? else { return Ok(false) };
        let Some(q) = self.proof_type(b)? else { return Ok(false) };
        self.equal(&p, &q)
    }

    // ---- levels

    fn check_level(&mut self, l: &Level) -> Res<()> {
        self.pay(l)?;
        let mut code = None;
        l.atoms(&mut |s| match s {
            Shape::Param(p) if !self.levels.contains(p) => code = Some("unknown-level"),
            Shape::Meta(_) if self.solver.is_none() => code = Some("level-unknown"),
            _ => {}
        });
        code.map_or(Ok(()), |c| Err(self.reject(c, None, None)))
    }

    /// A level costs its size, and one that has grown out of hand is refused.
    fn pay(&mut self, l: &Level) -> Res<()> {
        self.steps += l.size().min(MAX_SIZE);
        if l.size() > MAX_SIZE || self.steps > self.budget { Err(Failure::Limit) } else { Ok(()) }
    }

    fn replace_level(&mut self, l: &Level, f: &impl Fn(&Shape) -> Option<Level>) -> Res<Level> {
        self.pay(l)?;
        let new = l.replace(f);
        self.pay(&new)?;
        Ok(new)
    }

    fn same_level(&mut self, a: &Level, b: &Level) -> Res<bool> {
        let (mut a, mut b) = (a.clone(), b.clone());
        if let Some(s) = &mut self.solver {
            (a, b) = (s.fill(&a), s.fill(&b));
            if s.spent() {
                return Err(Failure::Limit);
            }
            if a.has_meta() || b.has_meta() {
                s.equate(&a, &b);
                return Ok(true);
            }
        }
        self.spending(|fuel| a.same(&b, fuel))
    }

    /// Lets level arithmetic draw on the same budget.
    fn spending(&mut self, f: impl FnOnce(&mut u64) -> Result<bool, level::Spent>) -> Res<bool> {
        let mut fuel = self.budget.saturating_sub(self.steps);
        let r = f(&mut fuel);
        self.steps = self.budget - fuel.min(self.budget);
        r.map_err(|_| Failure::Limit)
    }

    fn with_levels(&mut self, t: &Term, names: &[Rc<str>], levels: &[Level]) -> Res<Term> {
        self.replace_levels(t, &|s| match s {
            Shape::Param(p) => names.iter().position(|n| n == p).map(|i| levels[i].clone()),
            _ => None,
        })
    }

    fn replace_levels(&mut self, t: &Term, f: &impl Fn(&Shape) -> Option<Level>) -> Res<Term> {
        if !t.0.poly {
            return Ok(t.clone());
        }
        self.tick()?;
        match t.node() {
            Node::Sort(l) => Ok(Term::new(Node::Sort(self.replace_level(l, f)?))),
            Node::Const(c, ls) => {
                let ls: Res<Vec<Level>> = ls.iter().map(|l| self.replace_level(l, f)).collect();
                Ok(Term::new(Node::Const(c.clone(), ls?.into())))
            }
            _ => t.map(|part, _| self.replace_levels(part, f)),
        }
    }

    // ---- substitution

    /// Adds `by` to the variables that are free above `cutoff`.
    fn shift(&mut self, t: &Term, by: u32, cutoff: u32) -> Res<Term> {
        if by == 0 || t.loose() <= cutoff {
            return Ok(t.clone());
        }
        self.tick()?;
        match t.node() {
            Node::Var(i) => Ok(Term::new(Node::Var(i.checked_add(by).ok_or(Failure::Limit)?))),
            _ => t.map(|part, under| self.shift(part, by, cutoff + under)),
        }
    }

    /// Puts `args` in for the variables from `depth` on, and closes the gap. The
    /// last one is for `depth` itself, which belongs to the nearest binder.
    fn instantiate(&mut self, t: &Term, args: &[Term], depth: u32) -> Res<Term> {
        if t.loose() <= depth || args.is_empty() {
            return Ok(t.clone());
        }
        self.tick()?;
        match t.node() {
            // i is not below `depth`, or `t` would have ended above.
            Node::Var(i) => match args.iter().rev().nth((i - depth) as usize) {
                Some(arg) => self.shift(arg, depth, 0),
                None => Ok(Term::new(Node::Var(i - args.len() as u32))),
            },
            _ => t.map(|part, under| self.instantiate(part, args, depth + under)),
        }
    }

    // ---- computation

    /// What `let` made variable i a name for.
    fn value_of(&mut self, i: u32) -> Res<Option<Term>> {
        let local = self.ctx.len().checked_sub(i as usize + 1).map(|pos| &self.ctx[pos]);
        let Some(value) = local.and_then(|x| x.value.clone()) else { return Ok(None) };
        self.shift(&value, i + 1, 0).map(Some)
    }

    /// Applies functions at the head until none is left: (fun x => b) a ~> b[x := a].
    /// Names that `let` made are replaced there by what they stand for.
    fn beta(&mut self, t: &Term) -> Res<Term> {
        self.beta_with(t, true)
    }

    /// The same, but `let` stays as it is if `lets` says no. Then this needs no context.
    fn beta_with(&mut self, t: &Term, lets: bool) -> Res<Term> {
        let mut head = t.clone();
        let mut args = vec![];
        loop {
            self.tick()?;
            let next = match head.node() {
                Node::App(f, a) => {
                    args.push(a.clone());
                    f.clone()
                }
                Node::Lam(..) | Node::Let(..) => {
                    // All at once, so that each value is written down only once.
                    let (mut body, mut given) = (&head, vec![]);
                    loop {
                        match body.node() {
                            Node::Lam(_, _, b) if !args.is_empty() => {
                                given.extend(args.pop());
                                body = b;
                            }
                            Node::Let(_, _, value, b) if lets => {
                                given.push(self.instantiate(value, &given, 0)?);
                                body = b;
                            }
                            _ => break,
                        }
                    }
                    if given.is_empty() {
                        break;
                    }
                    self.instantiate(body, &given, 0)?
                }
                Node::Var(i) if lets => match self.value_of(*i)? {
                    Some(value) => value,
                    None => break,
                },
                Node::Unknown(m, _) => match self.solver.as_ref().and_then(|s| s.answer(*m)) {
                    Some(t) => t.clone(),
                    None => break,
                },
                _ => break,
            };
            head = next;
        }
        while let Some(a) = args.pop() {
            self.tick()?;
            head = Term::app(head, a);
        }
        Ok(head)
    }

    /// Computes without opening definitions, until no function, recursor or
    /// part at the head can go on.
    fn core(&mut self, t: &Term) -> Res<Term> {
        let mut t = self.beta(t)?;
        while let Some(next) = self.iota(&t)? {
            t = self.beta(&next)?;
        }
        Ok(t)
    }

    /// If a definition is at the head: its age, and the term with it opened.
    fn unfold(&mut self, t: &Term) -> Res<Option<(usize, Term)>> {
        self.tick()?;
        Ok(match t.node() {
            Node::Const(name, ls) => match self.env.get(name) {
                Some(Decl { value: Some(v), order, levels, .. }) => {
                    Some((*order, self.with_levels(v, levels, ls)?))
                }
                _ => None,
            },
            Node::App(f, a) => self.unfold(f)?.map(|(o, f)| (o, Term::app(f, a.clone()))),
            _ => None,
        })
    }

    /// Computes until the outermost shape is visible.
    fn whnf(&mut self, t: &Term) -> Res<Term> {
        let key = self.place(t);
        if let Some((_, done)) = self.seen.get(&key) {
            return Ok(done.clone());
        }
        let mut done = self.core(t)?;
        loop {
            done = if let Some(n) = self.fast(&done)? {
                n
            } else if let Some((_, next)) = self.unfold(&done)? {
                self.core(&next)?
            } else {
                break;
            };
        }
        // A name may stand for something that is still unknown.
        if !t.has_unknown() && !done.has_unknown() {
            self.seen.insert(key, (t.clone(), done.clone()));
        }
        Ok(done)
    }

    /// Do two well-typed terms of one type compute to the same thing?
    fn equal(&mut self, a: &Term, b: &Term) -> Res<bool> {
        if self.solver.is_some() { self.equal_so_far(a, b) } else { self.compare(a, b) }
    }

    fn compare(&mut self, a: &Term, b: &Term) -> Res<bool> {
        self.tick()?;
        if Rc::ptr_eq(&a.0, &b.0) || matches!((a.node(), b.node()), (Node::Var(i), Node::Var(j)) if i == j) {
            return Ok(true);
        }
        if self.answered(a, b, false)? {
            return Ok(true);
        }
        let before = self.mark();
        if self.same_proofs(a, b)? {
            return Ok(true);
        }
        self.undo(before);
        let mut a = self.core(a)?;
        let mut b = self.core(b)?;
        loop {
            if self.answered(&a, &b, true)? {
                return Ok(true);
            }
            // Try before unfolding: `f x = f x` needs no look inside f.
            let before = self.mark();
            if self.same_shape(&a, &b)? {
                return Ok(true);
            }
            self.undo(before);
            if let Some(n) = self.fast(&a)? {
                a = n;
                continue;
            }
            if let Some(n) = self.fast(&b)? {
                b = n;
                continue;
            }
            // Open the newer definition first, since it may lead to the older.
            match (self.unfold(&a)?, self.unfold(&b)?) {
                (Some((i, _)), Some((j, nb))) if i < j => b = self.core(&nb)?,
                (Some((_, na)), _) => a = self.core(&na)?,
                (None, Some((_, nb))) => b = self.core(&nb)?,
                (None, None) if self.waits(&a)? || self.waits(&b)? => {
                    return self.wait(&a, &b).map(|_| true);
                }
                (None, None) if self.texts_differ(&a, &b) => return Ok(false),
                (None, None) => match (self.open_text(&a)?, self.open_text(&b)?) {
                    (None, None) => return self.same_records(&a, &b),
                    (long_a, long_b) => {
                        a = self.core(&long_a.unwrap_or(a))?;
                        b = self.core(&long_b.unwrap_or(b))?;
                    }
                },
            }
        }
    }

    /// Does it take a hole to compute this further? Then nothing is known yet.
    fn waits(&mut self, t: &Term) -> Res<bool> {
        if !t.has_hole() && !t.has_unknown() {
            return Ok(false);
        }
        self.tick()?;
        let (head, args) = t.spine();
        let on = match head.node() {
            Node::Hole(_) | Node::Unknown(..) => return Ok(true),
            Node::Part(_, _, whole) => whole,
            Node::Const(c, _) => {
                let major = self.env.get(c).and_then(|d| d.recursor.as_ref()).map(|r| r.major);
                let Some(on) = major.and_then(|i| args.get(i)) else { return Ok(false) };
                *on
            }
            _ => return Ok(false),
        };
        let on = self.whnf(on)?;
        self.waits(&on)
    }

    fn same_shape(&mut self, a: &Term, b: &Term) -> Res<bool> {
        self.tick()?;
        Ok(match (a.node(), b.node()) {
            // Unknown yet. This can't admit anything: see `Env::add`.
            (Node::Hole(_), _) | (_, Node::Hole(_)) => true,
            (Node::Var(i), Node::Var(j)) => i == j,
            (Node::Unknown(i, _), Node::Unknown(j, _)) => i == j,
            (Node::Num(t, m), Node::Num(u, n)) => t == u && m == n,
            (Node::Num(t, n), _) => self.number_is(t, n, b)?,
            (_, Node::Num(t, n)) => self.number_is(t, n, a)?,
            (Node::Text(s), Node::Text(t)) => s == t,
            (Node::Free(i, _), Node::Free(j, _)) => i == j,
            (Node::Sort(i), Node::Sort(j)) => self.same_level(i, j)?,
            (Node::Const(x, is), Node::Const(y, js)) => {
                if x != y || is.len() != js.len() {
                    return Ok(false);
                }
                for (i, j) in is.iter().zip(&**js) {
                    if !self.same_level(i, j)? {
                        return Ok(false);
                    }
                }
                true
            }
            (Node::App(f, x), Node::App(g, y)) => self.same_shape(f, g)? && self.equal(x, y)?,
            (Node::Part(t, i, x), Node::Part(u, j, y)) => t == u && i == j && self.equal(x, y)?,
            (Node::Lam(n, d, x), Node::Lam(_, e, y)) | (Node::Pi(n, d, x), Node::Pi(_, e, y)) => {
                self.equal(d, e)? && self.under(n, d, |c| c.equal(x, y))?
            }
            // f and fun x => f x are the same function.
            (Node::Lam(x, dom, body), _) => {
                let applied = Term::app(self.shift(b, 1, 0)?, Term::new(Node::Var(0)));
                self.under(x, dom, |c| c.equal(body, &applied))?
            }
            (_, Node::Lam(..)) => self.same_shape(b, a)?,
            _ => false,
        })
    }
}
