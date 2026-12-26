//! Data types: `data Nat : Type | zero : Nat | succ : Nat -> Nat`.
//!
//! From the constructors, the kernel makes the type's recursor, which is both
//! how to compute with it and how to do induction on it. A wrong rule here
//! would prove false things, so there are four guards:
//!   - positivity: a constructor can't take a function *from* the type;
//!   - size: a field's type fits in the universe of the data type;
//!   - a proof that there is one of several cases can't be used to make data;
//!   - the finished recursor and its computation rules are type-checked again.
//!
//! Types may hold each other. Those that are declared together are the first
//! *members*. `List Tree` in a field of `Tree` becomes one more member, as if
//! it had been declared along with `Tree`, so all the guards look at it too.
//! Each member gets a recursor, and all of them share their cases.
use super::*;

pub struct DataDecl<'a> {
    pub levels: &'a [Rc<str>],
    /// How many of the leading arguments are the same in every type and constructor.
    pub params: usize,
    /// One type, or several that may hold each other.
    pub types: &'a [DataType],
}

pub struct DataType {
    pub name: Rc<str>,
    pub ty: Term,
    /// Full names, such as `Nat.succ`, and types that start with the parameters.
    pub constructors: Vec<(Rc<str>, Term)>,
}

/// What came in: the steps used, and all names with the first type first.
pub struct Added {
    pub steps: u64,
    pub names: Vec<Rc<str>>,
}

/// Types that were declared together, for later types that hold them.
pub(super) struct Family {
    pub(super) params: usize,
    /// Each type with its constructors.
    types: Vec<(Rc<str>, Vec<Rc<str>>)>,
}

impl Family {
    /// If this is one type with one constructor.
    pub(super) fn only_constructor(&self) -> Option<Rc<str>> {
        match &self.types[..] {
            [(_, all)] if all.len() == 1 => Some(all[0].clone()),
            _ => None,
        }
    }

    pub(super) fn names(&self) -> impl Iterator<Item = &Rc<str>> {
        self.types.iter().map(|(name, _)| name)
    }

    pub(super) fn constructors(&self, name: &str) -> &[Rc<str>] {
        self.types.iter().find(|(t, _)| **t == *name).map_or(&[], |(_, all)| all)
    }
}

/// How `T.rec params motives minors indices major` computes.
pub(super) struct Recursor {
    pub(super) params: usize,
    /// How many arguments come before the indices.
    pub(super) shared: usize,
    pub(super) major: usize,
    pub(super) rules: Vec<Rule>,
    /// A statement with one constructor and no fields, such as `Eq`. All its
    /// proofs equal that constructor, so a proof need not be computed.
    pub(super) one_proof: bool,
}

pub struct Rule {
    pub constructor: Rc<str>,
    /// How many of the constructor's arguments are parameters.
    pub(super) params: usize,
    pub fields: usize,
    /// `fun params motives minors fields => result`
    pub result: Term,
}

/// The types of a declaration while its recursors are made.
struct Block<'a> {
    own: &'a [Rc<str>],
    params: Vec<Term>,
    level: Level,
    members: Vec<Member>,
}

struct Member {
    /// `T params`, or another type that holds one, such as `List (T params)`.
    this: Term,
    indices: Vec<Term>,
    raw: Vec<Raw>,
    built: Vec<Built>,
}

/// A constructor before it is looked at: its name, `c params`, and its type from there on.
struct Raw {
    name: Rc<str>,
    applied: Term,
    ty: Term,
    at: Path,
}

struct Built {
    name: Rc<str>,
    applied: Term,
    params: usize,
    fields: Vec<Term>,
    inner: Vec<Inner>,
    /// The indices of what it builds.
    indices: Vec<Term>,
}

/// A field that holds a member: `(xs) -> member indices`.
struct Inner {
    field: usize,
    member: usize,
    xs: Vec<Term>,
    indices: Vec<Term>,
}

struct Plan {
    levels: Vec<Rc<str>>,
    recursors: Vec<Planned>,
    /// For each declared type.
    records: Vec<Option<Rc<record::Record>>>,
}

pub(super) struct Planned {
    pub name: Rc<str>,
    pub ty: Term,
    pub recursor: Rc<Recursor>,
    /// The type that each rule must turn out to have.
    pub rule_types: Vec<Term>,
}

type Binder = fn(Rc<str>, Term, Term) -> Node;

/// Variables that get bound, the outermost first. Each type may use the
/// variables before it, which are bound in it already.
#[derive(Clone, Default)]
struct Binders {
    place: HashMap<u32, u32>,
    types: Vec<(Rc<str>, Term)>,
}

impl Env {
    /// Checks data types and admits them with their constructors and recursors,
    /// or admits nothing.
    pub fn add_data(&mut self, d: &DataDecl, budget: u64) -> Result<Added, Failure> {
        let mut names = vec![];
        for t in d.types {
            names.extend([t.name.clone(), format!("{}.rec", t.name).into()]);
            names.extend(t.constructors.iter().map(|(n, _)| n.clone()));
        }
        let c = Checker::new(self, d.levels, budget);
        if !distinct(&names) || names.iter().any(|n| self.decls.contains_key(n)) {
            return Err(c.reject("name-taken", None, None));
        }
        if !distinct(d.levels) || d.types.is_empty() {
            return Err(c.reject("malformed-declaration", None, None));
        }
        let result = self.stage_data(d, &mut names, budget);
        if result.is_err() {
            for n in &names {
                self.decls.remove(n);
            }
        }
        result.map(|steps| Added { steps, names })
    }

    /// All parts draw on one budget. Every name that comes in is in `names`.
    fn stage_data(&mut self, d: &DataDecl, names: &mut Vec<Rc<str>>, budget: u64) -> Result<u64, Failure> {
        let mut left = budget;
        // The types can't speak about each other. The constructors can.
        let mut types = vec![];
        for (k, t) in d.types.iter().enumerate() {
            types.push(self.part(d.levels, &t.ty, place(k, None), &mut left)?);
        }
        for (t, ty) in d.types.iter().zip(&types) {
            self.insert(&t.name, Decl::new(Kind::Data, d.levels, ty));
        }
        let mut constructors = vec![];
        for (k, t) in d.types.iter().enumerate() {
            let mut mine = vec![];
            for (i, (_, ty)) in t.constructors.iter().enumerate() {
                mine.push(self.part(d.levels, ty, place(k, Some(i)), &mut left)?);
            }
            constructors.push(mine);
        }

        let own: Vec<Rc<str>> = d.types.iter().map(|t| t.name.clone()).collect();
        let mut c = Checker::new(self, d.levels, left);
        let plan = c.plan(d, &own, &types, &constructors)?;
        left = left.saturating_sub(c.steps);

        let family = Rc::new(Family {
            params: d.params,
            types: d.types.iter().map(|t| (t.name.clone(), t.constructors.iter().map(|c| c.0.clone()).collect())).collect(),
        });
        for ((t, types), record) in d.types.iter().zip(&constructors).zip(&plan.records) {
            for ((name, _), ty) in t.constructors.iter().zip(types) {
                self.insert(name, Decl { record: record.clone(), ..Decl::new(Kind::Constructor, d.levels, ty) });
            }
            let data = self.decls.get_mut(&t.name).unwrap();
            (data.record, data.family) = (record.clone(), Some(family.clone()));
        }
        for r in &plan.recursors {
            if self.decls.contains_key(&r.name) {
                return Err(Checker::new(self, d.levels, left).reject("name-taken", None, None));
            }
            let decl = Decl::new(Kind::Recursor, &plan.levels, &r.ty);
            self.insert(&r.name, Decl { recursor: Some(r.recursor.clone()), ..decl });
            if !names.contains(&r.name) {
                names.push(r.name.clone());
            }
        }
        let mut c = Checker::new(self, &plan.levels, left);
        c.recheck(&plan.recursors).map_err(internal)?;
        left = left.saturating_sub(c.steps);

        let assumptions = self.assumptions(types.iter().chain(constructors.iter().flatten()));
        for name in names.iter() {
            self.decls.get_mut(name).unwrap().assumptions = assumptions.clone();
        }
        self.mark_numbers(d);
        Ok(budget - left)
    }

    /// Finds the levels that are left out of a type, and checks the result.
    fn part(&self, levels: &[Rc<str>], ty: &Term, at: Path, left: &mut u64) -> Result<Term, Failure> {
        let (ty, _, used) = self.solve_counted(levels, ty, None, *left, None).map_err(|f| relocate(f, &at))?;
        *left = left.saturating_sub(used);
        let mut c = Checker::new(self, levels, *left);
        c.path = at;
        c.statement(&ty, false)?;
        if !c.goals.is_empty() {
            return Err(Failure::Incomplete(c.goals));
        }
        if ty.has_hole() {
            return Err(c.reject("hole-left", None, None));
        }
        *left = left.saturating_sub(c.steps);
        Ok(ty)
    }
}

/// The path of type k, or of its constructor i: `with` k times, and then `type`,
/// or `constructor` and `next` i times.
fn place(k: usize, constructor: Option<usize>) -> Path {
    let mut p = vec![Turn::To("with"); k];
    match constructor {
        None => p.push("type".into()),
        Some(i) => {
            p.push("constructor".into());
            p.resize(k + i + 1, "next".into());
        }
    }
    p
}

/// For what the kernel made itself, so that no author gets the blame.
pub(super) fn internal(f: Failure) -> Failure {
    match f {
        Failure::Rejected(r) => Failure::Rejected(Box::new(Reason { code: "internal", ..*r })),
        f => f,
    }
}

/// `solve` calls what it looks at `type`.
fn relocate(f: Failure, at: &Path) -> Failure {
    match f {
        Failure::Rejected(mut r) => {
            r.path = at.iter().chain(r.path.iter().skip(1)).copied().collect();
            Failure::Rejected(r)
        }
        f => f,
    }
}

impl Checker<'_> {
    /// The last guard: judges the finished recursors like any other text. Only a
    /// mistake in `plan` can fail here. All types and rules start with the very
    /// same binders, for parameters, motives and minors, which are judged once.
    pub(super) fn recheck(&mut self, all: &[Planned]) -> Res<()> {
        let (mut start, mut rest) = (vec![], &all[0].ty);
        while start.len() < all[0].recursor.shared {
            let Node::Pi(x, dom, cod) = rest.node() else { return Err(self.reject("internal", None, None)) };
            start.push((x.clone(), dom.clone()));
            rest = cod;
        }
        self.under_all(&start, &mut |c| {
            for r in all {
                let ty = c.after(&r.ty, &start)?;
                c.sort_of(ty)?;
                for (rule, wanted) in r.recursor.rules.iter().zip(&r.rule_types) {
                    let (result, wanted) = (c.after(&rule.result, &start)?, c.after(wanted, &start)?);
                    c.sort_of(wanted)?;
                    let found = c.infer(result)?;
                    if !c.equal(&found, wanted)? {
                        return Err(c.reject("internal", Some(wanted.clone()), Some(found)));
                    }
                }
            }
            Ok(())
        })
    }

    fn under_all(&mut self, binders: &[(Rc<str>, Term)], f: &mut dyn FnMut(&mut Self) -> Res<()>) -> Res<()> {
        let Some(((x, dom), rest)) = binders.split_first() else { return f(self) };
        self.sort_of(dom)?;
        self.under(x, dom, |c| c.under_all(rest, f))
    }

    /// What follows these binders, if `t` starts with them: the same objects in
    /// memory, not just equal ones.
    fn after<'t>(&mut self, t: &'t Term, binders: &[(Rc<str>, Term)]) -> Res<&'t Term> {
        let mut rest = t;
        for (_, wanted) in binders {
            rest = match rest.node() {
                Node::Pi(_, dom, next) | Node::Lam(_, dom, next) if Rc::ptr_eq(&dom.0, &wanted.0) => next,
                _ => return Err(self.reject("internal", None, None)),
            };
        }
        Ok(rest)
    }

    fn fresh(&mut self, name: Rc<str>, ty: Term) -> Term {
        let id = self.frees.len() as u32;
        self.frees.push((name.clone(), ty));
        Term::new(Node::Free(id, name))
    }

    /// Computes a type to `(x : A) -> B`, and opens it with a new variable for x.
    fn open(&mut self, t: &Term) -> Res<Option<(Term, Term)>> {
        let t = self.whnf(t)?;
        let Node::Pi(x, dom, cod) = t.node() else { return Ok(None) };
        let x = self.fresh(x.clone(), dom.clone());
        let rest = self.instantiate(cod, std::slice::from_ref(&x), 0)?;
        Ok(Some((x, rest)))
    }

    /// The same for a type that is already written so. Parameters and constructors
    /// have to show their form, so that nothing depends on what else counts as equal.
    fn open_written(&mut self, t: &Term) -> Res<Option<(Term, Term)>> {
        if matches!(t.node(), Node::Pi(..)) { self.open(t) } else { Ok(None) }
    }

    /// The type of a variable made by `fresh`.
    fn type_of_free(&self, free: &Term) -> Term {
        let Node::Free(i, _) = free.node() else { unreachable!("only for variables") };
        self.frees[*i as usize].1.clone()
    }

    /// Binds more variables after those in `start`.
    fn binders(&mut self, start: &Binders, vars: &[&[Term]]) -> Res<Binders> {
        let mut all = start.clone();
        for x in vars.iter().flat_map(|v| v.iter()) {
            let Node::Free(i, name) = x.node() else { unreachable!("only for variables") };
            let ty = self.type_of_free(x);
            let ty = self.close(&ty, &all.place, 0)?;
            all.place.insert(*i, all.types.len() as u32);
            all.types.push((name.clone(), ty));
        }
        Ok(all)
    }

    /// `(x : A) -> (y : B) -> body`, or the same with `fun`, for variables x, y.
    fn bind(&mut self, make: Binder, all: &Binders, body: &Term) -> Res<Term> {
        let body = self.close(body, &all.place, 0)?;
        Ok(all.types.iter().rev().fold(body, |t, (x, ty)| Term::new(make(x.clone(), ty.clone(), t))))
    }

    fn bind_these(&mut self, make: Binder, vars: &[&[Term]], body: &Term) -> Res<Term> {
        let all = self.binders(&Binders::default(), vars)?;
        self.bind(make, &all, body)
    }

    /// Turns opened variables into bound ones, `depth` binders further in.
    fn close(&mut self, t: &Term, place: &HashMap<u32, u32>, depth: u32) -> Res<Term> {
        if !t.0.has_free {
            return Ok(t.clone());
        }
        self.tick()?;
        Ok(Term::new(match t.node() {
            Node::Free(i, _) => match place.get(i) {
                Some(p) => Node::Var(depth + place.len() as u32 - 1 - p),
                None => return Ok(t.clone()),
            },
            Node::App(f, a) => Node::App(self.close(f, place, depth)?, self.close(a, place, depth)?),
            Node::Lam(x, a, b) => {
                Node::Lam(x.clone(), self.close(a, place, depth)?, self.close(b, place, depth + 1)?)
            }
            Node::Pi(x, a, b) => {
                Node::Pi(x.clone(), self.close(a, place, depth)?, self.close(b, place, depth + 1)?)
            }
            Node::Part(of, i, a) => Node::Part(of.clone(), *i, self.close(a, place, depth)?),
            _ => return Ok(t.clone()),
        }))
    }

    /// Is there a part that `f` is looking for? Each shared part is seen once.
    fn any(&mut self, t: &Term, f: &dyn Fn(&Node) -> bool) -> Res<bool> {
        let (mut seen, mut todo) = (HashSet::new(), vec![t]);
        while let Some(t) = todo.pop() {
            if !seen.insert(Rc::as_ptr(&t.0)) {
                continue;
            }
            self.tick()?;
            if f(t.node()) {
                return Ok(true);
            }
            match t.node() {
                Node::App(a, b) | Node::Lam(_, a, b) | Node::Pi(_, a, b) => todo.extend([a, b]),
                Node::Part(_, _, a) => todo.push(a),
                _ => {}
            }
        }
        Ok(false)
    }

    fn mentions(&mut self, t: &Term, names: &[Rc<str>]) -> Res<bool> {
        self.any(t, &|n| n.name().is_some_and(|c| names.contains(c)))
    }

    /// The same term, letter for letter. `equal` would also compute.
    pub(super) fn identical(&mut self, a: &Term, b: &Term) -> Res<bool> {
        if Rc::ptr_eq(&a.0, &b.0) {
            return Ok(true);
        }
        self.tick()?;
        Ok(match (a.node(), b.node()) {
            (Node::Var(i), Node::Var(j)) => i == j,
            (Node::Free(i, _), Node::Free(j, _)) => i == j,
            (Node::Sort(l), Node::Sort(m)) => l == m,
            (Node::Num(t, m), Node::Num(u, n)) => t == u && m == n,
            (Node::Const(c, ls), Node::Const(d, ms)) => c == d && ls == ms,
            (Node::App(f, x), Node::App(g, y)) => self.identical(f, g)? && self.identical(x, y)?,
            (Node::Lam(_, d, x), Node::Lam(_, e, y)) | (Node::Pi(_, d, x), Node::Pi(_, e, y)) => {
                self.identical(d, e)? && self.identical(x, y)?
            }
            (Node::Part(t, i, x), Node::Part(u, j, y)) => t == u && i == j && self.identical(x, y)?,
            _ => false,
        })
    }

    fn plan(&mut self, d: &DataDecl, own: &[Rc<str>], types: &[Term], constructors: &[Vec<Term>]) -> Res<Plan> {
        let own_levels: Rc<[Level]> = d.levels.iter().map(|l| Level::param(l)).collect();
        let mut block = Block { own, params: vec![], level: Level::zero(), members: vec![] };

        // The parameters are the same variables everywhere.
        self.path = place(0, None);
        let mut rest = types[0].clone();
        while block.params.len() < d.params {
            let Some((x, next)) = self.open_written(&rest)? else {
                return Err(self.reject("malformed-declaration", None, None));
            };
            block.params.push(x);
            rest = next;
        }
        for (k, name) in own.iter().enumerate() {
            self.path = place(k, None);
            let rest = self.give_params(&types[k], &block.params)?;
            let (indices, level) = self.open_type(&rest)?;
            if k == 0 {
                block.level = level;
            } else {
                self.one_universe(&block.level, level)?;
            }
            let mut raw = vec![];
            for (i, (name, _)) in d.types[k].constructors.iter().enumerate() {
                self.path = place(k, Some(i));
                let ty = self.give_params(&constructors[k][i], &block.params)?;
                let applied = Term::new(Node::Const(name.clone(), own_levels.clone())).apps(&block.params);
                raw.push(Raw { name: name.clone(), applied, ty, at: place(k, Some(i)) });
            }
            let this = Term::new(Node::Const(name.clone(), own_levels.clone())).apps(&block.params);
            block.members.push(Member { this, indices, raw, built: vec![] });
        }

        // A constructor may bring in new members, whose constructors come later.
        let mut k = 0;
        while k < block.members.len() {
            for raw in std::mem::take(&mut block.members[k].raw) {
                let built = self.constructor(&mut block, k, raw)?;
                block.members[k].built.push(built);
            }
            k += 1;
        }
        self.path = place(0, None);
        self.recursors(d, block)
    }

    /// `(params) -> rest` with these variables for the parameters.
    fn give_params(&mut self, ty: &Term, params: &[Term]) -> Res<Term> {
        let mut rest = ty.clone();
        for p in params {
            let wanted = self.type_of_free(p);
            let Node::Pi(_, dom, cod) = rest.node() else {
                return Err(self.reject("malformed-declaration", None, None));
            };
            if !self.equal(dom, &wanted)? {
                return Err(self.reject("malformed-declaration", Some(wanted), Some(dom.clone())));
            }
            rest = self.instantiate(cod, std::slice::from_ref(p), 0)?;
            self.path.push("codomain".into());
        }
        Ok(rest)
    }

    /// The indices of a data type, and the universe that it lives in.
    fn open_type(&mut self, ty: &Term) -> Res<(Vec<Term>, Level)> {
        let (mut indices, mut rest) = (vec![], ty.clone());
        while let Some((x, next)) = self.open(&rest)? {
            indices.push(x);
            rest = next;
        }
        let end = self.whnf(&rest)?;
        match end.node() {
            Node::Sort(level) => Ok((indices, level.clone())),
            _ => Err(self.reject("not-a-data-type", None, Some(end))),
        }
    }

    fn one_universe(&mut self, wanted: &Level, found: Level) -> Res<()> {
        if self.same_level(wanted, &found)? {
            return Ok(());
        }
        let (want, got) = (Node::Sort(wanted.clone()), Node::Sort(found));
        Err(self.reject("universe-mismatch", Some(Term::new(want)), Some(Term::new(got))))
    }

    fn constructor(&mut self, block: &mut Block, k: usize, raw: Raw) -> Res<Built> {
        // A member such as `List Tree` is not in the text, so what is wrong with
        // it is reported where it was found.
        let written = k < block.own.len();
        self.path = raw.at;
        if written {
            self.path.extend(block.params.iter().map(|_| Turn::To("codomain")));
        }
        let (mut fields, mut inner, mut rest) = (vec![], vec![], raw.ty);
        while let Some((x, next)) = self.open_written(&rest)? {
            let dom = self.type_of_free(&x);
            let sort = self.sort_of(&dom)?;
            // Prop may speak about anything. A bigger universe holds only what fits.
            if !block.level.is_zero() && !self.spending(|fuel| sort.at_most(&block.level, fuel))? {
                let (want, got) = (Node::Sort(block.level.clone()), Node::Sort(sort));
                return Err(self.reject("universe-too-small", Some(Term::new(want)), Some(Term::new(got))));
            }
            if let Some((member, xs, indices)) = self.inner(block, &dom)? {
                inner.push(Inner { field: fields.len(), member, xs, indices });
            }
            fields.push(x);
            rest = next;
            if written {
                self.path.push("codomain".into());
            }
        }
        match self.is_member(block, k, &rest)? {
            Some(indices) => {
                let params = raw.applied.spine().1.len();
                Ok(Built { name: raw.name, applied: raw.applied, params, fields, inner, indices })
            }
            None => Err(self.reject("wrong-result", Some(block.members[k].this.clone()), Some(rest))),
        }
    }

    /// Looks for the declared types inside a field's type. They may only stand
    /// at the end, `(xs) -> T params indices`, or in the parameters of another
    /// data type there. Returns which member that is, the xs and the indices.
    fn inner(&mut self, block: &mut Block, dom: &Term) -> Res<Option<(usize, Vec<Term>, Vec<Term>)>> {
        if !self.mentions(dom, block.own)? {
            return Ok(None);
        }
        // A type that holds one of them has to be written out, so that nobody
        // has to compute to see which members there are.
        let held = self.holds(dom, block.own)?;
        let (mut xs, mut rest) = (vec![], dom.clone());
        while let Some((x, next)) = if held { self.open_written(&rest)? } else { self.open(&rest)? } {
            let input = self.type_of_free(&x);
            if self.mentions(&input, block.own)? {
                return Err(self.reject("not-positive", None, Some(dom.clone())));
            }
            xs.push(x);
            rest = next;
        }
        let end = if held { rest } else { self.whnf(&rest)? };
        if !self.mentions(&end, block.own)? {
            return Ok(None); // it was only in a part that computes away
        }
        let member = if held {
            self.held_member(block, &end)?
        } else {
            let (head, _) = end.spine();
            block.own.iter().position(|n| matches!(head.node(), Node::Const(c, _) if c == n))
        };
        if let Some(k) = member {
            if let Some(indices) = self.is_member(block, k, &end)? {
                return Ok(Some((k, xs, indices)));
            }
        }
        Err(self.reject("not-positive", None, Some(dom.clone())))
    }

    /// If `t` is member k for these very parameters: its indices.
    fn is_member(&mut self, block: &Block, k: usize, t: &Term) -> Res<Option<Vec<Term>>> {
        let member = &block.members[k];
        let ((head, args), (own, params)) = (t.spine(), member.this.spine());
        if args.len() != params.len() + member.indices.len() || !self.identical(head, own)? {
            return Ok(None);
        }
        // The same variable, not just an equal one: any two proofs are equal.
        for (arg, p) in args.iter().zip(&params) {
            if !self.identical(arg, p)? {
                return Ok(None);
            }
        }
        for i in &args[params.len()..] {
            if self.mentions(i, block.own)? {
                return Ok(None);
            }
        }
        Ok(Some(args[params.len()..].iter().map(|t| (*t).clone()).collect()))
    }

    /// Is there another data type anywhere with one of `own` in its parameters?
    fn holds(&mut self, t: &Term, own: &[Rc<str>]) -> Res<bool> {
        let (mut seen, mut todo) = (HashSet::new(), vec![t]);
        while let Some(t) = todo.pop() {
            if !seen.insert(Rc::as_ptr(&t.0)) {
                continue;
            }
            self.tick()?;
            match t.node() {
                Node::App(..) => {
                    let (head, args) = t.spine();
                    if let Some((family, _)) = self.family(head).filter(|(_, c)| !own.contains(c)) {
                        if let Some(params) = args.get(..family.params) {
                            for p in params {
                                if self.mentions(p, own)? {
                                    return Ok(true);
                                }
                            }
                        }
                    }
                    todo.push(head);
                    todo.extend(args);
                }
                Node::Lam(_, a, b) | Node::Pi(_, a, b) => todo.extend([a, b]),
                Node::Part(_, _, a) => todo.push(a),
                _ => {}
            }
        }
        Ok(false)
    }

    /// If `head` is a finished data type: its family and its name.
    fn family(&self, head: &Term) -> Option<(Rc<Family>, Rc<str>)> {
        let Node::Const(c, _) = head.node() else { return None };
        Some((self.env.get(c)?.family.clone()?, c.clone()))
    }

    /// `List Tree` as a member, with the types that were declared along with
    /// `List`. The same one is found again, and a new one is added.
    fn held_member(&mut self, block: &mut Block, t: &Term) -> Res<Option<usize>> {
        let (head, args) = t.spine();
        let Some((family, name)) = self.family(head) else { return Ok(None) };
        let (Some(given), Node::Const(_, levels)) = (args.get(..family.params), head.node()) else {
            return Ok(None);
        };
        let given: Vec<Term> = given.iter().map(|t| (*t).clone()).collect();
        let fixed: Vec<u32> = block.params.iter().filter_map(|p| match p.node() {
            Node::Free(i, _) => Some(*i),
            _ => None,
        }).collect();
        for g in &given {
            // A list of `T n` for an n from this constructor would be another
            // type for every n.
            if self.any(g, &|n| matches!(n, Node::Free(i, _) if !fixed.contains(i)))? {
                return Err(self.reject("held-by-variable", None, Some(t.clone())));
            }
        }
        let this = head.clone().apps(&given);
        for k in block.own.len()..block.members.len() {
            let other = block.members[k].this.clone();
            if self.identical(&other, &this)? {
                return Ok(Some(k));
            }
        }
        let first = block.members.len();
        for (name, constructors) in &family.types {
            let (this, ty) = self.applied(name, levels, &given)?;
            let (indices, level) = self.open_type(&ty)?;
            self.one_universe(&block.level, level)?;
            for i in &indices {
                // The types come first, and only then what is said about them.
                let ty = self.type_of_free(i);
                if self.mentions(&ty, block.own)? {
                    return Err(self.reject("not-positive", None, Some(t.clone())));
                }
            }
            let mut raw = vec![];
            for c in constructors {
                let (applied, ty) = self.applied(c, levels, &given)?;
                raw.push(Raw { name: c.clone(), applied, ty, at: self.path.clone() });
            }
            block.members.push(Member { this, indices, raw, built: vec![] });
        }
        Ok(family.types.iter().position(|(n, _)| *n == name).map(|i| first + i))
    }

    /// A declared name with its levels and parameters given, and its type.
    fn applied(&mut self, name: &Rc<str>, levels: &Rc<[Level]>, params: &[Term]) -> Res<(Term, Term)> {
        let d = &self.env.decls[name];
        let mut ty = self.with_levels(&d.ty, &d.levels, levels)?;
        for p in params {
            let Node::Pi(_, _, cod) = ty.node() else { return Err(self.reject("internal", None, None)) };
            ty = self.instantiate(cod, std::slice::from_ref(p), 0)?;
        }
        Ok((Term::new(Node::Const(name.clone(), levels.clone())).apps(params), ty))
    }

    fn recursors(&mut self, d: &DataDecl, block: Block) -> Res<Plan> {
        let Block { own, params, level, members } = block;
        // A proof in Prop doesn't say which case holds, or by what witness. So
        // it may make data only if nothing would be learned from looking.
        let large = level.never_zero()
            || match &members[..] {
                [m] => match &m.built[..] {
                    [] => true,
                    [only] => self.gives_nothing_away(only)?,
                    _ => false,
                },
                _ => false,
            };
        let mut levels = d.levels.to_vec();
        let goal_level = if large {
            let taken = |n: &String| d.levels.iter().any(|l| **l == **n);
            let names = ["v".to_string()].into_iter().chain((1..).map(|i| format!("v{i}")));
            let name: Rc<str> = names.skip_while(taken).next().unwrap().into();
            levels.insert(0, name.clone());
            Level::param(&name)
        } else {
            Level::zero()
        };

        // For each member, motive : (indices) -> (t : member indices) -> Sort v
        let (mut majors, mut motives) = (vec![], vec![]);
        for (k, m) in members.iter().enumerate() {
            let major = [self.fresh("t".into(), m.this.clone().apps(&m.indices))];
            let goal = Term::new(Node::Sort(goal_level.clone()));
            let motive = self.bind_these(Node::Pi, &[&m.indices, &major], &goal)?;
            let name = if members.len() == 1 { "motive".into() } else { format!("motive_{}", k + 1) };
            motives.push(self.fresh(name.as_str().into(), motive));
            majors.push(major);
        }
        let says = |k: usize, indices: &[Term], t: Term| Term::app(motives[k].clone().apps(indices), t);

        // For each constructor: what holds of its parts gives that it holds of the whole.
        let mut minors = vec![];
        for (k, b) in members.iter().enumerate().flat_map(|(k, m)| m.built.iter().map(move |b| (k, b))) {
            let mut mine = vec![];
            for r in &b.inner {
                let part = &b.fields[r.field];
                let ty = says(r.member, &r.indices, part.clone().apps(&r.xs));
                let ty = self.bind_these(Node::Pi, &[&r.xs], &ty)?;
                let Node::Free(_, name) = part.node() else { unreachable!() };
                let name = if &**name == "_" { "ih".into() } else { format!("{name}_ih").into() };
                mine.push(self.fresh(name, ty));
            }
            let ty = says(k, &b.indices, b.applied.clone().apps(&b.fields));
            let ty = self.bind_these(Node::Pi, &[&b.fields, &mine], &ty)?;
            let short = b.name.rsplit('.').next().unwrap_or("case");
            minors.push(self.fresh(short.into(), ty));
        }

        // T.rec, then S.rec for the next type, and T.rec_1 for the first other member.
        let names: Vec<Rc<str>> = (0..members.len())
            .map(|k| match own.get(k) {
                Some(name) => format!("{name}.rec").into(),
                None => format!("{}.rec_{}", own[0], k + 1 - own.len()).into(),
            })
            .collect();
        let rec_levels: Rc<[Level]> = levels.iter().map(|l| Level::param(l)).collect();
        let shared: [&[Term]; 3] = [&params, &motives, &minors];
        let all: Vec<Term> = shared.concat();
        let start = self.binders(&Binders::default(), &[&all])?;
        let recs: Vec<Term> =
            names.iter().map(|n| Term::new(Node::Const(n.clone(), rec_levels.clone())).apps(&all)).collect();

        let (mut recursors, mut next_minor) = (vec![], 0);
        for (k, m) in members.iter().enumerate() {
            let conclusion = says(k, &m.indices, majors[k][0].clone());
            let binders = self.binders(&start, &[&m.indices, &majors[k]])?;
            let ty = self.bind(Node::Pi, &binders, &conclusion)?;

            // T.rec .. (c params fields) ~> minor fields (the recursor on each inner part)
            let (mut rules, mut rule_types) = (vec![], vec![]);
            for b in &m.built {
                let mut body = minors[next_minor].clone().apps(&b.fields);
                next_minor += 1;
                for r in &b.inner {
                    let part = b.fields[r.field].clone().apps(&r.xs);
                    let again = Term::app(recs[r.member].clone().apps(&r.indices), part);
                    body = Term::app(body, self.bind_these(Node::Lam, &[&r.xs], &again)?);
                }
                let binders = self.binders(&start, &[&b.fields])?;
                let result = self.bind(Node::Lam, &binders, &body)?;
                rules.push(Rule { constructor: b.name.clone(), params: b.params, fields: b.fields.len(), result });
                let ty = says(k, &b.indices, b.applied.clone().apps(&b.fields));
                rule_types.push(self.bind(Node::Pi, &binders, &ty)?);
            }
            let one_proof = level.is_zero() && members.len() == 1 && matches!(&m.built[..], [b] if b.fields.is_empty());
            let major = all.len() + m.indices.len();
            let recursor = Rc::new(Recursor { params: params.len(), shared: all.len(), major, rules, one_proof });
            recursors.push(Planned { name: names[k].clone(), ty, recursor, rule_types });
        }

        let mut recursive = false;
        for f in members[..own.len()].iter().flat_map(|m| &m.built).flat_map(|b| &b.fields) {
            let ty = self.type_of_free(f);
            recursive |= self.mentions(&ty, own)?;
        }
        let records = own.iter().zip(&members).map(|(name, m)| match &m.built[..] {
            [only] if m.indices.is_empty() => Some(Rc::new(record::Record {
                of: name.clone(),
                constructor: only.name.clone(),
                params: params.len(),
                fields: only.fields.len(),
                recursive,
            })),
            _ => None,
        });
        Ok(Plan { levels, recursors, records: records.collect() })
    }

    /// Is every field a proof itself, or visible in the type anyway?
    fn gives_nothing_away(&mut self, b: &Built) -> Res<bool> {
        for f in &b.fields {
            let Node::Free(id, _) = f.node() else { unreachable!() };
            let shown = b.indices.iter().any(|i| matches!(i.node(), Node::Free(j, _) if j == id));
            let ty = self.type_of_free(f);
            let sort = self.sort_of(&ty)?;
            if !shown && !self.same_level(&sort, &Level::zero())? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// For a type with one possible proof: that proof, if it proves what `major`
    /// does. `h : Eq A a b` is `refl` only where a and b are the same.
    fn the_one_proof(&mut self, r: &Recursor, major: &Term) -> Res<Option<Term>> {
        if !r.one_proof || major.has_hole() {
            return Ok(None);
        }
        let proof = self.look(|c| {
            let ty = c.type_of(major)?;
            let ty = c.whnf(&ty)?;
            let (head, args) = ty.spine();
            let Node::Const(_, levels) = head.node() else { return Ok(None) };
            let constructor = Term::new(Node::Const(r.rules[0].constructor.clone(), levels.clone()));
            let proof = constructor.apps(args[..r.params].iter().copied());
            let proves = c.type_of(&proof)?;
            Ok(c.equal(&proves, &ty)?.then_some(proof))
        });
        Ok(proof?.flatten())
    }

    /// Which rule fits a value, and the fields that the rule gets.
    fn case<'r>(&mut self, r: &'r Recursor, major: &Term) -> Res<Option<(&'r Rule, Vec<Term>)>> {
        if let Node::Num(t, n) = major.node() {
            let Some((made_by, inside)) = self.open_number(t, n)? else { return Ok(None) };
            let rule = r.rules.iter().find(|rule| rule.constructor == made_by);
            return Ok(rule.map(|rule| (rule, inside.into_iter().collect())));
        }
        let (head, args) = major.spine();
        if let Node::Const(made_by, _) = head.node() {
            let fits = |rule: &&Rule| rule.constructor == *made_by && rule.params + rule.fields == args.len();
            if let Some(rule) = r.rules.iter().find(fits) {
                return Ok(Some((rule, args[rule.params..].iter().map(|t| (*t).clone()).collect())));
            }
        }
        let [only] = &r.rules[..] else { return Ok(None) };
        Ok(self.parts(&only.constructor, major)?.map(|parts| (only, parts)))
    }

    /// One step of a part or recursor at the head, whose argument is a constructor.
    pub(super) fn iota(&mut self, t: &Term) -> Res<Option<Term>> {
        let (head, args) = t.spine();
        if let Node::Part(of, i, whole) = head.node() {
            return Ok(self.take(of, *i, whole)?.map(|t| t.apps(args)));
        }
        let Node::Const(name, levels) = head.node() else { return Ok(None) };
        let Some(decl) = self.env.get(name) else { return Ok(None) };
        let Some(r) = &decl.recursor else { return Ok(None) };
        let Some(major) = args.get(r.major) else { return Ok(None) };
        self.tick()?;
        let major = match self.the_one_proof(r, major)? {
            Some(proof) => proof,
            None => self.whnf(major)?,
        };
        let Some((rule, parts)) = self.case(r, &major)? else { return Ok(None) };
        // Parameters, motives and minors come from the recursor, not from the major.
        let rule = self.with_levels(&rule.result, &decl.levels, levels)?;
        let done = rule
            .apps(args[..r.shared].iter().copied())
            .apps(&parts)
            .apps(args[r.major + 1..].iter().copied());
        Ok(Some(done))
    }
}
