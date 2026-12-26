//! Works out what the author left out: universe levels and arguments. Nothing in
//! this file is trusted. What it returns is a proposal, which `Env::add` then checks
//! like any other text, so a bad guess can only make that check fail.
//!
//! An argument that was left out is an `Unknown`, applied to all variables in scope.
//! Its answer is then a function of these, and stays right wherever the term moves.
//! Names that `let` made are among them: they too are inputs of the answer, and the
//! type of the unknown remembers what they stand for.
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
    /// The answers in the order they were found, so that a try can be undone, and the
    /// unknowns that turned up on the way.
    order: Vec<Found>,
    later: Vec<(Level, Level)>,
    stuck: Vec<Rc<Stuck>>,
    /// How many answers there were when `stuck` was last looked at.
    looked: usize,
    work: std::cell::Cell<u64>,
    pub(super) next: Unread,
}

#[derive(Clone)]
enum Found {
    Level(u32),
    Term(u32),
    New(u32),
}

#[derive(Clone)]
pub(super) struct Place {
    pub name: Rc<str>,
    pub gap: Gap,
    pub path: Path,
    pub context: Context,
    pub skipped: Option<Turn>,
}

/// An equation that waits for more answers, and where it came up.
pub(super) struct Stuck {
    a: Term,
    b: Term,
    context: Context,
    ctx_id: u64,
    path: Path,
}

/// How much was known at some point: answers, and equations of both kinds.
#[derive(Clone, Copy)]
pub(super) struct Mark {
    order: usize,
    later: usize,
    stuck: usize,
    looked: usize,
}

/// The same with the equations themselves, for a try that looks at them again.
pub(super) struct Saved(Mark, Vec<Rc<Stuck>>);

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
        Mark { order: self.order.len(), later: self.later.len(), stuck: self.stuck.len(), looked: self.looked }
    }
    pub(super) fn undo(&mut self, to: Mark) {
        for found in self.order.drain(to.order..) {
            match found {
                Found::Level(m) => drop(self.levels.remove(&m)),
                Found::Term(m) => drop(self.terms.remove(&m)),
                Found::New(m) => {
                    self.types.remove(&m);
                    self.places.remove(&m);
                }
            }
        }
        self.later.truncate(to.later);
        self.stuck.truncate(to.stuck);
        self.looked = to.looked;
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
    /// What unknown m has to be, in its own context.
    fn wanted(&self, m: u32) -> Term {
        let mut ty = &self.types[&m];
        for _ in 0..self.places[&m].context.len() {
            let (Node::Pi(_, _, rest) | Node::Let(_, _, _, rest)) = ty.node() else { break };
            ty = rest;
        }
        ty.clone()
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
        self.solve_counted(levels, ty, value, budget, None).map(|(ty, value, _)| (ty, value))
    }

    /// The same, where proofs by steps are read with the help of `author`.
    pub fn solve_steps(
        &self,
        levels: &[Rc<str>],
        ty: &Term,
        value: Option<&Term>,
        budget: u64,
        author: (&dyn Author, Unread),
    ) -> Result<(Term, Option<Term>), Failure> {
        self.solve_counted(levels, ty, value, budget, Some(author)).map(|(ty, value, _)| (ty, value))
    }

    pub(super) fn solve_counted(
        &self,
        levels: &[Rc<str>],
        ty: &Term,
        value: Option<&Term>,
        budget: u64,
        author: Option<(&dyn Author, Unread)>,
    ) -> Result<(Term, Option<Term>, u64), Failure> {
        let whole = |t: &Term| !t.has_unknown_level() && !t.has_unknown();
        if whole(ty) && value.is_none_or(whole) {
            return Ok((ty.clone(), value.cloned(), 0));
        }
        let mut c = Checker::new(self, levels, budget);
        let mut solver = Solver::default();
        if let Some((author, next)) = author {
            (c.author, solver.next) = (Some(author), next);
        }
        c.solver = Some(solver);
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
                let scripts = std::mem::take(&mut c.solver().next.scripts);
                c.run_all(&scripts)?;
                c.settle(v)
            })
        });
        Ok((ty, value.transpose()?))
    }

    pub(super) fn solver(&mut self) -> &mut Solver {
        self.solver.as_mut().unwrap()
    }

    // ---- going through the text

    /// Gives every unknown in `t` its place, and a type that is unknown as well.
    pub(super) fn prepare(&mut self, t: &Term) -> Res<()> {
        if !t.has_unknown() {
            return Ok(());
        }
        self.tick()?;
        match t.node() {
            Node::App(..) => {
                let (head, args) = t.spine();
                let here = self.path.len();
                self.path.resize(here + args.len(), "fn".into());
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
                let scope: Vec<Term> = (0..self.ctx.len() as u32).rev().map(|i| Term::new(Node::Var(i))).collect();
                let kind = close_over(&self.ctx, Node::Pi, Term::new(Node::Sort(Level::meta(m + TYPE))));
                let ty = Term::new(Node::Unknown(m + TYPE, "_".into())).apps(&scope);
                let ty = close_over(&self.ctx, Node::Pi, ty);
                let place = Place { name: name.clone(), gap: Gap::LeftOut, path, context, skipped: None };
                let s = self.solver();
                s.types.insert(m + TYPE, kind);
                s.types.insert(*m, ty);
                s.places.insert(*m, place);
                s.order.push(Found::New(*m));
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
            Node::Let(x, ty, value, body) => {
                self.at("domain", |c| c.prepare(ty))?;
                self.at("value", |c| c.prepare(value))?;
                self.under_let(x, ty, value, |c| c.at("body", |c| c.prepare(body)))
            }
            Node::Part(_, _, whole) => self.at("arg", |c| c.prepare(whole)),
            _ => Ok(()),
        }
    }

    /// Finds the type of `t`, and makes it the wanted one if there is one. This
    /// has the rules of `infer` and `check`, in an order that finds more.
    pub(super) fn fit(&mut self, t: &Term, want: Option<&Term>) -> Res<Term> {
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
                    let dom = &self.settled(dom)?;
                    self.under(x, dom, |c| c.at("body", |c| c.fit(body, Some(want_cod))))?;
                    return Ok(want.unwrap().clone());
                }
                self.at("domain", |c| c.fit_sort(dom))?;
                let dom = &self.settled(dom)?;
                let cod = self.under(x, dom, |c| c.at("body", |c| c.fit(body, None)))?;
                Term::new(Node::Pi(x.clone(), dom.clone(), cod))
            }
            Node::Pi(x, dom, cod) => {
                let u = self.at("domain", |c| c.fit_sort(dom))?;
                let dom = &self.settled(dom)?;
                let v = self.under(x, dom, |c| c.at("codomain", |c| c.fit_sort(cod)))?;
                Term::new(Node::Sort(u.imax(v)))
            }
            Node::Let(x, ty, value, body) => {
                self.at("domain", |c| c.fit_sort(ty))?;
                self.at("value", |c| c.fit(value, Some(ty)))?;
                let (ty, value) = (&self.settled(ty)?, &self.settled(value)?);
                let inside = want.map(|w| self.shift(w, 1, 0)).transpose()?;
                let found = self.under_let(x, ty, value, |c| c.at("body", |c| c.fit(body, inside.as_ref())))?;
                return if let Some(w) = want { Ok(w.clone()) } else { self.let_type(x, ty, value, found) };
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

    pub(super) fn fit_sort(&mut self, t: &Term) -> Res<Level> {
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
        let (mut ty, mut given) = match head.node() {
            Node::Unknown(m, _) => self.in_its_scope(*m, &args)?,
            _ => (self.type_of_head(head, n)?, vec![]),
        };
        let mut todo = vec![];
        for (i, a) in args.iter().enumerate().skip(given.len()) {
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
                self.path.resize(here + n - 1 - i, "fn".into());
                return Err(self.reject("not-a-function", None, Some(ty)));
            };
            todo.push((i, *a, self.instantiate(dom, &given, 0)?));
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
                self.path.resize(here + n - 1 - i, "fn".into());
                self.at("arg", |c| c.fit(a, Some(dom)))?;
                self.path.truncate(here);
            }
        }
        Ok(())
    }

    fn type_of_head(&mut self, head: &Term, args: usize) -> Res<Term> {
        let here = self.path.len();
        self.path.resize(here + args, "fn".into());
        let ty = self.fit(head, None)?;
        self.path.truncate(here);
        Ok(ty)
    }

    /// How many variables unknown m was in sight of, and so is applied to.
    fn scope_of(&self, m: u32) -> usize {
        self.solver.as_ref().and_then(|s| s.places.get(&(m & !TYPE))).map_or(0, |p| p.context.len())
    }

    /// The type of unknown m after the arguments that are its scope, and these.
    pub(super) fn in_its_scope(&mut self, m: u32, args: &[&Term]) -> Res<(Term, Vec<Term>)> {
        let (mut ty, mut given) = (self.type_of_unknown(m)?, vec![]);
        for a in args.iter().take(self.scope_of(m)) {
            let (Node::Pi(_, _, rest) | Node::Let(_, _, _, rest)) = ty.node() else { break };
            given.push((*a).clone());
            ty = rest.clone();
        }
        Ok((ty, given))
    }

    /// Which of these variables `let` made. What stands for one of them is no choice.
    fn lets_of(&self, m: u32) -> Vec<bool> {
        let place = self.solver.as_ref().and_then(|s| s.places.get(&(m & !TYPE)));
        place.map_or(vec![], |p| p.context.iter().map(|x| x.value.is_some()).collect())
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

    pub(super) fn save(&self) -> Saved {
        let s = self.solver.as_ref().unwrap();
        Saved(s.mark(), s.stuck.clone())
    }

    pub(super) fn restore(&mut self, to: &Saved) {
        self.undo(Some(to.0));
        self.solver().stuck.clone_from(&to.1);
    }

    /// How many equations wait.
    pub(super) fn waiting(&self) -> usize {
        self.solver.as_ref().map_or(0, |s| s.stuck.len())
    }

    // ---- new unknowns, and answers that a step gives

    /// Something of type `ty` that is still to be shown, both in this context.
    pub(super) fn goal(&mut self, name: &Rc<str>, context: Context, ty: &Term) -> Res<u32> {
        self.steps += (self.path.len() + context.len()) as u64;
        self.tick()?;
        let closed = close_over(&context, Node::Pi, ty.clone());
        let place = Place { name: name.clone(), gap: Gap::Open, path: self.path.clone(), context, skipped: None };
        let s = self.solver();
        s.next.blanks += 1;
        let m = s.next.blanks;
        s.types.insert(m, closed);
        s.places.insert(m, place);
        s.order.push(Found::New(m));
        Ok(m)
    }

    pub(super) fn fresh_level(&mut self) -> Level {
        let s = self.solver();
        s.next.levels += 1;
        Level::meta(s.next.levels)
    }

    pub(super) fn is_open(&self, m: u32) -> bool {
        self.solver.as_ref().is_some_and(|s| !s.terms.contains_key(&m))
    }

    pub(super) fn place_of(&mut self, m: u32) -> &mut Place {
        self.solver().places.get_mut(&m).unwrap()
    }

    /// What goal m asks for, in its own context.
    pub(super) fn wanted(&mut self, m: u32) -> Res<Term> {
        let ty = self.solver().wanted(m);
        self.settled(&ty)
    }

    /// Answers goal m with `t`, which stands in this context: that of m, or a longer one.
    pub(super) fn finish(&mut self, m: u32, t: &Term) -> Res<()> {
        let t = self.settled(t)?;
        if mentions(&t, m) {
            return Err(self.reject("goes-in-circles", None, None));
        }
        self.steps += self.ctx.len() as u64;
        let (scope, more) = self.ctx.split_at(self.scope_of(m));
        let answer = function_of(scope, close_over(more, Node::Lam, t));
        let s = self.solver();
        s.terms.insert(m, answer);
        s.order.push(Found::Term(m));
        Ok(())
    }

    /// If `a = b` is about an unknown: takes its answer from it, or lets it wait if
    /// both sides are `done`, which means that computing them won't show more.
    pub(super) fn answered(&mut self, a: &Term, b: &Term, done: bool) -> Res<bool> {
        if self.solver.is_none() || !(a.has_unknown() || b.has_unknown()) {
            return Ok(false);
        }
        let (a, b) = (self.beta_with(a, false)?, self.beta_with(b, false)?);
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
        let same = |a: Mark, b: Mark| (a.order, a.later, a.stuck) == (b.order, b.later, b.stuck);
        if self.mark().zip(before).is_none_or(|(a, b)| same(a, b)) {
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
        let (mut places, lets) = (HashMap::new(), self.lets_of(m));
        for (i, a) in args.iter().enumerate().filter(|(i, _)| lets.get(*i) != Some(&true)) {
            let a = if matches!(a.node(), Node::Var(_)) { (*a).clone() } else { self.whnf(a)? };
            let Node::Var(x) = a.node() else { return Ok(false) };
            if places.insert(*x, i as u32).is_some() {
                return Ok(false);
            }
        }
        self.name_lets(&lets, args, &mut places);
        let value = self.settled(value)?;
        if mentions(&value, m) {
            return Ok(false);
        }
        match self.over(&value, args, &places, 0)? {
            Some(body) => self.set(m, args.len(), &body),
            None => Ok(false),
        }
    }

    /// Lets an answer use the names that `let` made, where these are still names.
    fn name_lets(&self, lets: &[bool], args: &[&Term], places: &mut HashMap<u32, u32>) {
        for (i, a) in args.iter().enumerate().filter(|(i, _)| lets.get(*i) == Some(&true)) {
            if let Node::Var(x) = a.node() {
                places.entry(*x).or_insert(i as u32);
            }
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
            let lets = self.lets_of(*m);
            // A later argument stands for more than a variable of the scope.
            let mut places = HashMap::new();
            for (i, a) in args.iter().enumerate().filter(|(i, _)| lets.get(*i) != Some(&true)) {
                if let Node::Var(x) = a.node() {
                    places.insert(*x, i as u32);
                }
            }
            self.name_lets(&lets, &args, &mut places);
            let Some(body) = self.over(value, &args, &places, 0)? else { continue };
            let mut found = true;
            for (i, a) in args.iter().enumerate().filter(|(i, _)| lets.get(*i) != Some(&true)) {
                let at = (args.len() - 1 - i) as u32;
                found &= matches!(a.node(), Node::Var(_)) || !a.has_unknown() && self.uses(&body, at)?;
            }
            if (found || !sure) && self.set(*m, args.len(), &body)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Writes `t` as a function of `args`: each of them becomes a variable. None if
    /// another variable is left, unless it is a name for something that can be written
    /// so. `places` has the args that are variables already.
    pub(super) fn over(&mut self, t: &Term, args: &[&Term], places: &HashMap<u32, u32>, depth: u32) -> Res<Option<Term>> {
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
        match t.node() {
            Node::Var(i) if *i >= depth => {
                if let Some(p) = places.get(&(i - depth)) {
                    return Ok(Some(var(*p)));
                }
                let Some(value) = self.value_of(i - depth)? else { return Ok(None) };
                let value = self.shift(&value, depth, 0)?;
                self.over(&value, args, places, depth)
            }
            _ => map_if(t, |part, under| self.over(part, args, places, depth + under)),
        }
    }

    /// Takes `body`, over `count` variables, as the answer for m if the types agree.
    fn set(&mut self, m: u32, count: usize, body: &Term) -> Res<bool> {
        let Some(ty) = self.solver().types.get(&m).cloned() else { return Ok(false) };
        // Not settled, since that costs as much as all variables in scope take together.
        let inputs = (self.scope_of(m), count);
        let n = self.ctx.len();
        let answer = self.under_inputs(&ty, inputs, &mut |c, _| Ok(function_of(&c.ctx[n..], body.clone())))?;
        let Some(answer) = answer else { return Ok(false) };
        let before = self.mark();
        self.solver().terms.insert(m, answer);
        self.solver().order.push(Found::Term(m));
        let agree = self.attempt(|c| {
            c.under_inputs(&ty, inputs, &mut |c, ty| {
                let found = c.type_of(body)?;
                c.equal(&found, ty)
            })
        })?;
        let agree = agree.flatten();
        if agree == Some(false) {
            self.undo(before);
        }
        Ok(agree != Some(false))
    }

    /// Runs `f` under the first `count` inputs of a function type, with the type of the
    /// result. Those that belong to a `scope` are taken as they are written.
    fn under_inputs<T>(&mut self, ty: &Term, (scope, count): (usize, usize), f: &mut dyn FnMut(&mut Self, &Term) -> Res<T>) -> Res<Option<T>> {
        if count == 0 {
            return f(self, ty).map(Some);
        }
        self.tick()?;
        let ty = if scope > 0 || matches!(ty.node(), Node::Pi(..)) { ty.clone() } else { self.whnf(ty)? };
        let (name, ty, value, rest) = match ty.node() {
            Node::Pi(x, dom, rest) => (x, dom, None, rest),
            Node::Let(x, ty, value, rest) if scope > 0 => (x, ty, Some(value.clone()), rest),
            _ => return Ok(None),
        };
        let x = Local { name: name.clone(), ty: ty.clone(), value };
        self.under_local(x, |c| c.under_inputs(rest, (scope.saturating_sub(1), count - 1), f))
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
        self.follow()?;
        let s = self.solver();
        // What a proof by steps still has to show may say what the rest is.
        let open = |s: &Solver| s.places.iter().any(|(m, p)| p.gap != Gap::LeftOut && !s.terms.contains_key(m));
        let unfinished = open(s);
        while !unfinished && self.guess_one(&[true, false])? {
            self.follow()?;
        }
        let s = self.solver();
        s.stuck.clear();
        let missing = s.places.iter().filter(|(m, p)| !s.terms.contains_key(m) && (!unfinished || p.gap != Gap::LeftOut));
        let missing: Vec<u32> = missing.map(|(m, _)| *m).collect();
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
            let (ty, place) = (s.wanted(*m), s.places[m].clone());
            goals.push(Goal { name: place.name, gap: place.gap, path: place.path, context: place.context, ty, skipped: place.skipped });
        }
        for g in goals.iter_mut().take(SHOWN_GOALS) {
            g.ty = self.known(&g.ty);
            self.settle_context(&mut g.context);
        }
        Failure::Incomplete(goals)
    }

    /// Uses new answers for as long as they lead to more.
    pub(super) fn follow(&mut self) -> Res<()> {
        while !self.solver().stuck.is_empty() && self.solver().looked < self.solver().order.len() {
            self.look_again()?;
        }
        Ok(())
    }

    /// Takes the first guess that all waiting equations agree with, the one that it
    /// comes from included. Whether that has to be `sure` is tried in this order.
    pub(super) fn guess_one(&mut self, how: &[bool]) -> Res<bool> {
        let before = self.save();
        for sure in how {
            for k in &before.1 {
                self.steps += before.1.len() as u64;
                if self.back(k, |c| c.guess(&k.a, &k.b, *sure))? && self.attempt(Self::follow)?.is_some() {
                    return Ok(true);
                }
                self.restore(&before);
            }
        }
        Ok(false)
    }

    // ---- putting the answers in

    /// `t` with everything that is known so far.
    pub(super) fn settled(&mut self, t: &Term) -> Res<Term> {
        let t = self.put_in(t, false, &mut HashMap::new())?;
        let Some(s) = self.solver.take() else { return Ok(t) };
        let r = self.replace_levels(&t, &|l| s.get(l));
        self.solver = Some(s);
        r
    }

    pub(super) fn put_in(&mut self, t: &Term, tidy: bool, seen: &mut HashMap<*const Cell, (Term, Term)>) -> Res<Term> {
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
                    let t = self.beta_with(t, false)?;
                    self.put_in(&t, tidy, seen)?
                } else {
                    let mut all = if matches!(head.node(), Node::Unknown(..)) { head.clone() } else { self.put_in(head, tidy, seen)? };
                    for a in args {
                        all = Term::app(all, self.put_in(a, tidy, seen)?);
                    }
                    all
                }
            }
            _ => t.map(|part, _| self.put_in(part, tidy, seen))?,
        };
        seen.insert(Rc::as_ptr(&t.0), (t.clone(), done.clone()));
        Ok(done)
    }

    fn settle_context(&mut self, context: &mut Context) {
        for x in context {
            x.ty = self.known(&x.ty);
            x.value = x.value.as_ref().map(|v| self.known(v));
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
        // It may have come up in a try that was taken back.
        if !self.solver().places.contains_key(&gap) {
            return Failure::Rejected(r);
        }
        self.gaps(&[gap])
    }
}

/// `fun x y => t` for these variables, with those that `let` made among the inputs.
fn function_of(ctx: &[Local], t: Term) -> Term {
    ctx.iter().rev().fold(t, |t, x| Term::new(Node::Lam(x.name.clone(), x.ty.clone(), t)))
}

/// Is unknown m in `t`?
pub(super) fn mentions(t: &Term, m: u32) -> bool {
    let mut found = false;
    if t.has_unknown() {
        t.visit(&mut |n| found |= matches!(n, Node::Unknown(k, _) if *k == m));
    }
    found
}
