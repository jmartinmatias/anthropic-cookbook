//! Works out what the author left out: universe levels and arguments. Nothing in
//! this file is trusted. What it returns is a proposal, which `Env::add` then checks
//! like any other text, so a bad guess can only make that check fail.
//!
//! An argument that was left out is an `Unknown`, applied to all variables in scope.
//! Its answer is then a function of these, and stays right wherever the term moves.
//! `fit` goes through the text. Where a type is needed and another is found, comparing
//! them gives equations such as `?m x y = List x`, and the answer to this one is
//! `fun x y => List x` (`assign`). An equation that says too little waits in `stuck`.
//! At the end, `guess` tries answers for those that still wait, and keeps one only if all
//! the others agree. What is unknown even then is a goal for the author, so a gap is
//! never papered over.
use super::*;

/// One answer may double the next, so the search for levels has a limit of its own.
const SOLVER_WORK: u64 = 3_000_000;
/// The type of unknown m is unknown m + `TYPE`, and so is the level of that type.
const TYPE: u32 = 1 << 31;
/// Marks the level of the universe that an unknown turned out to be.
const UNIVERSE: u32 = 1 << 30;

/// What is known about the things that were left out.
#[derive(Clone, Default)]
pub(super) struct Solver {
    levels: HashMap<u32, Level>,
    terms: HashMap<u32, Term>,
    /// The type of each unknown, as a function of the variables in its scope.
    types: HashMap<u32, Term>,
    /// Where each unknown of the text stands.
    places: BTreeMap<u32, Place>,
    /// The answers in the order they were found, so that a try can be undone.
    order: Vec<Found>,
    later: Vec<(Level, Level)>,
    stuck: Vec<Rc<Stuck>>,
    /// How many answers there were when `stuck` was last looked at.
    looked: usize,
    work: std::cell::Cell<u64>,
}

#[derive(Clone)]
enum Found {
    Level(u32),
    Term(u32),
}

#[derive(Clone)]
struct Place {
    name: Rc<str>,
    path: Path,
    context: Context,
}

/// An equation that waits for more answers, and where it came up.
struct Stuck {
    a: Term,
    b: Term,
    context: Context,
    ctx_id: u64,
    path: Path,
}

pub(super) type Mark = (usize, usize, usize);

impl Solver {
    fn get(&self, atom: &Shape) -> Option<Level> {
        let Shape::Meta(m) = atom else { return None };
        if self.spent() {
            return None;
        }
        Some(self.fill(self.levels.get(m)?))
    }
    pub(super) fn fill(&self, l: &Level) -> Level {
        self.work.set(self.work.get().saturating_add(l.size()));
        l.replace(&|s| self.get(s))
    }
    pub(super) fn spent(&self) -> bool {
        self.work.get() > SOLVER_WORK
    }
    pub(super) fn answer(&self, m: u32) -> Option<&Term> {
        self.terms.get(&m)
    }
    pub(super) fn mark(&self) -> Mark {
        (self.order.len(), self.later.len(), self.stuck.len())
    }
    pub(super) fn undo(&mut self, to: Mark) {
        for found in self.order.drain(to.0..) {
            match found {
                Found::Level(m) => drop(self.levels.remove(&m)),
                Found::Term(m) => drop(self.terms.remove(&m)),
            }
        }
        self.later.truncate(to.1);
        self.stuck.truncate(to.2);
    }
    fn set(&mut self, m: u32, l: Level) {
        self.levels.insert(m, l);
        self.order.push(Found::Level(m));
    }
    /// Sets an unknown when the equation says what it is, and otherwise keeps
    /// the equation. It never fails: a wrong guess fails the strict check.
    pub(super) fn equate(&mut self, a: &Level, b: &Level) {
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
            let (before, later) = (self.levels.len(), std::mem::take(&mut self.later));
            for (a, b) in &later {
                self.equate(a, b);
            }
            if self.levels.len() == before {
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

impl Env {
    /// `t` for a reader: `(fun x => f x) a` becomes `f a`, everywhere.
    pub fn tidy(&self, t: &Term) -> Term {
        let mut c = Checker::new(self, &[], EXPLAIN_BUDGET);
        c.put_in(t, true, &mut HashMap::new()).unwrap_or(t.clone())
    }

    /// Finds the levels and arguments that the author left out. The result is a
    /// proposal: it goes through the same strict check as any other text.
    pub fn solve(
        &self,
        levels: &[Rc<str>],
        ty: &Term,
        value: Option<&Term>,
        budget: u64,
    ) -> Result<(Term, Option<Term>), Failure> {
        self.solve_counted(levels, ty, value, budget).map(|(ty, value, _)| (ty, value))
    }

    pub(super) fn solve_counted(
        &self,
        levels: &[Rc<str>],
        ty: &Term,
        value: Option<&Term>,
        budget: u64,
    ) -> Result<(Term, Option<Term>, u64), Failure> {
        let whole = |t: &Term| !t.has_unknown_level() && !t.has_unknown();
        if whole(ty) && value.is_none_or(whole) {
            return Ok((ty.clone(), value.cloned(), 0));
        }
        let mut c = Checker::new(self, levels, budget);
        c.solver = Some(Solver::default());
        let (ty, value) = c.complete(ty, value).map_err(|f| c.explained(f))?;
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
        let ty = c.replace_levels(&ty, &fill)?;
        let value = value.map(|v| c.replace_levels(&v, &fill)).transpose()?;
        Ok((ty, value, c.steps))
    }
}

impl Checker<'_> {
    /// The statement comes first and alone. What it says must not depend on the
    /// proof that somebody gives for it.
    fn complete(&mut self, ty: &Term, value: Option<&Term>) -> Res<(Term, Option<Term>)> {
        let ty = self.at("type", |c| {
            if !ty.has_unknown() {
                return c.statement(ty, false).map(|_| ty.clone());
            }
            c.prepare(ty)?;
            c.fit_sort(ty)?;
            c.settle(ty)
        })?;
        let value = value.map(|v| {
            self.at("value", |c| {
                if !v.has_unknown() {
                    return c.check(v, &ty).map(|_| v.clone());
                }
                c.prepare(v)?;
                c.fit(v, Some(&ty))?;
                c.settle(v)
            })
        });
        Ok((ty, value.transpose()?))
    }

    fn solver(&mut self) -> &mut Solver {
        self.solver.as_mut().unwrap()
    }

    // ---- going through the text

    /// Gives every unknown in `t` its place, and a type that is unknown as well.
    fn prepare(&mut self, t: &Term) -> Res<()> {
        if !t.has_unknown() {
            return Ok(());
        }
        self.tick()?;
        match t.node() {
            Node::App(..) => {
                let (head, args) = t.spine();
                let here = self.path.len();
                self.path.resize(here + args.len(), "fn");
                self.prepare(head)?;
                for a in args {
                    self.path.pop();
                    self.at("arg", |c| c.prepare(a))?;
                }
                Ok(())
            }
            Node::Unknown(m, name) => {
                // The place is that of the whole application to the scope.
                let (mut path, context) = self.here()?;
                path.truncate(path.len() - context.len());
                let over = |end: Term, ctx: &Context| {
                    ctx.iter().rev().fold(end, |t, (x, ty)| Term::new(Node::Pi(x.clone(), ty.clone(), t)))
                };
                let scope: Vec<Term> = (0..self.ctx.len() as u32).rev().map(|i| Term::new(Node::Var(i))).collect();
                let kind = over(Term::new(Node::Sort(Level::meta(m + TYPE))), &self.ctx);
                let ty = over(Term::new(Node::Unknown(m + TYPE, "_".into())).apps(&scope), &self.ctx);
                let place = Place { name: name.clone(), path, context };
                let s = self.solver();
                s.types.insert(m + TYPE, kind);
                s.types.insert(*m, ty);
                s.places.insert(*m, place);
                Ok(())
            }
            Node::Lam(x, dom, body) => {
                self.at("domain", |c| c.prepare(dom))?;
                self.under(x, dom, |c| c.at("body", |c| c.prepare(body)))
            }
            Node::Pi(x, dom, cod) => {
                self.at("domain", |c| c.prepare(dom))?;
                self.under(x, dom, |c| c.at("codomain", |c| c.prepare(cod)))
            }
            Node::Part(_, _, whole) => self.at("arg", |c| c.prepare(whole)),
            _ => Ok(()),
        }
    }

    /// Finds the type of `t`, and makes it the wanted one if there is one. This
    /// has the rules of `infer` and `check`, in an order that finds more.
    fn fit(&mut self, t: &Term, want: Option<&Term>) -> Res<Term> {
        if !t.has_unknown() {
            return match want {
                Some(w) => self.check(t, w).map(|_| w.clone()),
                None => self.infer(t),
            };
        }
        self.tick()?;
        let found = match t.node() {
            Node::App(..) | Node::Unknown(..) => return self.fit_application(t, want),
            Node::Lam(x, dom, body) => {
                let shape = want.map(|w| self.whnf(w)).transpose()?;
                if let Some(Node::Pi(_, want_dom, want_cod)) = shape.as_ref().map(Term::node) {
                    self.at("domain", |c| {
                        c.fit_sort(dom)?;
                        if c.equal(dom, want_dom)? { Ok(()) } else { Err(c.mismatch(want_dom, dom)) }
                    })?;
                    self.under(x, dom, |c| c.at("body", |c| c.fit(body, Some(want_cod))))?;
                    return Ok(want.unwrap().clone());
                }
                self.at("domain", |c| c.fit_sort(dom))?;
                let cod = self.under(x, dom, |c| c.at("body", |c| c.fit(body, None)))?;
                Term::new(Node::Pi(x.clone(), dom.clone(), cod))
            }
            Node::Pi(x, dom, cod) => {
                let u = self.at("domain", |c| c.fit_sort(dom))?;
                let v = self.under(x, dom, |c| c.at("codomain", |c| c.fit_sort(cod)))?;
                Term::new(Node::Sort(u.imax(v)))
            }
            Node::Part(of, i, whole) => {
                let ty = self.at("arg", |c| c.fit(whole, None))?;
                self.look_again()?;
                self.part_type(of, *i, whole, &ty)?
            }
            _ => self.infer(t)?,
        };
        self.meet(&found, want)
    }

    fn meet(&mut self, found: &Term, want: Option<&Term>) -> Res<Term> {
        match want {
            Some(w) if !self.equal(found, w)? => Err(self.mismatch(w, found)),
            _ => Ok(found.clone()),
        }
    }

    fn fit_sort(&mut self, t: &Term) -> Res<Level> {
        let ty = self.fit(t, None)?;
        let ty = self.whnf(&ty)?;
        match self.universe(&ty)? {
            Some(l) => Ok(l),
            None => Err(self.reject("not-a-type", None, Some(ty))),
        }
    }

    /// The level of a universe. Where one is needed and an unknown found, that is a
    /// universe with a level that isn't known yet.
    pub(super) fn universe(&mut self, ty: &Term) -> Res<Option<Level>> {
        if let Node::Sort(l) = ty.node() {
            return Ok(Some(l.clone()));
        }
        let (Some(_), Node::Unknown(m, _)) = (&self.solver, ty.spine().0.node()) else { return Ok(None) };
        let level = Level::meta(m | UNIVERSE);
        let found = self.equal(ty, &Term::new(Node::Sort(level.clone())))?;
        Ok(found.then_some(level))
    }

    /// For `f a b`, what is wanted of the result is looked at before a and b, and a
    /// function whose variables have no types comes last: the rest says what they are.
    fn fit_application(&mut self, t: &Term, want: Option<&Term>) -> Res<Term> {
        let (head, args) = t.spine();
        let (here, n) = (self.path.len(), args.len());
        // An unknown is applied to its scope, which needs no check.
        let scope = if matches!(head.node(), Node::Unknown(..)) { self.ctx.len().min(n) } else { 0 };
        let (mut ty, mut given, mut todo) = (self.type_of_head(head, n)?, vec![], vec![]);
        for (i, a) in args.iter().enumerate() {
            if !matches!(ty.node(), Node::Pi(..)) {
                ty = self.instantiate(&ty, &std::mem::take(&mut given), 0)?;
                self.look_again()?;
                ty = self.whnf(&ty)?;
                // In `id f x`, only f says that the result is a function.
                if matches!(ty.spine().0.node(), Node::Unknown(..)) {
                    self.fit_arguments(std::mem::take(&mut todo), n)?;
                    self.look_again()?;
                    ty = self.whnf(&ty)?;
                }
            }
            let Node::Pi(_, dom, cod) = ty.node() else {
                self.path.resize(here + n - 1 - i, "fn");
                return Err(self.reject("not-a-function", None, Some(ty)));
            };
            if i >= scope {
                todo.push((i, *a, self.instantiate(dom, &given, 0)?));
            }
            given.push((*a).clone());
            ty = cod.clone();
        }
        let result = self.instantiate(&ty, &given, 0)?;
        let before = self.mark();
        let met = match want {
            Some(w) => self.equal(&result, w)?,
            None => true,
        };
        if !met {
            self.undo(before);
        }
        self.fit_arguments(todo, n)?;
        if met { Ok(result) } else { self.meet(&result, want) }
    }

    /// Each argument out of n: which one, itself, and the type that it must have.
    fn fit_arguments(&mut self, all: Vec<(usize, &Term, Term)>, n: usize) -> Res<()> {
        let here = self.path.len();
        let last = |a: &Term| a.has_unknown() && matches!(a.node(), Node::Lam(..));
        for turn in [false, true] {
            for (i, a, dom) in all.iter().filter(|(_, a, _)| last(a) == turn) {
                if turn {
                    self.look_again()?;
                }
                self.path.resize(here + n - 1 - i, "fn");
                self.at("arg", |c| c.fit(a, Some(dom)))?;
                self.path.truncate(here);
            }
        }
        Ok(())
    }

    fn type_of_head(&mut self, head: &Term, args: usize) -> Res<Term> {
        let here = self.path.len();
        self.path.resize(here + args, "fn");
        let ty = if matches!(head.node(), Node::Unknown(..)) { self.infer(head) } else { self.fit(head, None) }?;
        self.path.truncate(here);
        Ok(ty)
    }

    pub(super) fn type_of_unknown(&mut self, m: u32) -> Res<Term> {
        match self.solver.as_ref().and_then(|s| s.types.get(&m)) {
            Some(ty) => Ok(ty.clone()),
            None => Err(self.reject("left-out", None, None)),
        }
    }

    // ---- equations

    pub(super) fn mark(&self) -> Option<Mark> {
        self.solver.as_ref().map(Solver::mark)
    }

    /// Forgets what a failed try has found.
    pub(super) fn undo(&mut self, to: Option<Mark>) {
        if let (Some(s), Some(mark)) = (&mut self.solver, to) {
            s.undo(mark);
        }
    }

    /// If `a = b` is about an unknown: takes its answer from it, or lets it wait if
    /// both sides are `done`, which means that computing them won't show more.
    pub(super) fn answered(&mut self, a: &Term, b: &Term, done: bool) -> Res<bool> {
        if self.solver.is_none() || !(a.has_unknown() || b.has_unknown()) {
            return Ok(false);
        }
        let (a, b) = (self.beta(a)?, self.beta(b)?);
        let unknown = |t: &Term| if let Node::Unknown(m, _) = t.spine().0.node() { Some(*m) } else { None };
        let (m, n) = (unknown(&a), unknown(&b));
        if m == n {
            return Ok(false);
        }
        for (m, a, b) in [(m, &a, &b), (n, &b, &a)] {
            if let Some(m) = m {
                if self.assign(m, &a.spine().1, b)? {
                    return Ok(true);
                }
            }
        }
        if done {
            self.wait(&a, &b)?;
        }
        Ok(done)
    }

    /// An equation about something whose type isn't known yet has to wait as well.
    pub(super) fn equal_so_far(&mut self, a: &Term, b: &Term) -> Res<bool> {
        let before = self.mark();
        if let Some(r) = self.attempt(|c| c.compare(a, b))? {
            return Ok(r);
        }
        self.undo(before);
        self.wait(a, b).map(|_| true)
    }

    /// What `f` sees, if that takes no answers that are still missing. Computing a
    /// term must not decide what was left out in it.
    pub(super) fn look<T>(&mut self, f: impl FnOnce(&mut Self) -> Res<T>) -> Res<Option<T>> {
        if self.solver.is_none() {
            return f(self).map(Some);
        }
        let before = self.mark();
        let seen = self.attempt(f)?;
        if self.mark() == before {
            return Ok(seen);
        }
        self.undo(before);
        Ok(None)
    }

    pub(super) fn wait(&mut self, a: &Term, b: &Term) -> Res<()> {
        if self.solver.is_some() {
            let ((path, context), ctx_id) = (self.here()?, self.ctx_id);
            self.solver().stuck.push(Rc::new(Stuck { a: a.clone(), b: b.clone(), context, ctx_id, path }));
        }
        Ok(())
    }

    /// `?m x y = value`, for different variables x and y, has one answer: `fun x y => value`.
    fn assign(&mut self, m: u32, args: &[&Term], value: &Term) -> Res<bool> {
        let mut places = HashMap::new();
        for (i, a) in args.iter().enumerate() {
            let a = self.whnf(a)?;
            let Node::Var(x) = a.node() else { return Ok(false) };
            if places.insert(*x, i as u32).is_some() {
                return Ok(false);
            }
        }
        let value = self.settled(value)?;
        if mentions(&value, m) {
            return Ok(false);
        }
        match self.over(&value, args, &places, 0)? {
            Some(body) => self.set(m, args.len(), &body),
            None => Ok(false),
        }
    }

    /// `?m a = value`, where a is no variable, has many answers. The most useful one
    /// is `fun x => value` with x for every a in it. That is what rewriting needs. It
    /// is `sure` only if there is an a in it.
    fn guess(&mut self, a: &Term, b: &Term, sure: bool) -> Res<bool> {
        let (a, b) = (self.settled(a)?, self.settled(b)?);
        for (a, value) in [(&a, &b), (&b, &a)] {
            let (head, args) = a.spine();
            let Node::Unknown(m, _) = head.node() else { continue };
            if mentions(value, *m) {
                continue;
            }
            // A later argument stands for more than a variable of the scope.
            let place = |(i, a): (usize, &&Term)| if let Node::Var(x) = a.node() { Some((*x, i as u32)) } else { None };
            let places = args.iter().enumerate().filter_map(place).collect();
            let Some(body) = self.over(value, &args, &places, 0)? else { continue };
            let mut found = true;
            for (i, a) in args.iter().rev().enumerate() {
                found &= matches!(a.node(), Node::Var(_)) || !a.has_unknown() && self.uses(&body, i as u32)?;
            }
            if (found || !sure) && self.set(*m, args.len(), &body)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Writes `t` as a function of `args`: each of them becomes a variable. None if
    /// another variable is left. `places` has the args that are variables already.
    fn over(&mut self, t: &Term, args: &[&Term], places: &HashMap<u32, u32>, depth: u32) -> Res<Option<Term>> {
        let var = |i: u32| Term::new(Node::Var(depth + args.len() as u32 - 1 - i));
        if places.len() < args.len() {
            for (i, a) in args.iter().enumerate().rev() {
                if !matches!(a.node(), Node::Var(_)) {
                    let a = self.shift(a, depth, 0)?;
                    if self.identical(t, &a)? {
                        return Ok(Some(var(i as u32)));
                    }
                }
            }
        } else if t.loose() <= depth {
            return Ok(Some(t.clone()));
        }
        self.tick()?;
        let mut both = |a: &Term, b: &Term, under: u32| -> Res<Option<(Term, Term)>> {
            let Some(a) = self.over(a, args, places, depth)? else { return Ok(None) };
            Ok(self.over(b, args, places, depth + under)?.map(|b| (a, b)))
        };
        Ok(match t.node() {
            Node::Var(i) if *i >= depth => places.get(&(i - depth)).map(|p| var(*p)),
            Node::App(f, a) => both(f, a, 0)?.map(|(f, a)| Term::app(f, a)),
            Node::Lam(x, d, b) => both(d, b, 1)?.map(|(d, b)| Term::new(Node::Lam(x.clone(), d, b))),
            Node::Pi(x, d, b) => both(d, b, 1)?.map(|(d, b)| Term::new(Node::Pi(x.clone(), d, b))),
            Node::Part(of, i, a) => {
                self.over(a, args, places, depth)?.map(|a| Term::new(Node::Part(of.clone(), *i, a)))
            }
            _ => Some(t.clone()),
        })
    }

    /// Takes `body`, over `count` variables, as the answer for m if the types agree.
    fn set(&mut self, m: u32, count: usize, body: &Term) -> Res<bool> {
        let Some(ty) = self.solver().types.get(&m).cloned() else { return Ok(false) };
        let ty = self.settled(&ty)?;
        let Some(answer) = self.enclose(&ty, count, body)? else { return Ok(false) };
        let before = self.mark();
        self.solver().terms.insert(m, answer.clone());
        self.solver().order.push(Found::Term(m));
        let agree = self.attempt(|c| {
            let found = c.type_of(&answer)?;
            c.equal(&found, &ty)
        })?;
        if agree == Some(false) {
            self.undo(before);
        }
        Ok(agree != Some(false))
    }

    /// `fun x y .. => body`, for the first `count` inputs of a function type.
    fn enclose(&mut self, ty: &Term, count: usize, body: &Term) -> Res<Option<Term>> {
        if count == 0 {
            return Ok(Some(body.clone()));
        }
        self.tick()?;
        let ty = if matches!(ty.node(), Node::Pi(..)) { ty.clone() } else { self.whnf(ty)? };
        let Node::Pi(x, dom, cod) = ty.node() else { return Ok(None) };
        let inner = self.under(x, dom, |c| c.enclose(cod, count - 1, body))?;
        Ok(inner.map(|b| Term::new(Node::Lam(x.clone(), dom.clone(), b))))
    }

    /// None if `f` finds an error. Only running out of steps ends the search.
    pub(super) fn attempt<T>(&mut self, f: impl FnOnce(&mut Self) -> Res<T>) -> Res<Option<T>> {
        let (depth, ctx_id, path) = (self.ctx.len(), self.ctx_id, self.path.len());
        match f(self) {
            Ok(r) => Ok(Some(r)),
            Err(Failure::Limit) => Err(Failure::Limit),
            Err(_) => {
                self.ctx.truncate(depth);
                self.path.truncate(path);
                self.ctx_id = ctx_id;
                Ok(None)
            }
        }
    }

    // ---- what waits

    /// Looks at the waiting equations again if there are new answers.
    fn look_again(&mut self) -> Res<()> {
        let s = self.solver();
        if s.stuck.is_empty() || s.looked == s.order.len() {
            return Ok(());
        }
        for k in std::mem::take(&mut s.stuck) {
            let ok = self.back(&k, |c| if c.equal(&k.a, &k.b)? { Ok(()) } else { Err(c.mismatch(&k.b, &k.a)) });
            ok?;
        }
        let s = self.solver();
        s.looked = s.order.len();
        Ok(())
    }

    /// Goes back to where an equation came up.
    fn back<T>(&mut self, k: &Stuck, f: impl FnOnce(&mut Self) -> Res<T>) -> Res<T> {
        let ctx = std::mem::replace(&mut self.ctx, k.context.clone());
        let path = std::mem::replace(&mut self.path, k.path.clone());
        let ctx_id = std::mem::replace(&mut self.ctx_id, k.ctx_id);
        let r = f(self);
        (self.ctx, self.path, self.ctx_id) = (ctx, path, ctx_id);
        r
    }

    /// Finds all that can be found, and puts it into `t`. What is missing after
    /// that is a goal, next to the holes that the author left on purpose.
    fn settle(&mut self, t: &Term) -> Res<Term> {
        loop {
            self.follow()?;
            if !self.guess_one()? {
                break;
            }
        }
        let known = |s: &Solver, m: &u32| s.terms.contains_key(m);
        let s = self.solver();
        s.stuck.clear();
        let missing: Vec<u32> = s.places.keys().filter(|m| !known(s, m)).copied().collect();
        if missing.is_empty() {
            return self.settled(t);
        }
        Err(self.gaps(&missing))
    }

    /// What has to be written instead of these unknowns, and of the holes so far.
    fn gaps(&mut self, missing: &[u32]) -> Failure {
        let mut goals = std::mem::take(&mut self.goals);
        for m in missing {
            let s = self.solver();
            let (mut ty, place) = (s.types[m].clone(), s.places[m].clone());
            for _ in 0..place.context.len() {
                let Node::Pi(_, _, cod) = ty.node() else { break };
                ty = cod.clone();
            }
            goals.push(Goal { name: place.name, left_out: true, path: place.path, context: place.context, ty });
        }
        for g in &mut goals {
            g.ty = self.known(&g.ty);
            self.settle_context(&mut g.context);
        }
        Failure::Incomplete(goals)
    }

    /// Uses new answers for as long as they lead to more.
    fn follow(&mut self) -> Res<()> {
        while !self.solver().stuck.is_empty() && self.solver().looked < self.solver().order.len() {
            self.look_again()?;
        }
        Ok(())
    }

    /// Takes the first guess that all waiting equations agree with, the one that it
    /// comes from included.
    fn guess_one(&mut self) -> Res<bool> {
        let (before, all) = (self.mark(), self.solver().stuck.clone());
        for sure in [true, false] {
            for k in &all {
                self.steps += all.len() as u64;
                if self.back(k, |c| c.guess(&k.a, &k.b, sure))? && self.attempt(Self::follow)?.is_some() {
                    return Ok(true);
                }
                self.undo(before);
                self.solver().stuck = all.clone();
            }
        }
        Ok(false)
    }

    // ---- putting the answers in

    /// `t` with everything that is known so far.
    fn settled(&mut self, t: &Term) -> Res<Term> {
        let t = self.put_in(t, false, &mut HashMap::new())?;
        let Some(s) = self.solver.take() else { return Ok(t) };
        let r = self.replace_levels(&t, &|l| s.get(l));
        self.solver = Some(s);
        r
    }

    fn put_in(&mut self, t: &Term, tidy: bool, seen: &mut HashMap<*const Cell, (Term, Term)>) -> Res<Term> {
        if !tidy && !t.has_unknown() {
            return Ok(t.clone());
        }
        if let Some((_, done)) = seen.get(&Rc::as_ptr(&t.0)) {
            return Ok(done.clone());
        }
        self.tick()?;
        let done = match t.node() {
            Node::App(..) | Node::Unknown(..) => {
                let (head, args) = t.spine();
                let opens = match head.node() {
                    Node::Unknown(m, _) => self.solver.as_ref().is_some_and(|s| s.answer(*m).is_some()),
                    Node::Lam(..) => tidy,
                    _ => false,
                };
                if opens {
                    let t = self.beta(t)?;
                    self.put_in(&t, tidy, seen)?
                } else {
                    let mut all = if matches!(head.node(), Node::Unknown(..)) { head.clone() } else { self.put_in(head, tidy, seen)? };
                    for a in args {
                        all = Term::app(all, self.put_in(a, tidy, seen)?);
                    }
                    all
                }
            }
            Node::Lam(x, d, b) => Term::new(Node::Lam(x.clone(), self.put_in(d, tidy, seen)?, self.put_in(b, tidy, seen)?)),
            Node::Pi(x, d, b) => Term::new(Node::Pi(x.clone(), self.put_in(d, tidy, seen)?, self.put_in(b, tidy, seen)?)),
            Node::Part(of, i, a) => Term::new(Node::Part(of.clone(), *i, self.put_in(a, tidy, seen)?)),
            _ => t.clone(),
        };
        seen.insert(Rc::as_ptr(&t.0), (t.clone(), done.clone()));
        Ok(done)
    }

    fn settle_context(&mut self, context: &mut Context) {
        for (_, ty) in context {
            *ty = self.known(ty);
        }
    }

    /// `t` as far as it is known, for an explanation, if there are steps left.
    pub(super) fn known(&mut self, t: &Term) -> Term {
        self.settled(t).unwrap_or(t.clone())
    }

    fn explained(&mut self, f: Failure) -> Failure {
        let Failure::Rejected(mut r) = f else { return f };
        for t in [&mut r.expected, &mut r.found].into_iter().flatten() {
            *t = self.known(t);
        }
        self.settle_context(&mut r.context);
        // Not wrong, but needed before anything says what it is.
        let gap = match (r.code, r.found.as_ref().map(|t| t.spine().0.node())) {
            ("internal" | "not-a-function" | "not-a-type" | "wrong-record", Some(Node::Unknown(m, _))) => m & !TYPE,
            _ => return Failure::Rejected(r),
        };
        self.gaps(&[gap])
    }
}

/// Is unknown m in `t`?
fn mentions(t: &Term, m: u32) -> bool {
    let mut found = false;
    if t.has_unknown() {
        t.visit(&mut |n| found |= matches!(n, Node::Unknown(k, _) if *k == m));
    }
    found
}
