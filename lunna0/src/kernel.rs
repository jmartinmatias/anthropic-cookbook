//! The trusted core. If this file is right, nothing false gets admitted
//! (beyond what the axioms already say). It knows nothing about files, agents
//! or logs, and `Env::add` is the only way into the environment.
//!
//! The logic is a subset of Lean's: dependent functions, definitions, an
//! impredicative `Prop`, and universes `Type 0 : Type 1 : ...`.
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

// ---------------------------------------------------------------- terms

/// Variables are de Bruijn indices: `Var(0)` is the nearest binder. The names
/// kept in binders are only for printing.
pub enum Node {
    Var(u32),
    Sort(u32), // 0 is Prop, n + 1 is Type n
    Const(Rc<str>),
    App(Term, Term),
    Lam(Rc<str>, Term, Term),
    Pi(Rc<str>, Term, Term),
    Hole(Rc<str>),
}

/// `loose` bounds the free variables: all are below it. Closed terms have 0,
/// so substitution can skip them.
#[derive(Clone)]
pub struct Term(Rc<(Node, u32)>);

impl Term {
    pub fn new(node: Node) -> Term {
        let loose = match &node {
            Node::Var(i) => i + 1,
            Node::Sort(_) | Node::Const(_) | Node::Hole(_) => 0,
            Node::App(f, a) => f.loose().max(a.loose()),
            Node::Lam(_, d, b) | Node::Pi(_, d, b) => d.loose().max(b.loose().saturating_sub(1)),
        };
        Term(Rc::new((node, loose)))
    }
    pub fn node(&self) -> &Node {
        &self.0.0
    }
    pub fn loose(&self) -> u32 {
        self.0.1
    }
    fn app(f: Term, a: Term) -> Term {
        Term::new(Node::App(f, a))
    }

    fn visit(&self, f: &mut impl FnMut(&Node)) {
        f(self.node());
        match self.node() {
            Node::App(a, b) | Node::Lam(_, a, b) | Node::Pi(_, a, b) => {
                a.visit(f);
                b.visit(f);
            }
            _ => {}
        }
    }
    fn has_hole(&self) -> bool {
        let mut found = false;
        self.visit(&mut |n| found |= matches!(n, Node::Hole(_)));
        found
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
}

pub struct Decl {
    pub kind: Kind,
    pub ty: Term,
    value: Option<Term>,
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
    pub fn get(&self, name: &str) -> Option<&Decl> {
        self.decls.get(name)
    }

    /// Checks a declaration and admits it. Returns the steps used.
    pub fn add(
        &mut self,
        name: &str,
        kind: Kind,
        ty: &Term,
        value: Option<&Term>,
        budget: u64,
    ) -> Result<u64, Failure> {
        let mut c = Checker::new(self, budget);
        if self.decls.contains_key(name) {
            return Err(c.reject("name-taken", None, None));
        }
        let needs_value = matches!(kind, Kind::Def | Kind::Theorem);
        if needs_value != value.is_some() {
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

        let mut assumptions = BTreeSet::new();
        let mut collect = |n: &Node| {
            if let Node::Const(k) = n {
                assumptions.extend(self.decls[k].assumptions.iter().cloned());
            }
        };
        ty.visit(&mut collect);
        if let Some(v) = value {
            v.visit(&mut collect);
        }
        if !needs_value {
            assumptions.insert(name.into());
        }
        let decl = Decl {
            kind,
            ty: ty.clone(),
            value: value.filter(|_| kind == Kind::Def).cloned(),
            order: self.count,
            assumptions,
        };
        self.decls.insert(name.into(), decl);
        self.count += 1;
        Ok(steps)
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
            if let Node::Const(k) = n {
                found |= self.get(k).is_some_and(|d| d.assumptions.iter().any(attested));
            }
        });
        found
    }

    /// Checks that `ty` is a statement, without admitting anything.
    pub fn check_statement(&self, ty: &Term, prop_only: bool, budget: u64) -> Result<u64, Failure> {
        let mut c = Checker::new(self, budget);
        c.at("type", |c| c.statement(ty, prop_only))?;
        if c.goals.is_empty() { Ok(c.steps) } else { Err(Failure::Incomplete(c.goals)) }
    }

    /// Checks that `ty` is a type and means the same as `wanted`.
    pub fn check_same(&self, ty: &Term, wanted: &Term, budget: u64) -> Result<(), Failure> {
        let mut c = Checker::new(self, budget);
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

struct Checker<'e> {
    env: &'e Env,
    ctx: Context,
    path: Path,
    goals: Vec<Goal>,
    steps: u64,
    budget: u64,
}

type Res<T> = Result<T, Failure>;

impl<'e> Checker<'e> {
    fn new(env: &'e Env, budget: u64) -> Self {
        Checker { env, ctx: vec![], path: vec![], goals: vec![], steps: 0, budget }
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
        }))
    }

    fn at<T>(&mut self, step: &'static str, f: impl FnOnce(&mut Self) -> Res<T>) -> Res<T> {
        self.path.push(step);
        let r = f(self)?;
        self.path.pop();
        Ok(r)
    }

    fn under<T>(&mut self, name: &Rc<str>, ty: &Term, f: impl FnOnce(&mut Self) -> Res<T>) -> Res<T> {
        self.ctx.push((name.clone(), ty.clone()));
        let r = f(self)?;
        self.ctx.pop();
        Ok(r)
    }

    // ---- typing rules

    fn statement(&mut self, ty: &Term, prop_only: bool) -> Res<()> {
        let sort = self.sort_of(ty)?;
        if prop_only && sort != 0 {
            let (want, got) = (Term::new(Node::Sort(0)), Term::new(Node::Sort(sort)));
            return Err(self.reject("not-a-proposition", Some(want), Some(got)));
        }
        Ok(())
    }

    /// Requires `t` to be a type and returns its universe.
    fn sort_of(&mut self, t: &Term) -> Res<u32> {
        let ty = self.infer(t)?;
        let ty = self.whnf(&ty)?;
        match ty.node() {
            Node::Sort(s) => Ok(*s),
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
            Node::Sort(s) => match s.checked_add(1) {
                Some(n) => Ok(Term::new(Node::Sort(n))),
                None => Err(Failure::Limit),
            },
            Node::Const(name) => match self.env.get(name) {
                Some(d) => Ok(d.ty.clone()),
                None => Err(self.reject("unknown-name", None, None)),
            },
            // f : (x : A) -> B and a : A give f a : B[x := a].
            Node::App(f, a) => {
                let fty = self.at("fn", |c| c.infer(f))?;
                let fty = self.whnf(&fty)?;
                let Node::Pi(_, dom, cod) = fty.node() else {
                    return Err(self.reject("not-a-function", None, Some(fty)));
                };
                self.at("arg", |c| c.check(a, dom))?;
                self.instantiate(cod, a, 0)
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
                Ok(Term::new(Node::Sort(if v == 0 { 0 } else { u.max(v) })))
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
                    Err(c.reject("type-mismatch", Some(want_dom.clone()), Some(dom.clone())))
                })?;
                return self.under(x, dom, |c| c.at("body", |c| c.check(body, want_cod)));
            }
        }
        let found = self.infer(t)?;
        if self.equal(&found, expected)? {
            return Ok(());
        }
        Err(self.reject("type-mismatch", Some(expected.clone()), Some(found)))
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
            _ => return Ok(t.clone()),
        }))
    }

    /// Replaces variable `depth` by `arg` and closes the gap.
    fn instantiate(&mut self, t: &Term, arg: &Term, depth: u32) -> Res<Term> {
        if t.loose() <= depth {
            return Ok(t.clone());
        }
        self.tick()?;
        Ok(Term::new(match t.node() {
            Node::Var(i) if *i == depth => return self.shift(arg, depth, 0),
            Node::Var(i) => Node::Var(i - 1), // i > depth, since loose > depth
            Node::App(f, a) => {
                Node::App(self.instantiate(f, arg, depth)?, self.instantiate(a, arg, depth)?)
            }
            Node::Lam(x, d, b) => Node::Lam(
                x.clone(),
                self.instantiate(d, arg, depth)?,
                self.instantiate(b, arg, depth + 1)?,
            ),
            Node::Pi(x, d, b) => Node::Pi(
                x.clone(),
                self.instantiate(d, arg, depth)?,
                self.instantiate(b, arg, depth + 1)?,
            ),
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
                Node::Lam(_, _, body) if !args.is_empty() => {
                    let a = args.pop().unwrap();
                    self.instantiate(body, &a, 0)?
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

    /// If a definition is at the head: its age, and the term with it opened.
    fn unfold(&mut self, t: &Term) -> Res<Option<(usize, Term)>> {
        self.tick()?;
        Ok(match t.node() {
            Node::Const(name) => self
                .env
                .get(name)
                .and_then(|d| Some((d.order, d.value.clone()?))),
            Node::App(f, a) => self.unfold(f)?.map(|(o, f)| (o, Term::app(f, a.clone()))),
            _ => None,
        })
    }

    /// Computes until the outermost shape is visible.
    fn whnf(&mut self, t: &Term) -> Res<Term> {
        let mut t = self.beta(t)?;
        while let Some((_, next)) = self.unfold(&t)? {
            t = self.beta(&next)?;
        }
        Ok(t)
    }

    /// Do two well-typed terms of one type compute to the same thing?
    fn equal(&mut self, a: &Term, b: &Term) -> Res<bool> {
        self.tick()?;
        if Rc::ptr_eq(&a.0, &b.0) {
            return Ok(true);
        }
        let mut a = self.beta(a)?;
        let mut b = self.beta(b)?;
        loop {
            // Try before unfolding: `f x = f x` needs no look inside f.
            if self.same_shape(&a, &b)? {
                return Ok(true);
            }
            // Open the newer definition first, since it may lead to the older.
            match (self.unfold(&a)?, self.unfold(&b)?) {
                (Some((i, _)), Some((j, nb))) if i < j => b = self.beta(&nb)?,
                (Some((_, na)), _) => a = self.beta(&na)?,
                (None, Some((_, nb))) => b = self.beta(&nb)?,
                (None, None) => return Ok(false),
            }
        }
    }

    fn same_shape(&mut self, a: &Term, b: &Term) -> Res<bool> {
        self.tick()?;
        Ok(match (a.node(), b.node()) {
            // Unknown yet. This can't admit anything: see `Env::add`.
            (Node::Hole(_), _) | (_, Node::Hole(_)) => true,
            (Node::Var(i), Node::Var(j)) => i == j,
            (Node::Sort(i), Node::Sort(j)) => i == j,
            (Node::Const(x), Node::Const(y)) => x == y,
            (Node::App(f, x), Node::App(g, y)) => self.same_shape(f, g)? && self.equal(x, y)?,
            (Node::Lam(_, d, x), Node::Lam(_, e, y)) | (Node::Pi(_, d, x), Node::Pi(_, e, y)) => {
                self.equal(d, e)? && self.equal(x, y)?
            }
            // f and fun x => f x are the same function.
            (Node::Lam(_, _, body), _) => {
                let applied = Term::app(self.shift(b, 1, 0)?, Term::new(Node::Var(0)));
                self.equal(body, &applied)?
            }
            (_, Node::Lam(..)) => self.same_shape(b, a)?,
            _ => false,
        })
    }
}
