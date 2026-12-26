//! Proofs by steps. After `by` stands no term, but how to find one. Like `fill.rs`,
//! nothing here is trusted: the steps write a term, and `Env::add` judges that term
//! as if somebody had typed it.
//!
//! A goal is an unknown of `fill.rs`, with the variables that its proof may use. Each
//! step answers the first goal that is open, with a term that may hold new goals:
//!   - `take x`       the answer is `fun x => ?`;
//!   - `use t`        it is `t ? ?`, with as many goals as `t` still needs;
//!   - `split x`      it is the recursor of x's type, with a goal for each constructor;
//!   - `rewrite h`    replaces one side of the equation h by the other;
//!   - `have h : T`   shows T first, and then goes on with it;
//!   - `let x := t`   makes x a short name for t;
//!   - `auto`         searches: it tries the steps above on its own;
//!   - `| name x y`   goes to the goal of this name, and names what is new there.
use super::fill::mentions;
use super::*;

mod auto;
mod simpler;

pub struct Step {
    /// The term of this step, or a mark for its place, by number.
    pub at: u32,
    pub does: Does,
}

pub enum Does {
    Take(Vec<Rc<str>>),
    Use,
    Split,
    /// From right to left?
    Rewrite(bool),
    /// Its name, and its proof if that is given at once.
    Have(Rc<str>, Option<u32>),
    /// Its name, and its type if that is given. The term is what the name is for.
    Let(Rc<str>, Option<u32>),
    Auto(Vec<u32>),
    Case(Rc<str>, Vec<Rc<str>>),
}

/// Reads what the author wrote in a step. The names there mean something only once
/// the steps before have run.
pub trait Author {
    fn steps(&self, block: u32) -> &[Step];
    /// None if it can't be read.
    fn read(&self, words: u32, names: &[Rc<str>], next: &mut Unread) -> Option<Term>;
}

/// The unknowns so far, and what else the text brings that is no term yet.
#[derive(Clone, Default)]
pub struct Unread {
    pub blanks: u32,
    pub levels: u32,
    /// How much may still be left out.
    pub room: u32,
    /// Each unknown that stands for a proof by steps, and the number of its block.
    pub scripts: Vec<(u32, u32)>,
    /// The holes in a step, which become goals.
    pub holes: Vec<u32>,
    /// What there was to read.
    pub size: u64,
}

#[derive(Clone)]
struct Open {
    m: u32,
    name: Rc<str>,
    /// Which of its variables came in with it: the first, and how many.
    new: (usize, usize),
    /// `auto` gave up on it, so the next step isn't about it.
    aside: bool,
}

fn var(i: u32) -> Term {
    Term::new(Node::Var(i))
}

/// The number of inputs of a function type, and the head of what is at its end.
fn end(ty: &Term) -> (usize, &Term) {
    let (mut n, mut ty) = (0, ty);
    while let Node::Pi(_, _, cod) = ty.node() {
        (n, ty) = (n + 1, cod);
    }
    (n, ty.spine().0)
}

/// `name`, or if that is taken `name2`, and so on.
fn another(name: &str, taken: impl Fn(&str) -> bool) -> Rc<str> {
    let more = (2..).map(|i| format!("{name}{i}"));
    std::iter::once(name.to_string()).chain(more).find(|n| !taken(n)).unwrap().into()
}

/// Goals that others mention come last, since those may answer them.
fn in_order(c: &mut Checker, new: Vec<Open>) -> Res<Vec<Open>> {
    let mut types = vec![];
    for g in &new {
        types.push(c.wanted(g.m)?);
    }
    let (last, mut first): (Vec<Open>, Vec<Open>) = new.into_iter().partition(|g| types.iter().any(|t| mentions(t, g.m)));
    first.extend(last);
    Ok(first)
}

impl<'e> Checker<'e> {
    /// Runs every block of steps in the text.
    pub(super) fn run_all(&mut self, scripts: &[(u32, u32)]) -> Res<()> {
        for (m, block) in scripts {
            self.follow()?;
            while self.guess_one(&[true])? {}
            self.run(*m, *block)?;
        }
        Ok(())
    }

    fn run(&mut self, m: u32, block: u32) -> Res<()> {
        let Some(author) = self.author else { return Err(self.reject("internal", None, None)) };
        let place = self.place_of(m);
        (place.gap, place.name) = (Gap::Open, "main".into());
        let mut open = vec![Open { m, name: "main".into(), new: (0, 0), aside: false }];
        for step in author.steps(block) {
            self.tick()?;
            open.retain(|g| self.is_open(g.m));
            let done = self.step(&mut open, step).and_then(|_| self.follow());
            done.map_err(|f| match f {
                Failure::Rejected(mut r) => {
                    if r.open.is_empty() {
                        r.open = open.iter().map(|g| g.name.clone()).collect();
                    }
                    Failure::Rejected(r)
                }
                f => f,
            })?;
        }
        Ok(())
    }

    fn step(&mut self, open: &mut Vec<Open>, step: &Step) -> Res<()> {
        let at = Turn::Words(step.at);
        let found = match &step.does {
            Does::Case(name, _) => open.iter().position(|g| g.name == *name),
            _ => open.iter().position(|g| !g.aside),
        };
        // The steps after `auto` are for the goals that come next, if there are any.
        if found.is_none() && !open.is_empty() && !matches!(step.does, Does::Case(..)) {
            self.place_of(open[0].m).skipped.get_or_insert(at);
            return Ok(());
        }
        let Some(i) = found else {
            let path = std::mem::replace(&mut self.path, vec![at]);
            let code = if matches!(step.does, Does::Case(..)) { "no-such-goal" } else { "nothing-left" };
            let f = self.reject(code, None, None);
            self.path = path;
            return Err(f);
        };
        let g = open[i].clone();
        let new = match &step.does {
            Does::Case(_, names) => {
                let new = self.name_new(&g, names, at)?;
                open.remove(i);
                open.insert(0, new);
                return Ok(());
            }
            Does::Auto(facts) => match self.auto(&g, facts, at)? {
                None => vec![],
                Some(gap) => {
                    let place = self.place_of(g.m);
                    (place.gap, place.path) = (gap, vec![at]);
                    vec![Open { aside: true, ..g }]
                }
            },
            Does::Take(names) => vec![self.inside(g.m, at, |c, goal| c.take_inputs(&g, goal, names))?],
            Does::Use => self.inside(g.m, at, |c, goal| {
                let (t, holes, scripts) = c.read(step.at)?;
                c.give(g.m, &t, goal, holes, &scripts)
            })?,
            Does::Split => self.inside(g.m, at, |c, goal| {
                let (t, ty, new) = c.read_whole(step.at)?;
                let mut all = c.split(g.m, &t, &ty, goal)?;
                all.extend(new);
                Ok(all)
            })?,
            Does::Rewrite(back) => self.inside(g.m, at, |c, goal| {
                let (t, ty, new) = c.read_whole(step.at)?;
                let mut all = vec![c.rewrite(&g, &t, &ty, *back, goal)?];
                all.extend(new);
                Ok(all)
            })?,
            Does::Have(name, value) => self.inside(g.m, at, |c, goal| c.have(&g, step.at, name, *value, goal))?,
            Does::Let(name, ty) => self.inside(g.m, at, |c, goal| c.name(&g, step.at, name, *ty, goal))?,
        };
        open.splice(i..=i, new);
        Ok(())
    }

    // ---- where a step happens

    /// Goes to a goal, with what is wanted there.
    fn inside<T>(&mut self, m: u32, at: Turn, f: impl FnOnce(&mut Self, &Term) -> Res<T>) -> Res<T> {
        let context = self.place_of(m).context.clone();
        self.steps += context.len() as u64;
        self.last_ctx_id += 1;
        let ctx = std::mem::replace(&mut self.ctx, context);
        let path = std::mem::replace(&mut self.path, vec![at]);
        let ctx_id = std::mem::replace(&mut self.ctx_id, self.last_ctx_id);
        let r = self.wanted(m).and_then(|goal| f(self, &goal));
        (self.ctx, self.path, self.ctx_id) = (ctx, path, ctx_id);
        r
    }

    /// One more variable, until the goal is left.
    fn enter(&mut self, x: Local) {
        self.last_ctx_id += 1;
        self.ctx_id = self.last_ctx_id;
        self.ctx.push(x);
    }

    /// Runs `f`, and takes back all that it did if it fails.
    fn try_out<T>(&mut self, f: impl FnOnce(&mut Self) -> Res<T>) -> Res<T> {
        let before = self.save();
        let (depth, path, ctx_id) = (self.ctx.len(), self.path.len(), self.ctx_id);
        let r = f(self);
        if r.is_err() {
            self.ctx.truncate(depth);
            self.path.truncate(path);
            self.ctx_id = ctx_id;
            self.restore(&before);
        }
        r
    }

    /// The same, where None says that it failed.
    fn tried<T>(&mut self, f: impl FnOnce(&mut Self) -> Res<T>) -> Res<Option<T>> {
        match self.try_out(f) {
            Ok(r) => Ok(Some(r)),
            Err(Failure::Limit) => Err(Failure::Limit),
            Err(_) => Ok(None),
        }
    }

    /// Finds the answers that make `f` say yes, or changes nothing.
    fn agree(&mut self, f: impl FnOnce(&mut Self) -> Res<bool>) -> Res<bool> {
        let before = self.save();
        let same = self.tried(|c| Ok(f(c)? && c.attempt(Self::follow)?.is_some()))? == Some(true);
        if !same {
            self.restore(&before);
        }
        Ok(same)
    }

    /// Runs `f` with at most this many steps. None if they don't suffice.
    fn within<T>(&mut self, steps: u64, f: impl FnOnce(&mut Self) -> Res<T>) -> Res<Option<T>> {
        let budget = self.budget;
        self.budget = budget.min(self.steps + steps);
        let r = self.try_out(f);
        self.budget = budget;
        match r {
            Err(Failure::Limit) if self.steps <= budget => Ok(None),
            r => r.map(Some),
        }
    }

    /// The term with this number, as it reads here, with its holes and blocks of steps.
    fn read(&mut self, words: u32) -> Res<(Term, Vec<Open>, Vec<(u32, u32)>)> {
        let Some(author) = self.author else { return Err(self.reject("internal", None, None)) };
        let names: Vec<Rc<str>> = self.ctx.iter().map(|x| x.name.clone()).collect();
        let mut next = std::mem::take(&mut self.solver().next);
        next.size = names.len() as u64;
        let t = author.read(words, &names, &mut next);
        let (holes, scripts) = (std::mem::take(&mut next.holes), std::mem::take(&mut next.scripts));
        self.steps += next.size;
        self.solver().next = next;
        self.tick()?;
        let Some(t) = t else { return Err(Failure::Unreadable) };
        let path = std::mem::replace(&mut self.path, vec![Turn::Words(words)]);
        let ready = self.prepare(&t);
        self.path = path;
        ready?;
        let holes = holes.into_iter().map(|m| {
            let place = self.place_of(m);
            place.gap = Gap::Open;
            Open { m, name: place.name.clone(), new: (0, 0), aside: false }
        });
        Ok((t, holes.collect(), scripts))
    }

    /// The same for a value that a step works on: with its type, and what it needs.
    fn read_whole(&mut self, words: u32) -> Res<(Term, Term, Vec<Open>)> {
        let (t, mut new, scripts) = self.read(words)?;
        let ty = self.fit(&t, None)?;
        self.follow()?;
        self.run_all(&scripts)?;
        let (t, ty, more) = self.saturate(&t, &ty)?;
        new.extend(more);
        Ok((self.settled(&t)?, self.settled(&ty)?, in_order(self, new)?))
    }

    /// Gives `t` new goals as arguments for as long as it takes any.
    fn saturate(&mut self, t: &Term, ty: &Term) -> Res<(Term, Term, Vec<Open>)> {
        let (mut t, mut ty, mut new) = (t.clone(), self.whnf(ty)?, vec![]);
        while let Node::Pi(x, dom, cod) = ty.node() {
            let (a, g) = self.needs(x, dom)?;
            t = Term::app(t, a.clone());
            ty = self.instantiate(cod, &[a], 0)?;
            ty = self.whnf(&ty)?;
            new.push(g);
        }
        Ok((t, ty, new))
    }

    /// A new goal in this very context, and the term that stands for it.
    fn needs(&mut self, name: &Rc<str>, ty: &Term) -> Res<(Term, Open)> {
        let name: Rc<str> = if &**name == "_" { "main".into() } else { name.clone() };
        let m = self.goal(&name, self.ctx.clone(), ty)?;
        let scope: Vec<Term> = (0..self.ctx.len() as u32).rev().map(var).collect();
        Ok((self.stands_for(m, &name).apps(&scope), Open { m, name, new: (0, 0), aside: false }))
    }

    /// The question mark tells the reader that this is a goal.
    fn stands_for(&self, m: u32, name: &str) -> Term {
        Term::new(Node::Unknown(m, format!("?{name}").into()))
    }

    /// A name for a new variable.
    fn unused(&self, name: &str) -> Rc<str> {
        another(if name == "_" { "h" } else { name }, |n| self.ctx.iter().any(|x| *x.name == *n))
    }

    // ---- | name x y

    fn name_new(&mut self, g: &Open, names: &[Rc<str>], at: Turn) -> Res<Open> {
        let (first, count) = g.new;
        let place = self.place_of(g.m);
        for (x, name) in place.context[first..first + count].iter_mut().zip(names) {
            x.name = name.clone();
        }
        let mut g = Open { aside: false, ..g.clone() };
        if names.len() > count {
            g = self.inside(g.m, at, |c, goal| c.take_inputs(&g, goal, &names[count..]))?;
        }
        Ok(Open { new: (0, 0), ..g })
    }

    // ---- take x y

    /// Without names: all inputs that are in sight.
    fn take_inputs(&mut self, g: &Open, goal: &Term, names: &[Rc<str>]) -> Res<Open> {
        let (mut goal, mut taken) = (goal.clone(), 0);
        let in_sight = |goal: &Term| matches!(goal.node(), Node::Pi(..) | Node::Let(..));
        loop {
            let more = if names.is_empty() { taken == 0 || in_sight(&goal) } else { taken < names.len() };
            if !more {
                break;
            }
            let shape = if in_sight(&goal) { goal.clone() } else { self.whnf(&goal)? };
            let (x, ty, value, rest) = match shape.node() {
                Node::Pi(x, dom, rest) => (x, dom, None, rest),
                Node::Let(x, ty, value, rest) => (x, ty, Some(value.clone()), rest),
                _ => return Err(self.reject("nothing-to-take", Some(goal), None)),
            };
            let name = names.get(taken).cloned().unwrap_or_else(|| self.unused(x));
            self.enter(Local { name, ty: ty.clone(), value });
            goal = rest.clone();
            taken += 1;
        }
        let (rest, new) = self.needs(&g.name, &goal)?;
        self.finish(g.m, &rest)?;
        Ok(new)
    }

    // ---- use t

    /// Answers goal m with `t`, and new goals for the arguments that are missing. How
    /// many these are is what makes the types agree.
    fn give(&mut self, m: u32, t: &Term, goal: &Term, mut new: Vec<Open>, scripts: &[(u32, u32)]) -> Res<Vec<Open>> {
        let mut t = t.clone();
        if let Err(first) = self.try_out(|c| c.fit(&t, Some(goal)).and_then(|_| c.follow())) {
            if matches!(first, Failure::Limit) || matches!(t.node(), Node::Lam(..)) {
                return Err(first);
            }
            let ty = self.tried(|c| {
                let ty = c.fit(&t, None)?;
                c.follow().map(|_| ty)
            })?;
            let Some(ty) = ty else { return Err(first) };
            let (mut ty, mut failure) = (self.whnf(&ty)?, first);
            loop {
                let Node::Pi(x, dom, cod) = ty.node() else { return Err(failure) };
                let (a, g) = self.needs(x, dom)?;
                t = Term::app(t, a.clone());
                new.push(g);
                ty = self.instantiate(cod, &[a], 0)?;
                if self.agree(|c| c.equal(&ty, goal))? {
                    break;
                }
                ty = self.whnf(&ty)?;
                if !matches!(ty.node(), Node::Pi(..)) {
                    failure = self.mismatch(goal, &ty);
                }
            }
        }
        self.finish(m, &t)?;
        self.follow()?;
        self.run_all(scripts)?;
        in_order(self, new)
    }

    // ---- have h : T

    fn read_type(&mut self, words: u32) -> Res<(Term, Vec<Open>)> {
        self.path = vec![Turn::Words(words)];
        let (ty, new, scripts) = self.read(words)?;
        self.fit_sort(&ty)?;
        self.follow()?;
        self.run_all(&scripts)?;
        Ok((self.settled(&ty)?, new))
    }

    fn have(&mut self, g: &Open, words: u32, name: &Rc<str>, value: Option<u32>, goal: &Term) -> Res<Vec<Open>> {
        let (ty, mut new) = self.read_type(words)?;
        let (proof, first) = self.needs(name, &ty)?;
        // (fun (h : T) => ?) ?h
        let goal = self.shift(goal, 1, 0)?;
        let (rest, then) = self.under(name, &ty, |c| c.needs(&g.name, &goal))?;
        self.finish(g.m, &Term::app(Term::new(Node::Lam(name.clone(), ty.clone(), rest)), proof))?;
        match value {
            None => new.push(first),
            Some(v) => {
                let (t, holes, scripts) = self.read(v)?;
                self.path = vec![Turn::Words(v)];
                new.extend(self.give(first.m, &t, &ty, holes, &scripts)?);
            }
        }
        new.push(then);
        Ok(new)
    }

    // ---- let x := t

    fn name(&mut self, g: &Open, words: u32, name: &Rc<str>, ty: Option<u32>, goal: &Term) -> Res<Vec<Open>> {
        let (ty, mut new) = match ty {
            Some(ty) => self.read_type(ty).map(|(ty, new)| (Some(ty), new))?,
            None => (None, vec![]),
        };
        self.path = vec![Turn::Words(words)];
        let (value, more, scripts) = self.read(words)?;
        let ty = self.fit(&value, ty.as_ref())?;
        self.follow()?;
        self.run_all(&scripts)?;
        new.extend(more);
        let (ty, value, goal) = (self.settled(&ty)?, self.settled(&value)?, self.shift(goal, 1, 0)?);
        let (rest, then) = self.under_let(name, &ty, &value, |c| c.needs(&g.name, &goal))?;
        self.finish(g.m, &Term::new(Node::Let(name.clone(), ty, value, rest)))?;
        let mut new = in_order(self, new)?;
        new.push(then);
        Ok(new)
    }

    // ---- split x

    /// Answers goal m with the recursor for `t`, which is of the data type `ty`.
    fn split(&mut self, m: u32, t: &Term, ty: &Term, goal: &Term) -> Res<Vec<Open>> {
        // What an index is, such as `succ n` in `Vec A (succ n)`, is replaced where it
        // stands in the goal. If that makes no sense, only variables are.
        for all in [true, false] {
            match self.try_out(|c| c.split_so(m, t, ty, goal, all)) {
                Err(Failure::Rejected(r)) if all && r.code == "cannot-split" => {}
                r => return r,
            }
        }
        unreachable!()
    }

    fn split_so(&mut self, m: u32, t: &Term, ty: &Term, goal: &Term, all: bool) -> Res<Vec<Open>> {
        let (head, args) = ty.spine();
        let env = self.env;
        let recursor = match head.node() {
            Node::Const(name, _) if env.get(name).is_some_and(|d| d.kind == Kind::Data) => {
                let names = [format!("{name}.rec"), format!("{name}.ind")];
                names.into_iter().find_map(|n| env.get(&n).and_then(|d| Some((n, d, d.recursor.clone()?))))
            }
            _ => None,
        };
        let Some((rec, decl, r)) = recursor else { return Err(self.reject("nothing-to-split", None, Some(ty.clone()))) };
        if args.len() != r.params + r.major - r.shared {
            return Err(self.reject("nothing-to-split", None, Some(ty.clone())));
        }
        let (params, indices) = args.split_at(r.params);
        let levels: Rc<[Level]> = decl.levels.iter().map(|_| self.fresh_level()).collect();
        let mut rest = self.with_levels(&decl.ty, &decl.levels, &levels)?;
        let mut inputs = vec![];
        while let Node::Pi(x, dom, cod) = rest.node() {
            inputs.push((x.clone(), dom.clone()));
            rest = cod.clone();
        }
        // Which input a type is about, if it stands under `depth` inputs.
        let about = |depth: usize, ty: &Term| match end(ty) {
            (n, head) => match head.node() {
                Node::Var(v) => (depth + n).checked_sub(*v as usize + 1),
                _ => None,
            },
        };
        let main = about(inputs.len(), &rest);
        let mut given: Vec<Term> = params.iter().map(|a| (*a).clone()).collect();
        let (mut plan, mut new, mut motives) = (None, vec![], vec![]);
        for (i, (x, raw)) in inputs[..r.shared].iter().enumerate().skip(r.params) {
            let dom = self.instantiate(raw, &given, 0)?;
            let (count, last) = end(raw);
            let a = if matches!(last.node(), Node::Sort(_)) {
                motives.push(i);
                if Some(i) == main {
                    let (motive, p) = self.motive(&dom, params, indices, t, goal, all)?;
                    plan = Some(p);
                    motive
                } else {
                    // Types that hold each other have a motive each. For the others, the
                    // goal is `G -> G`, which nobody has to show.
                    self.constant(&dom, count, goal, false)?
                }
            } else if let Some(plan) = plan.as_ref().filter(|_| about(i, raw) == main) {
                let (mut noise, mut rest) = (vec![], raw);
                while let Node::Pi(_, dom, cod) = rest.node() {
                    let motive = about(i + noise.len(), dom).filter(|p| motives.contains(p));
                    noise.push(motive.is_some() && motive != main);
                    rest = cod;
                }
                let (minor, g) = self.case_goal(x, &dom, &noise, plan)?;
                new.push(g);
                minor
            } else {
                self.constant(&dom, count, goal, true)?
            };
            given.push(a);
        }
        let Some(plan) = plan else { return Err(self.reject("internal", None, None)) };
        let n = self.ctx.len();
        let whole = Term::new(Node::Const(rec.into(), levels)).apps(&given).apps(indices.iter().copied());
        let hyps: Vec<Term> = plan.hyps.iter().map(|p| var((n - 1 - p) as u32)).collect();
        let whole = Term::app(whole, t.clone()).apps(&hyps);
        match self.try_out(|c| c.fit(&whole, Some(goal)).and_then(|_| c.follow())) {
            Ok(()) => {}
            Err(Failure::Limit) => return Err(Failure::Limit),
            Err(_) => {
                // A recursor that makes only proofs has no level of its own for that.
                let proofs = env.get(&head_name(head)).is_some_and(|d| d.levels.len() == decl.levels.len());
                let hidden = proofs && self.tried(|c| c.is_prop(goal))? != Some(Some(true));
                let code = if hidden { "hidden-part" } else { "cannot-split" };
                return Err(self.reject(code, Some(goal.clone()), Some(ty.clone())));
            }
        }
        self.finish(m, &whole)?;
        Ok(new)
    }

    /// `fun x y => G -> G` for a type with this many inputs, or `fun x y (g : G) => g`.
    fn constant(&mut self, ty: &Term, count: usize, goal: &Term, proof: bool) -> Res<Term> {
        let ty = self.put_in(ty, true, &mut HashMap::new())?;
        let inputs = self.inputs(&ty, count)?;
        let first = self.shift(goal, count as u32, 0)?;
        let body = if proof {
            Term::new(Node::Lam("g".into(), first, var(0)))
        } else {
            let last = self.shift(goal, count as u32 + 1, 0)?;
            Term::new(Node::Pi("_".into(), first, last))
        };
        Ok(inputs.into_iter().rev().fold(body, |t, (x, dom)| Term::new(Node::Lam(x, dom, t))))
    }

    /// The first inputs of a function type.
    fn inputs(&mut self, ty: &Term, count: usize) -> Res<Vec<(Rc<str>, Term)>> {
        let (mut all, mut ty) = (vec![], ty.clone());
        for _ in 0..count {
            if !matches!(ty.node(), Node::Pi(..)) {
                ty = self.whnf(&ty)?;
            }
            let Node::Pi(x, dom, cod) = ty.node() else { return Err(self.reject("internal", None, None)) };
            all.push((x.clone(), dom.clone()));
            ty = cod.clone();
        }
        Ok(all)
    }

    /// `fun indices t => goal`, where the goal is about these instead of the given ones.
    /// Variables whose types mention these become inputs of the goal.
    fn motive(&mut self, ty: &Term, params: &[&Term], indices: &[&Term], t: &Term, goal: &Term, all: bool) -> Res<(Term, Plan)> {
        let n = self.ctx.len();
        let scope: Vec<Term> = (0..n as u32).rev().map(var).collect();
        let nothing = Term::new(Node::Free(u32::MAX, "_".into()));
        let mut args = scope.clone();
        let mut places: HashMap<u32, u32> = (0..n as u32).map(|i| (i, n as u32 - 1 - i)).collect();
        let mut replaced = vec![false; n];
        let stays = self.needed(params)?;
        for (k, x) in indices.iter().copied().chain([t]).enumerate() {
            args.push(match x.node() {
                Node::Var(i) if !replaced[n - 1 - *i as usize] && !stays[n - 1 - *i as usize] => {
                    replaced[n - 1 - *i as usize] = true;
                    places.insert(*i, (n + k) as u32);
                    x.clone()
                }
                Node::Var(_) => nothing.clone(),
                _ if !all && k < indices.len() => nothing.clone(),
                _ => x.clone(),
            });
        }
        let (mut hyps, mut types) = (vec![], vec![]);
        for p in 0..n {
            self.steps += args.len() as u64;
            if replaced[p] || stays[p] {
                continue;
            }
            let refs: Vec<&Term> = args.iter().collect();
            let Some(x) = self.local_over(p, &refs, &places)? else { return Err(self.reject("internal", None, None)) };
            let mut about = false;
            for i in 0..(args.len() - n) as u32 {
                about |= self.uses(&x.ty, i)?;
                if let Some(value) = &x.value {
                    about |= self.uses(value, i)?;
                }
            }
            let at = (n - 1 - p) as u32;
            if about && x.value.is_some() {
                // A name for something that changes: the goal gets what it stands for.
                places.remove(&at);
            } else if about {
                hyps.push(p);
                types.push((x.name, x.ty));
                places.insert(at, args.len() as u32);
                args.push(scope[p].clone());
            }
        }
        let refs: Vec<&Term> = args.iter().collect();
        let Some(body) = self.over(goal, &refs, &places, 0)? else { return Err(self.reject("internal", None, None)) };
        let body = types.into_iter().rev().fold(body, |t, (x, ty)| Term::new(Node::Pi(x, ty, t)));
        let inputs = self.inputs(ty, indices.len() + 1)?;
        let motive = inputs.into_iter().rev().fold(body, |t, (x, dom)| Term::new(Node::Lam(x, dom, t)));
        let keep = (0..n).filter(|p| !replaced[*p] && !hyps.contains(p)).collect();
        // What has no name of its own is called after what it is a part of.
        let name = if let Node::Var(i) = t.node() { self.ctx[n - 1 - *i as usize].name.clone() } else { "x".into() };
        Ok((motive, Plan { hyps, keep, replaced, name }))
    }

    /// Variable p, written as a function of `args`. None if that can't be.
    fn local_over(&mut self, p: usize, args: &[&Term], places: &HashMap<u32, u32>) -> Res<Option<Local>> {
        let (x, by) = (self.ctx[p].clone(), (self.ctx.len() - p) as u32);
        let ty = self.shift(&x.ty, by, 0)?;
        let Some(ty) = self.over(&ty, args, places, 0)? else { return Ok(None) };
        let Some(value) = &x.value else { return Ok(Some(Local { ty, ..x })) };
        let value = self.shift(value, by, 0)?;
        let value = self.over(&value, args, places, 0)?;
        Ok(value.is_some().then_some(Local { ty, value, ..x }))
    }

    /// Which variables the parameters are about, themselves or by way of a type or of
    /// what `let` made a name for. Since all cases have the same parameters, these
    /// variables stay as they are.
    fn needed(&mut self, params: &[&Term]) -> Res<Vec<bool>> {
        let n = self.ctx.len();
        let mut stays = vec![false; n];
        for p in (0..n).rev() {
            self.steps += (n - p) as u64;
            for t in params {
                stays[p] = stays[p] || self.uses(t, (n - 1 - p) as u32)?;
            }
            for q in p + 1..n {
                if stays[q] && !stays[p] {
                    let (x, at) = (self.ctx[q].clone(), (q - 1 - p) as u32);
                    for t in [Some(x.ty), x.value].iter().flatten() {
                        stays[p] = stays[p] || self.uses(t, at)?;
                    }
                }
            }
        }
        Ok(stays)
    }

    /// The minor for one constructor, as a function whose result is a new goal.
    fn case_goal(&mut self, name: &Rc<str>, ty: &Term, noise: &[bool], plan: &Plan) -> Res<(Term, Open)> {
        let (n, outer) = (self.ctx.len(), self.ctx_id);
        let mut ty = self.put_in(ty, true, &mut HashMap::new())?;
        let mut keep = plan.keep.clone();
        for noise in noise {
            let Node::Pi(x, dom, cod) = ty.node() else { return Err(self.reject("internal", None, None)) };
            let x = if &**x == "_" { &plan.name } else { x };
            // What is replaced gives its name free.
            let taken = |x: &str| self.ctx.iter().enumerate().any(|(p, y)| *y.name == *x && !(p < n && plan.replaced[p]));
            let x = another(x, taken);
            if !noise {
                keep.push(self.ctx.len());
            }
            self.enter(Local { name: x, ty: dom.clone(), value: None });
            ty = cod.clone();
        }
        let mut new = (0, keep.len() - plan.keep.len());
        for _ in &plan.hyps {
            let Node::Pi(x, dom, cod) = ty.node() else { return Err(self.reject("internal", None, None)) };
            let dom = self.simpler(dom)?;
            keep.push(self.ctx.len());
            self.enter(Local { name: x.clone(), ty: dom, value: None });
            ty = cod.clone();
        }
        let ty = self.simpler(&ty)?;
        // Without the variables that something else has replaced, and names for these.
        let f = self.ctx.len();
        let all: Vec<Term> = keep.iter().map(|p| var((f - 1 - p) as u32)).collect();
        let (mut context, mut places, mut kept) = (vec![], HashMap::new(), vec![]);
        for (p, x) in keep.iter().zip(&all) {
            self.steps += 1;
            match self.local_over(*p, &kept, &places)? {
                Some(x) => context.push(x),
                None if self.ctx[*p].value.is_some() => continue,
                None => return Err(self.reject("internal", None, None)),
            }
            places.insert((f - 1 - p) as u32, kept.len() as u32);
            kept.push(x);
            new.0 += (*p < n) as usize;
        }
        let Some(ty) = self.over(&ty, &kept, &places, 0)? else { return Err(self.reject("internal", None, None)) };
        let m = self.goal(name, context, &ty)?;
        let body = self.stands_for(m, name).apps(kept);
        let body = close_over(&self.ctx[n..], Node::Lam, body);
        self.ctx.truncate(n);
        self.ctx_id = outer;
        Ok((body, Open { m, name: name.clone(), new, aside: false }))
    }

    // ---- rewrite h

    /// Shows goal g by way of the same goal with `b` for `a`, where `t` proves `a = b`.
    fn rewrite(&mut self, g: &Open, t: &Term, ty: &Term, back: bool, goal: &Term) -> Res<Open> {
        let (head, args) = ty.spine();
        let eq = match (head.node(), &args[..]) {
            (Node::Const(eq, _), [ty, a, b]) if self.is_equality(eq)? => Some((eq, *ty, *a, *b)),
            _ => None,
        };
        let Some((eq, of, a, b)) = eq else { return Err(self.reject("not-an-equation", None, Some(ty.clone()))) };
        let (from, to) = if back { (b, a) } else { (a, b) };
        let mut found = self.find(goal, from, 0)?.map(|at| (goal.clone(), at));
        for form in [Self::simpler, Self::opened_form] {
            if found.is_none() {
                let goal = form(self, goal)?;
                found = self.find(&goal, from, 0)?.map(|at| (goal, at));
            }
        }
        let Some((goal, at)) = found else {
            let from = self.settled(from)?;
            return Err(self.reject("nothing-to-rewrite", Some(goal.clone()), Some(from)));
        };
        let (goal, at) = (self.settled(&goal)?, self.settled(&at)?);
        // The goal as a function of what is replaced.
        let n = self.ctx.len() as u32;
        let mut all: Vec<Term> = (0..n).rev().map(var).collect();
        let mut places: HashMap<u32, u32> = (0..n).map(|i| (i, n - 1 - i)).collect();
        if let Node::Var(i) = at.node() {
            places.insert(*i, n);
        }
        all.push(at);
        let refs: Vec<&Term> = all.iter().collect();
        let Some(body) = self.over(&goal, &refs, &places, 0)? else { return Err(self.reject("internal", None, None)) };
        let to = self.settled(to)?;
        let next = self.instantiate(&body, &[to], 0)?;
        let next = self.simpler(&next)?;
        let (rest, new) = self.needs(&g.name, &next)?;
        let count = self.env.get(&format!("{eq}.rec")).map_or(0, |d| d.levels.len());
        let levels: Rc<[Level]> = (0..count).map(|_| self.fresh_level()).collect();
        let rec = Term::new(Node::Const(format!("{eq}.rec").into(), levels));
        // fun (y : A) (e : Eq a y) => ..
        let same = head.clone().apps(&[self.shift(of, 1, 0)?, self.shift(a, 1, 0)?, var(0)]);
        let motive = |body: Term| {
            Term::new(Node::Lam("y".into(), of.clone(), Term::new(Node::Lam("e".into(), same.clone(), body))))
        };
        let body = self.shift(&body, 1, 0)?;
        let whole = if back {
            rec.apps(&[of.clone(), a.clone(), motive(body), rest, b.clone(), t.clone()])
        } else {
            // From left to right it takes `goal with y -> goal`.
            let after = self.shift(&goal, 3, 0)?;
            let itself = Term::new(Node::Lam("g".into(), goal.clone(), var(0)));
            let motive = motive(Term::new(Node::Pi("_".into(), body, after)));
            rec.apps(&[of.clone(), a.clone(), motive, itself, b.clone(), t.clone(), rest])
        };
        match self.try_out(|c| c.fit(&whole, Some(&goal)).and_then(|_| c.follow())) {
            Ok(()) => {}
            Err(Failure::Limit) => return Err(Failure::Limit),
            Err(_) => return Err(self.reject("cannot-rewrite", Some(goal), None)),
        }
        self.finish(g.m, &whole)?;
        Ok(new)
    }

    /// The first part of `t` that is `from`. What is unknown in `from` gets its answer
    /// that way.
    fn find(&mut self, t: &Term, from: &Term, depth: u32) -> Res<Option<Term>> {
        self.tick()?;
        let from = &self.settled(from)?;
        let (want, wanted) = from.spine();
        let (head, args) = t.spine();
        let may_be = match (head.node(), want.node()) {
            (Node::Const(c, _), Node::Const(d, _)) => c == d,
            (Node::Var(i), Node::Var(j)) => i.checked_sub(depth) == Some(*j),
            (Node::Num(..), Node::Num(..)) | (Node::Text(_), Node::Text(_)) | (Node::Part(..), Node::Part(..)) | (Node::Sort(_), Node::Sort(_)) => true,
            (Node::Lam(..), Node::Lam(..)) | (Node::Pi(..), Node::Pi(..)) => true,
            _ => false,
        };
        if may_be && args.len() >= wanted.len() {
            let part = head.clone().apps(args[..wanted.len()].iter().copied());
            if let Some(part) = self.lower(&part, depth)? {
                let waiting = self.waiting();
                // Only with the same function outside, since computing what each could
                // become takes long, and shows an author nothing that they would expect.
                let same = self.agree(|c| {
                    let ((f, xs), (g, ys)) = (part.spine(), from.spine());
                    let mut same = c.same_shape(f, g)?;
                    for (x, y) in xs.into_iter().zip(ys) {
                        same = same && c.equal(x, y)?;
                    }
                    // An equation that waits for more would make this only a maybe.
                    Ok(same && c.waiting() <= waiting)
                })?;
                if same {
                    return Ok(Some(part));
                }
            }
        }
        for a in args {
            if let Some(found) = self.find(a, from, depth)? {
                return Ok(Some(found));
            }
        }
        for (part, under) in head.node().parts() {
            if let Some(found) = self.find(part, from, depth + under)? {
                return Ok(Some(found));
            }
        }
        Ok(None)
    }

    /// `t` outside of the nearest `by` variables, unless it is about them.
    fn lower(&mut self, t: &Term, by: u32) -> Res<Option<Term>> {
        for i in 0..by {
            if self.uses(t, i)? {
                return Ok(None);
            }
        }
        let nothing = vec![Term::new(Node::Sort(Level::zero())); by as usize];
        self.instantiate(t, &nothing, 0).map(Some)
    }
}

/// What `split` does with the variables of a goal: some become inputs of it, some are
/// kept, and the others are replaced.
struct Plan {
    hyps: Vec<usize>,
    keep: Vec<usize>,
    replaced: Vec<bool>,
    /// What to call a part that has no name.
    name: Rc<str>,
}

fn head_name(head: &Term) -> Rc<str> {
    if let Node::Const(name, _) = head.node() { name.clone() } else { "".into() }
}
