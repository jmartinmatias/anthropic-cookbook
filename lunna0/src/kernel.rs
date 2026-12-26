//! The trusted core. If this file is right, nothing false gets admitted
//! (beyond what the axioms already say). It knows nothing about files, agents
//! or logs, and `Env::add` is the only way into the environment.
//!
//! The logic is a subset of Lean's: dependent functions, definitions, an
//! impredicative `Prop`, universes with parameters, and data types (`data.rs`).
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

mod data;
mod level;
mod number;
mod quotient;
mod record;
pub use data::{Added, DataDecl, DataType, Rule};
pub use level::{Level, MAX_SIZE, Shape};
pub use number::Number;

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
    Hole(Rc<str>),
    /// `100`, short for that many `succ` around `zero`, and its data type.
    Num(Rc<str>, Rc<Number>),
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
    /// Has a variable that `data.rs` opened.
    has_free: bool,
}

impl Node {
    /// The declaration that this refers to.
    fn name(&self) -> Option<&Rc<str>> {
        match self {
            Node::Const(c, _) | Node::Part(c, ..) | Node::Num(c, _) => Some(c),
            _ => None,
        }
    }
}

impl Term {
    pub fn new(node: Node) -> Term {
        let loose = match &node {
            Node::Var(i) => i + 1,
            Node::Sort(_) | Node::Const(..) | Node::Hole(_) | Node::Num(..) | Node::Free(..) => 0,
            Node::App(f, a) => f.loose().max(a.loose()),
            Node::Part(_, _, a) => a.loose(),
            Node::Lam(_, d, b) | Node::Pi(_, d, b) => d.loose().max(b.loose().saturating_sub(1)),
        };
        let poly = match &node {
            Node::Sort(l) => !l.is_fixed(),
            Node::Const(_, ls) => ls.iter().any(|l| !l.is_fixed()),
            Node::App(a, b) | Node::Lam(_, a, b) | Node::Pi(_, a, b) => a.0.poly || b.0.poly,
            Node::Part(_, _, a) => a.0.poly,
            _ => false,
        };
        let has_hole = match &node {
            Node::Hole(_) => true,
            Node::App(a, b) | Node::Lam(_, a, b) | Node::Pi(_, a, b) => a.has_hole() || b.has_hole(),
            Node::Part(_, _, a) => a.has_hole(),
            _ => false,
        };
        let has_free = match &node {
            Node::Free(..) => true,
            Node::App(a, b) | Node::Lam(_, a, b) | Node::Pi(_, a, b) => a.0.has_free || b.0.has_free,
            Node::Part(_, _, a) => a.0.has_free,
            _ => false,
        };
        Term(Rc::new(Cell { node, loose, poly, has_hole, has_free }))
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
            match t.node() {
                Node::App(..) | Node::Lam(..) | Node::Pi(..) | Node::Part(..) if !seen.insert(Rc::as_ptr(&t.0)) => continue,
                Node::App(a, b) | Node::Lam(_, a, b) | Node::Pi(_, a, b) => todo.extend([a, b]),
                Node::Part(_, _, a) => todo.push(a),
                _ => {}
            }
            f(t.node());
        }
    }
    fn has_hole(&self) -> bool {
        self.0.has_hole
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
    record: Option<Rc<record::Record>>,
    order: usize,
    /// Every axiom and attested fact this rests on, at any depth.
    pub assumptions: BTreeSet<Rc<str>>,
}

pub type Context = Vec<(Rc<str>, Term)>;

/// Where in a declaration something happened, such as `["value", "body", "arg"]`.
pub type Path = Vec<&'static str>;

pub struct Reason {
    pub code: &'static str,
    pub path: Path,
    pub context: Context,
    pub expected: Option<Term>,
    pub found: Option<Term>,
    /// Where these two part ways, computed: the innermost pair that differs.
    pub inside: Option<(Term, Term)>,
}

pub struct Goal {
    pub name: Rc<str>,
    pub path: Path,
    pub context: Context,
    pub ty: Term,
}

/// The three ways to not be admitted. They call for different next moves, so
/// they are never merged: only `Rejected` says that the text is wrong.
pub enum Failure {
    Rejected(Box<Reason>),
    Incomplete(Vec<Goal>),
    Limit,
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
        if ty.has_hole() || value.is_some_and(Term::has_hole) {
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
                if let Some(k) = n.name() {
                    all.extend(self.decls[k].assumptions.iter().cloned());
                }
            });
        }
        all
    }

    /// Finds the levels that the author left out. The result is a proposal: it
    /// goes through the same strict check as any other text.
    pub fn solve(
        &self,
        levels: &[Rc<str>],
        ty: &Term,
        value: Option<&Term>,
        budget: u64,
    ) -> Result<(Term, Option<Term>), Failure> {
        self.solve_counted(levels, ty, value, budget).map(|(ty, value, _)| (ty, value))
    }

    fn solve_counted(
        &self,
        levels: &[Rc<str>],
        ty: &Term,
        value: Option<&Term>,
        budget: u64,
    ) -> Result<(Term, Option<Term>, u64), Failure> {
        if !ty.has_unknown_level() && !value.is_some_and(Term::has_unknown_level) {
            return Ok((ty.clone(), value.cloned(), 0));
        }
        let mut c = Checker::new(self, levels, budget);
        c.solver = Some(Solver::default());
        c.at("type", |c| c.statement(ty, false))?;
        if let Some(v) = value {
            c.at("value", |c| c.check(v, ty))?;
        }
        let solver = c.solver.take().unwrap().finish();
        if solver.spent() {
            return Err(Failure::Limit);
        }
        let fill = |s: &Shape| match s {
            // What nothing decides may be anything, so it becomes 0.
            Shape::Meta(_) => {
                let zero = |s: &Shape| matches!(s, Shape::Meta(_)).then(Level::zero);
                Some(solver.get(s).map_or(Level::zero(), |l| l.replace(&zero)))
            }
            _ => None,
        };
        let ty = c.replace_levels(ty, &fill)?;
        let value = value.map(|v| c.replace_levels(v, &fill)).transpose()?;
        Ok((ty, value, c.steps))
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
            if let Some(k) = n.name() {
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
        c.path.push("type");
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
            record: None,
            order: 0,
            assumptions: BTreeSet::new(),
        }
    }
}

fn distinct(names: &[Rc<str>]) -> bool {
    names.iter().collect::<HashSet<_>>().len() == names.len()
}

/// What is known about the levels that were left out.
#[derive(Default)]
struct Solver {
    found: HashMap<u32, Level>,
    /// The unknowns in the order they were found, so that a try can be undone.
    order: Vec<u32>,
    later: Vec<(Level, Level)>,
    work: std::cell::Cell<u64>,
}

/// One answer may double the next, so the search has a limit of its own.
const SOLVER_WORK: u64 = 3_000_000;

impl Solver {
    fn get(&self, atom: &Shape) -> Option<Level> {
        let Shape::Meta(m) = atom else { return None };
        if self.spent() {
            return None;
        }
        Some(self.fill(self.found.get(m)?))
    }
    fn fill(&self, l: &Level) -> Level {
        self.work.set(self.work.get().saturating_add(l.size()));
        l.replace(&|s| self.get(s))
    }
    fn spent(&self) -> bool {
        self.work.get() > SOLVER_WORK
    }
    fn mark(&self) -> (usize, usize) {
        (self.order.len(), self.later.len())
    }
    fn undo(&mut self, to: (usize, usize)) {
        for m in self.order.drain(to.0..) {
            self.found.remove(&m);
        }
        self.later.truncate(to.1);
    }
    fn set(&mut self, m: u32, l: Level) {
        self.found.insert(m, l);
        self.order.push(m);
    }
    /// Sets an unknown when the equation says what it is, and otherwise keeps
    /// the equation. It never fails: a wrong guess fails the strict check.
    fn equate(&mut self, a: &Level, b: &Level) {
        let (a, b) = (self.fill(a), self.fill(b));
        if self.spent() || a.size() > MAX_SIZE || b.size() > MAX_SIZE {
            return self.work.set(u64::MAX);
        }
        match (a.shape(), b.shape()) {
            _ if a == b => {}
            (Shape::Succ(x), Shape::Succ(y)) => self.equate(x, y),
            (Shape::Meta(m), _) if !occurs(*m, &b) => {
                self.set(*m, b);
            }
            (_, Shape::Meta(m)) if !occurs(*m, &a) => {
                self.set(*m, a);
            }
            _ => self.later.push((a, b)),
        }
    }
    fn finish(mut self) -> Solver {
        for _ in 0..self.later.len() {
            let (before, later) = (self.found.len(), std::mem::take(&mut self.later));
            for (a, b) in &later {
                self.equate(a, b);
            }
            if self.found.len() == before {
                break;
            }
        }
        self
    }
}

fn occurs(m: u32, l: &Level) -> bool {
    let mut found = false;
    l.atoms(&mut |s| found |= *s == Shape::Meta(m));
    found
}

struct Checker<'e> {
    env: &'e Env,
    /// The level parameters of the declaration.
    levels: Vec<Rc<str>>,
    /// Only while looking for levels, when nothing can be admitted.
    solver: Option<Solver>,
    /// Name and type of each `Free` variable.
    frees: Vec<(Rc<str>, Term)>,
    /// Results of `whnf` and `proof_type`, by the address of the term and the
    /// context it stands in. The term is kept, so that the address stays its own.
    seen: HashMap<Place, (Term, Term)>,
    proofs: HashMap<Place, (Term, Option<Term>)>,
    ctx: Context,
    /// A number for each context that was entered, to tell them apart.
    ctx_id: u64,
    last_ctx_id: u64,
    path: Path,
    goals: Vec<Goal>,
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
            frees: vec![],
            seen: HashMap::new(),
            proofs: HashMap::new(),
            ctx: vec![],
            ctx_id: 0,
            last_ctx_id: 0,
            path: vec![],
            goals: vec![],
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
        }))
    }

    fn mismatch(&self, expected: &Term, found: &Term) -> Failure {
        // Only an explanation, so it has its own small budget and may fail.
        let mut c = Checker::new(self.env, &self.levels, EXPLAIN_BUDGET);
        c.frees = self.frees.clone();
        c.ctx = self.ctx.clone();
        // Levels that are still unknown here are not what is wrong.
        c.solver = Some(Solver::default());
        let mut known = |t: &Term| match &self.solver {
            Some(s) => c.replace_levels(t, &|l| s.get(l)).unwrap_or(t.clone()),
            None => t.clone(),
        };
        let (expected, found) = (known(expected), known(found));
        let inside = c.difference(&expected, &found).unwrap_or(None);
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
        self.path.push(step);
        let r = f(self)?;
        self.path.pop();
        Ok(r)
    }

    fn under<T>(&mut self, name: &Rc<str>, ty: &Term, f: impl FnOnce(&mut Self) -> Res<T>) -> Res<T> {
        let outer = self.ctx_id;
        self.last_ctx_id += 1;
        self.ctx_id = self.last_ctx_id;
        self.ctx.push((name.clone(), ty.clone()));
        let r = f(self)?;
        self.ctx.pop();
        self.ctx_id = outer;
        Ok(r)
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
        match ty.node() {
            Node::Sort(s) => Ok(s.clone()),
            _ => Err(self.reject("not-a-type", None, Some(ty))),
        }
    }

    fn infer(&mut self, t: &Term) -> Res<Term> {
        self.tick()?;
        match t.node() {
            // A variable has the type its binder gave it.
            Node::Var(i) => {
                let Some(pos) = self.ctx.len().checked_sub(*i as usize + 1) else {
                    return Err(self.reject("unbound-variable", None, None));
                };
                let ty = self.ctx[pos].1.clone();
                self.shift(&ty, i + 1, 0)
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
                self.path.resize(here + args.len(), "fn");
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
            Node::Part(of, i, whole) => {
                let ty = self.at("arg", |c| c.infer(whole))?;
                self.part_type(of, *i, whole, &ty)
            }
            Node::Hole(_) => Err(self.reject("hole-without-type", None, None)),
        }
    }

    fn check(&mut self, t: &Term, expected: &Term) -> Res<()> {
        self.tick()?;
        if let Node::Hole(name) = t.node() {
            self.goals.push(Goal {
                name: name.clone(),
                path: self.path.clone(),
                context: self.ctx.clone(),
                ty: expected.clone(),
            });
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
        let found = self.infer(t)?;
        if self.equal(&found, expected)? {
            return Ok(());
        }
        Err(self.mismatch(expected, &found))
    }

    // ---- types of what is already checked

    /// The type of a well-typed term, found without checking it again.
    fn type_of(&mut self, t: &Term) -> Res<Term> {
        self.tick()?;
        match t.node() {
            Node::App(..) => {
                let (head, args) = t.spine();
                let (mut ty, mut given) = (self.type_of(head)?, vec![]);
                for a in args {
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
        match sort.node() {
            Node::Sort(l) => Ok(l.clone()),
            _ => Err(self.reject("internal", None, Some(sort))),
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
        if t.has_hole() || matches!(t.node(), Node::Sort(_) | Node::Pi(..) | Node::Num(..)) {
            return Ok(None);
        }
        let place = self.place(t);
        if let Some((_, known)) = self.proofs.get(&place) {
            return Ok(known.clone());
        }
        let ty = self.type_of(t)?;
        let found = (self.is_prop(&ty)? == Some(true)).then_some(ty);
        self.proofs.insert(place, (t.clone(), found.clone()));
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
        Ok(Term::new(match t.node() {
            Node::Sort(l) => Node::Sort(self.replace_level(l, f)?),
            Node::Const(c, ls) => {
                let ls: Res<Vec<Level>> = ls.iter().map(|l| self.replace_level(l, f)).collect();
                Node::Const(c.clone(), ls?.into())
            }
            Node::App(a, b) => Node::App(self.replace_levels(a, f)?, self.replace_levels(b, f)?),
            Node::Lam(x, a, b) => {
                Node::Lam(x.clone(), self.replace_levels(a, f)?, self.replace_levels(b, f)?)
            }
            Node::Pi(x, a, b) => {
                Node::Pi(x.clone(), self.replace_levels(a, f)?, self.replace_levels(b, f)?)
            }
            Node::Part(of, i, a) => Node::Part(of.clone(), *i, self.replace_levels(a, f)?),
            _ => return Ok(t.clone()),
        }))
    }

    // ---- substitution

    /// Adds `by` to the variables that are free above `cutoff`.
    fn shift(&mut self, t: &Term, by: u32, cutoff: u32) -> Res<Term> {
        if by == 0 || t.loose() <= cutoff {
            return Ok(t.clone());
        }
        self.tick()?;
        Ok(Term::new(match t.node() {
            Node::Var(i) => Node::Var(i.checked_add(by).ok_or(Failure::Limit)?),
            Node::App(f, a) => Node::App(self.shift(f, by, cutoff)?, self.shift(a, by, cutoff)?),
            Node::Lam(x, d, b) => {
                Node::Lam(x.clone(), self.shift(d, by, cutoff)?, self.shift(b, by, cutoff + 1)?)
            }
            Node::Pi(x, d, b) => {
                Node::Pi(x.clone(), self.shift(d, by, cutoff)?, self.shift(b, by, cutoff + 1)?)
            }
            Node::Part(of, i, a) => Node::Part(of.clone(), *i, self.shift(a, by, cutoff)?),
            _ => return Ok(t.clone()),
        }))
    }

    /// Puts `args` in for the variables from `depth` on, and closes the gap. The
    /// last one is for `depth` itself, which belongs to the nearest binder.
    fn instantiate(&mut self, t: &Term, args: &[Term], depth: u32) -> Res<Term> {
        if t.loose() <= depth || args.is_empty() {
            return Ok(t.clone());
        }
        self.tick()?;
        Ok(Term::new(match t.node() {
            // i is not below `depth`, or `t` would have ended above.
            Node::Var(i) => match args.iter().rev().nth((i - depth) as usize) {
                Some(arg) => return self.shift(arg, depth, 0),
                None => Node::Var(i - args.len() as u32),
            },
            Node::App(f, a) => {
                Node::App(self.instantiate(f, args, depth)?, self.instantiate(a, args, depth)?)
            }
            Node::Lam(x, d, b) => Node::Lam(
                x.clone(),
                self.instantiate(d, args, depth)?,
                self.instantiate(b, args, depth + 1)?,
            ),
            Node::Pi(x, d, b) => Node::Pi(
                x.clone(),
                self.instantiate(d, args, depth)?,
                self.instantiate(b, args, depth + 1)?,
            ),
            Node::Part(of, i, a) => Node::Part(of.clone(), *i, self.instantiate(a, args, depth)?),
            _ => return Ok(t.clone()),
        }))
    }

    // ---- computation

    /// Applies functions at the head until none is left: (fun x => b) a ~> b[x := a].
    fn beta(&mut self, t: &Term) -> Res<Term> {
        let mut head = t.clone();
        let mut args = vec![];
        loop {
            self.tick()?;
            let next = match head.node() {
                Node::App(f, a) => {
                    args.push(a.clone());
                    f.clone()
                }
                Node::Lam(..) if !args.is_empty() => {
                    let (mut body, mut given) = (&head, vec![]);
                    while let Node::Lam(_, _, b) = body.node() {
                        let Some(a) = args.pop() else { break };
                        given.push(a);
                        body = b;
                    }
                    self.instantiate(body, &given, 0)?
                }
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
        self.seen.insert(key, (t.clone(), done.clone()));
        Ok(done)
    }

    /// Do two well-typed terms of one type compute to the same thing?
    fn equal(&mut self, a: &Term, b: &Term) -> Res<bool> {
        self.tick()?;
        if Rc::ptr_eq(&a.0, &b.0) {
            return Ok(true);
        }
        let before = self.solver.as_ref().map(Solver::mark);
        if self.same_proofs(a, b)? {
            return Ok(true);
        }
        self.undo(before);
        let mut a = self.core(a)?;
        let mut b = self.core(b)?;
        loop {
            // Try before unfolding: `f x = f x` needs no look inside f.
            let before = self.solver.as_ref().map(Solver::mark);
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
                (None, None) => return Ok(self.waits(&a)? || self.waits(&b)? || self.same_records(&a, &b)?),
            }
        }
    }

    /// Does it take a hole to compute this further? Then nothing is known yet.
    fn waits(&mut self, t: &Term) -> Res<bool> {
        if !t.has_hole() {
            return Ok(false);
        }
        self.tick()?;
        let (head, args) = t.spine();
        let on = match head.node() {
            Node::Hole(_) => return Ok(true),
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

    /// Forgets the levels that a failed try has set.
    fn undo(&mut self, to: Option<(usize, usize)>) {
        if let (Some(s), Some(mark)) = (&mut self.solver, to) {
            s.undo(mark);
        }
    }

    fn same_shape(&mut self, a: &Term, b: &Term) -> Res<bool> {
        self.tick()?;
        Ok(match (a.node(), b.node()) {
            // Unknown yet. This can't admit anything: see `Env::add`.
            (Node::Hole(_), _) | (_, Node::Hole(_)) => true,
            (Node::Var(i), Node::Var(j)) => i == j,
            (Node::Num(t, m), Node::Num(u, n)) => t == u && m == n,
            (Node::Num(t, n), _) => self.number_is(t, n, b)?,
            (_, Node::Num(t, n)) => self.number_is(t, n, a)?,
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
