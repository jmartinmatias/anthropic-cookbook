//! Data types: `data Nat : Type | zero : Nat | succ : Nat -> Nat`.
//!
//! From the constructors, the kernel makes the type's recursor, which is both
//! how to compute with it and how to do induction on it. A wrong rule here
//! would prove false things, so there are four guards:
//!   - positivity: a constructor can't take a function *from* the type;
//!   - size: a field's type fits in the universe of the data type;
//!   - a proof that there is one of several cases can't be used to make data;
//!   - the finished recursor and its computation rules are type-checked again.
use super::*;

pub struct DataDecl<'a> {
    pub name: &'a str,
    pub levels: &'a [Rc<str>],
    /// How many of the leading arguments are the same in every constructor.
    pub params: usize,
    pub ty: &'a Term,
    /// Full names, such as `Nat.succ`, and types that start with the parameters.
    pub constructors: &'a [(Rc<str>, Term)],
}

/// How `T.rec params motive minors indices major` computes.
pub(super) struct Recursor {
    params: usize,
    pub(super) major: usize,
    /// For each constructor its name, its number of fields, and
    /// `fun params motive minors fields => ...`.
    pub(super) rules: Vec<(Rc<str>, usize, Term)>,
    /// A statement with one constructor and no fields, such as `Eq`. All its
    /// proofs equal that constructor, so a proof need not be computed.
    one_proof: bool,
}

/// An argument of a constructor that holds the type itself: `(xs) -> T params indices`.
struct Inner {
    field: usize,
    xs: Vec<Term>,
    indices: Vec<Term>,
}

struct Built {
    name: Rc<str>,
    fields: Vec<Term>,
    inner: Vec<Inner>,
    /// The indices of what it builds.
    indices: Vec<Term>,
}

struct Plan {
    levels: Vec<Rc<str>>,
    ty: Term,
    recursor: Recursor,
    record: Option<Rc<record::Record>>,
    /// The type that each rule must turn out to have.
    rule_types: Vec<Term>,
}

type Binder = fn(Rc<str>, Term, Term) -> Node;

impl Env {
    /// Checks a data type and admits it with its constructors and recursor, or
    /// admits nothing.
    pub fn add_data(&mut self, d: &DataDecl, budget: u64) -> Result<u64, Failure> {
        let rec: Rc<str> = format!("{}.rec", d.name).into();
        let mut names = vec![Rc::from(d.name), rec.clone()];
        names.extend(d.constructors.iter().map(|(n, _)| n.clone()));
        let c = Checker::new(self, d.levels, budget);
        if !distinct(&names) || names.iter().any(|n| self.decls.contains_key(n)) {
            return Err(c.reject("name-taken", None, None));
        }
        if !distinct(d.levels) {
            return Err(c.reject("malformed-declaration", None, None));
        }
        let result = self.stage_data(d, &rec, budget);
        if result.is_err() {
            for n in &names {
                self.decls.remove(n);
            }
        }
        result
    }

    fn stage_data(&mut self, d: &DataDecl, rec: &str, budget: u64) -> Result<u64, Failure> {
        let (ty, _) = self.solve(d.levels, d.ty, None, budget)?;
        let mut steps = self.add_part(d.name, Kind::Data, d.levels, &ty, vec!["type"], budget)?;

        let mut constructors = vec![];
        for (i, (_, cty)) in d.constructors.iter().enumerate() {
            let at = place(i);
            let (cty, _) = self.solve(d.levels, cty, None, budget).map_err(|f| relocate(f, &at))?;
            steps += self.is_sound(d.levels, &cty, at, budget)?;
            constructors.push(cty);
        }
        let mut c = Checker::new(self, d.levels, budget);
        let plan = c.plan(d, &ty, &constructors)?;
        steps += c.steps;

        let Plan { levels, ty: rec_ty, recursor, record, rule_types } = plan;
        for ((name, _), cty) in d.constructors.iter().zip(&constructors) {
            self.insert(name, Decl { record: record.clone(), ..Decl::new(Kind::Constructor, d.levels, cty) });
        }
        self.decls.get_mut(d.name).unwrap().record = record;
        let recursor = Rc::new(recursor);
        let decl = Decl::new(Kind::Recursor, &levels, &rec_ty);
        self.insert(rec, Decl { recursor: Some(recursor.clone()), ..decl });

        let mut c = Checker::new(self, &levels, budget);
        c.recheck(&rec_ty, &recursor, &rule_types).map_err(|f| match f {
            Failure::Rejected(r) => Failure::Rejected(Box::new(Reason { code: "internal", ..*r })),
            f => f,
        })?;
        steps += c.steps;

        let assumptions = self.assumptions([&ty].into_iter().chain(&constructors));
        for name in d.constructors.iter().map(|(n, _)| &**n).chain([d.name, rec]) {
            self.decls.get_mut(name).unwrap().assumptions = assumptions.clone();
        }
        self.mark_numbers(d);
        Ok(steps)
    }

    fn add_part(
        &mut self,
        name: &str,
        kind: Kind,
        levels: &[Rc<str>],
        ty: &Term,
        at: Path,
        budget: u64,
    ) -> Result<u64, Failure> {
        let steps = self.is_sound(levels, ty, at, budget)?;
        self.insert(name, Decl::new(kind, levels, ty));
        Ok(steps)
    }

    /// Is it a type, with nothing left open?
    fn is_sound(&self, levels: &[Rc<str>], ty: &Term, at: Path, budget: u64) -> Result<u64, Failure> {
        let mut c = Checker::new(self, levels, budget);
        c.path = at;
        c.statement(ty, false)?;
        if !c.goals.is_empty() {
            return Err(Failure::Incomplete(c.goals));
        }
        if ty.has_hole() {
            return Err(c.reject("hole-left", None, None));
        }
        Ok(c.steps)
    }
}

/// The path of constructor `i`: `constructor`, then `next` i times.
fn place(i: usize) -> Path {
    let mut p = vec!["constructor"];
    p.resize(i + 1, "next");
    p
}

/// `solve` calls what it looks at `type`. Here that is a constructor's type.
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
    /// The last guard: judges the finished recursor like any other text. Only a
    /// mistake in `plan` can fail here.
    fn recheck(&mut self, ty: &Term, recursor: &Recursor, rule_types: &[Term]) -> Res<()> {
        self.statement(ty, false)?;
        for ((_, _, rule), wanted) in recursor.rules.iter().zip(rule_types) {
            self.statement(wanted, false)?;
            let found = self.infer(rule)?;
            if !self.equal(&found, wanted)? {
                return Err(self.reject("internal", Some(wanted.clone()), Some(found)));
            }
        }
        Ok(())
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
        let rest = self.instantiate(cod, &x, 0)?;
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

    /// `(x : A) -> (y : B) -> body`, or the same with `fun`, for variables x, y.
    fn bind(&mut self, make: Binder, vars: &[&[Term]], body: Term) -> Res<Term> {
        let mut body = body;
        for x in vars.iter().flat_map(|v| v.iter()).rev() {
            let Node::Free(i, name) = x.node() else { unreachable!("only for variables") };
            body = Term::new(make(name.clone(), self.type_of_free(x), self.close(&body, *i, 0)?));
        }
        Ok(body)
    }

    /// Turns variable `id` into the one bound `depth` binders out.
    fn close(&mut self, t: &Term, id: u32, depth: u32) -> Res<Term> {
        self.tick()?;
        Ok(Term::new(match t.node() {
            Node::Free(i, _) if *i == id => Node::Var(depth),
            Node::App(f, a) => Node::App(self.close(f, id, depth)?, self.close(a, id, depth)?),
            Node::Lam(x, a, b) => {
                Node::Lam(x.clone(), self.close(a, id, depth)?, self.close(b, id, depth + 1)?)
            }
            Node::Pi(x, a, b) => {
                Node::Pi(x.clone(), self.close(a, id, depth)?, self.close(b, id, depth + 1)?)
            }
            Node::Part(of, i, a) => Node::Part(of.clone(), *i, self.close(a, id, depth)?),
            _ => return Ok(t.clone()),
        }))
    }

    fn plan(&mut self, d: &DataDecl, ty: &Term, constructors: &[Term]) -> Res<Plan> {
        self.path = vec!["type"];
        let (mut params, mut indices, mut rest) = (vec![], vec![], ty.clone());
        while params.len() < d.params {
            let Some((x, next)) = self.open_written(&rest)? else {
                return Err(self.reject("malformed-declaration", None, None));
            };
            params.push(x);
            rest = next;
        }
        while let Some((x, next)) = self.open(&rest)? {
            indices.push(x);
            rest = next;
        }
        let end = self.whnf(&rest)?;
        let Node::Sort(level) = end.node() else {
            return Err(self.reject("not-a-data-type", None, Some(end)));
        };
        let own: Rc<[Level]> = d.levels.iter().map(|l| Level::param(l)).collect();
        let this = Term::new(Node::Const(d.name.into(), own.clone())).apps(&params);
        let data = Subject { name: d.name, this: &this, params: &params, indices: indices.len() };

        let mut built = vec![];
        for (i, (name, _)) in d.constructors.iter().enumerate() {
            self.path = place(i);
            built.push(self.constructor(&data, level, name, &constructors[i])?);
        }
        self.path = vec!["type"];

        // A proof in Prop doesn't say which case holds, or by what witness. So
        // it may make data only if nothing would be learned from looking.
        let large = level.never_zero()
            || match &built[..] {
                [] => true,
                [only] => self.gives_nothing_away(only)?,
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

        // motive : (indices) -> (t : T params indices) -> Sort v
        let major = self.fresh("t".into(), this.clone().apps(&indices));
        let major = [major];
        let goal = Term::new(Node::Sort(goal_level));
        let motive = self.bind(Node::Pi, &[&indices, &major], goal)?;
        let motive = [self.fresh("motive".into(), motive)];
        let says = |indices: &[Term], t: Term| Term::app(motive[0].clone().apps(indices), t);

        // For each constructor: what holds of its parts gives that it holds of the whole.
        let (mut minors, mut hyps) = (vec![], vec![]);
        for b in &built {
            let mut mine = vec![];
            for r in &b.inner {
                let part = &b.fields[r.field];
                let ty = says(&r.indices, part.clone().apps(&r.xs));
                let ty = self.bind(Node::Pi, &[&r.xs], ty)?;
                let Node::Free(_, name) = part.node() else { unreachable!() };
                let name = if &**name == "_" { "ih".into() } else { format!("{name}_ih").into() };
                mine.push(self.fresh(name, ty));
            }
            let ty = says(&b.indices, whole(b, &own, &params));
            let ty = self.bind(Node::Pi, &[&b.fields, &mine], ty)?;
            let short = b.name.rsplit('.').next().unwrap_or("case");
            minors.push(self.fresh(short.into(), ty));
            hyps.push(mine);
        }

        let conclusion = says(&indices, major[0].clone());
        let groups: [&[Term]; 5] = [&params, &motive, &minors, &indices, &major];
        let rec_ty = self.bind(Node::Pi, &groups, conclusion)?;

        // T.rec .. (c params fields) ~> minor fields (T.rec .. on each inner part)
        let rec_levels = levels.iter().map(|l| Level::param(l)).collect();
        let rec = Term::new(Node::Const(format!("{}.rec", d.name).into(), rec_levels));
        let rec = rec.apps(&params).apps(&motive).apps(&minors);
        let (mut rules, mut rule_types) = (vec![], vec![]);
        for (b, minor) in built.iter().zip(&minors) {
            let mut body = minor.clone().apps(&b.fields);
            for r in &b.inner {
                let part = b.fields[r.field].clone().apps(&r.xs);
                let again = Term::app(rec.clone().apps(&r.indices), part);
                body = Term::app(body, self.bind(Node::Lam, &[&r.xs], again)?);
            }
            let groups: [&[Term]; 4] = [&params, &motive, &minors, &b.fields];
            let body = self.bind(Node::Lam, &groups, body)?;
            rules.push((b.name.clone(), b.fields.len(), body));
            let ty = says(&b.indices, whole(b, &own, &params));
            rule_types.push(self.bind(Node::Pi, &groups, ty)?);
        }
        let major = params.len() + 1 + minors.len() + indices.len();
        let one_proof = level.is_zero() && matches!(&built[..], [b] if b.fields.is_empty());
        let recursor = Recursor { params: params.len(), major, rules, one_proof };
        let record = match &built[..] {
            [only] if indices.is_empty() => Some(Rc::new(record::Record {
                of: d.name.into(),
                constructor: only.name.clone(),
                params: params.len(),
                fields: only.fields.len(),
                recursive: only.fields.iter().any(|f| self.type_of_free(f).mentions(d.name)),
            })),
            _ => None,
        };
        Ok(Plan { levels, ty: rec_ty, recursor, record, rule_types })
    }

    fn constructor(&mut self, data: &Subject, level: &Level, name: &Rc<str>, ty: &Term) -> Res<Built> {
        let mut rest = ty.clone();
        for p in data.params {
            let wanted = self.type_of_free(p);
            let Node::Pi(_, dom, cod) = rest.node() else {
                return Err(self.reject("malformed-declaration", None, None));
            };
            if !self.equal(dom, &wanted)? {
                return Err(self.reject("malformed-declaration", Some(wanted), Some(dom.clone())));
            }
            rest = self.instantiate(cod, p, 0)?;
            self.path.push("codomain");
        }
        let (mut fields, mut inner) = (vec![], vec![]);
        while let Some((x, next)) = self.open_written(&rest)? {
            let dom = self.type_of_free(&x);
            let sort = self.sort_of(&dom)?;
            // Prop may speak about anything. A bigger universe holds only what fits.
            if !level.is_zero() && !self.spending(|fuel| sort.at_most(level, fuel))? {
                let (want, got) = (Node::Sort(level.clone()), Node::Sort(sort));
                return Err(self.reject("universe-too-small", Some(Term::new(want)), Some(Term::new(got))));
            }
            if let Some((xs, indices)) = self.inner(data, &dom)? {
                inner.push(Inner { field: fields.len(), xs, indices });
            }
            fields.push(x);
            rest = next;
            self.path.push("codomain");
        }
        match self.is_this(data, &rest)? {
            Some(indices) => Ok(Built { name: name.clone(), fields, inner, indices }),
            None => Err(self.reject("wrong-result", Some(data.this.clone()), Some(rest))),
        }
    }

    /// Looks for the type inside a field's type. The only place it may have is
    /// at the end: `(xs) -> T params indices`, with no T in xs.
    fn inner(&mut self, data: &Subject, dom: &Term) -> Res<Option<(Vec<Term>, Vec<Term>)>> {
        if !dom.mentions(data.name) {
            return Ok(None);
        }
        let (mut xs, mut rest) = (vec![], dom.clone());
        while let Some((x, next)) = self.open(&rest)? {
            if self.type_of_free(&x).mentions(data.name) {
                return Err(self.reject("not-positive", None, Some(dom.clone())));
            }
            xs.push(x);
            rest = next;
        }
        let end = self.whnf(&rest)?;
        if !end.mentions(data.name) {
            return Ok(None); // it was only in a part that computes away
        }
        match self.is_this(data, &end)? {
            Some(indices) => Ok(Some((xs, indices))),
            None => Err(self.reject("not-positive", None, Some(dom.clone()))),
        }
    }

    /// If `t` is `T params indices` for these very parameters: the indices.
    fn is_this(&mut self, data: &Subject, t: &Term) -> Res<Option<Vec<Term>>> {
        let (head, args) = t.spine();
        let (own, _) = data.this.spine();
        let n = data.params.len();
        let (Node::Const(a, ls), Node::Const(b, ms)) = (head.node(), own.node()) else {
            return Ok(None);
        };
        if a != b || ls != ms || args.len() != n + data.indices {
            return Ok(None);
        }
        for (arg, p) in args.iter().zip(data.params) {
            // The same variable, not just an equal one: any two proofs are equal.
            if !matches!((arg.node(), p.node()), (Node::Free(i, _), Node::Free(j, _)) if i == j) {
                return Ok(None);
            }
        }
        if args[n..].iter().any(|i| i.mentions(data.name)) {
            return Ok(None);
        }
        Ok(Some(args[n..].iter().map(|t| (*t).clone()).collect()))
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
        let ty = self.type_of(major)?;
        let ty = self.whnf(&ty)?;
        let (head, args) = ty.spine();
        let Node::Const(_, levels) = head.node() else { return Ok(None) };
        let constructor = Term::new(Node::Const(r.rules[0].0.clone(), levels.clone()));
        let proof = constructor.apps(args[..r.params].iter().copied());
        let proves = self.type_of(&proof)?;
        Ok(self.equal(&proves, &ty)?.then_some(proof))
    }

    /// Which rule fits a value, and the fields that the rule gets.
    fn case<'r>(&mut self, r: &'r Recursor, major: &Term) -> Res<Option<(&'r Term, Vec<Term>)>> {
        let (made_by, parts) = match (major.node(), major.spine()) {
            (Node::Num(t, n), _) => match self.open_number(t, n)? {
                Some((c, inside)) => (c, inside.into_iter().collect()),
                None => return Ok(None),
            },
            (_, (head, args)) => match head.node() {
                Node::Const(c, _) => (c.clone(), args.into_iter().skip(r.params).cloned().collect::<Vec<_>>()),
                _ => ("".into(), vec![]),
            },
        };
        if let Some((_, _, rule)) = r.rules.iter().find(|(c, n, _)| *c == made_by && *n == parts.len()) {
            return Ok(Some((rule, parts)));
        }
        let [(only, _, rule)] = &r.rules[..] else { return Ok(None) };
        Ok(self.parts(only, major)?.map(|parts| (rule, parts)))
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
        // Parameters, motive and minors come from the recursor, not from the major.
        let shared = r.params + 1 + r.rules.len();
        let rule = self.with_levels(rule, &decl.levels, levels)?;
        let done = rule
            .apps(args[..shared].iter().copied())
            .apps(&parts)
            .apps(args[r.major + 1..].iter().copied());
        Ok(Some(done))
    }
}

/// What the checks of a constructor need to know about the data type.
struct Subject<'a> {
    name: &'a str,
    /// `T params`
    this: &'a Term,
    params: &'a [Term],
    indices: usize,
}

/// The value that a constructor builds: `c params fields`.
fn whole(b: &Built, own: &Rc<[Level]>, params: &[Term]) -> Term {
    Term::new(Node::Const(b.name.clone(), own.clone())).apps(params).apps(&b.fields)
}
