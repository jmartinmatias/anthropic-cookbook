//! `auto`: tries the other steps on its own, and keeps what leads to a proof.
use super::*;

/// What `auto` may spend on one goal, and how many steps it puts on top of each other.
const AUTO_BUDGET: u64 = 150_000;
const AUTO_DEPTH: u32 = 6;

/// One thing that `auto` can try.
enum Way {
    Take,
    /// Takes apart a variable that has one form at most, such as a proof of `And`.
    Open(u32),
    Use(Source),
    Constructor(Rc<str>),
    Rewrite(Source, bool),
    Split(u32),
    /// Nothing is left to show where `False` holds.
    Absurd(Source),
}

#[derive(Clone, Copy)]
enum Source {
    Var(u32),
    Words(u32),
}

/// A goal for `auto`.
#[derive(Clone)]
struct Task {
    m: u32,
    /// How many steps on top of each other it may take.
    depth: u32,
    /// The goals that led to this one. One of them again would be a step back.
    before: Vec<Term>,
}

struct Search<'a> {
    at: Turn,
    facts: &'a [u32],
    /// How many equations waited before.
    waiting: usize,
}

impl Checker<'_> {
    /// None if it found a proof, and otherwise why not.
    pub(super) fn auto(&mut self, g: &Open, facts: &[u32], at: Turn) -> Res<Option<Gap>> {
        // A fact that can't be read is a mistake, not a dead end.
        self.inside(g.m, at, |c, _| {
            for w in facts {
                let before = c.save();
                c.read_whole(*w)?;
                c.restore(&before);
            }
            Ok(())
        })?;
        let how = Search { at, facts, waiting: self.waiting() };
        let found = self.within(AUTO_BUDGET, |c| {
            let before = c.save();
            for depth in 0..=AUTO_DEPTH {
                if c.prove(&[Task { m: g.m, depth, before: vec![] }], &how)? {
                    return Ok(true);
                }
                c.restore(&before);
            }
            Ok(false)
        })?;
        Ok(match found {
            Some(true) => None,
            Some(false) => Some(Gap::NotFound),
            None => Some(Gap::Spent),
        })
    }

    /// Shows all of these goals, each with so many steps on top of each other. What was
    /// tried for one is taken back if it leaves another one without a proof.
    fn prove(&mut self, todo: &[Task], how: &Search) -> Res<bool> {
        self.tick()?;
        if self.attempt(Self::follow)?.is_none() {
            return Ok(false);
        }
        let mut open: Vec<Task> = todo.iter().filter(|t| self.is_open(t.m)).cloned().collect();
        if open.is_empty() {
            while self.waiting() > how.waiting && self.guess_one(&[true])? {}
            return Ok(self.waiting() <= how.waiting);
        }
        // Data is never made up. It is found on the way to a proof, or not at all.
        let mut next = None;
        for (i, t) in open.iter().enumerate() {
            let is_prop = self.tried(|c| c.inside(t.m, how.at, |c, goal| c.is_prop(goal)))?;
            if is_prop == Some(Some(true)) {
                next = Some(i);
                break;
            }
        }
        let Some(i) = next else { return Ok(false) };
        let Task { m, depth, mut before } = open.remove(i);
        let goal = self.wanted(m)?;
        for g in &before {
            if self.identical(g, &goal)? {
                return Ok(false);
            }
        }
        before.push(goal);
        let ways = self.tried(|c| c.inside(m, how.at, |c, goal| c.ways(goal, how)))?.unwrap_or_default();
        for way in ways {
            // These lose nothing, so there is no need to try anything else.
            let safe = matches!(way, Way::Take | Way::Open(_));
            if depth == 0 && !matches!(way, Way::Take | Way::Open(_) | Way::Use(_) | Way::Constructor(_)) {
                continue;
            }
            let start = self.save();
            let new = self.tried(|c| c.inside(m, how.at, |c, goal| c.go(m, &way, goal)))?;
            // At the end, only what leaves nothing open will do.
            if let Some(new) = new.filter(|new| safe || depth > 0 || new.is_empty()) {
                let depth = if safe { depth } else { depth.saturating_sub(1) };
                // With other variables in sight, the same words are another goal.
                let same = matches!(way, Way::Use(_) | Way::Constructor(_) | Way::Rewrite(..));
                let before = if same { before.clone() } else { vec![] };
                let new = new.iter().map(|g| Task { m: g.m, depth, before: before.clone() });
                let next: Vec<Task> = new.chain(open.iter().cloned()).collect();
                if self.prove(&next, how)? {
                    return Ok(true);
                }
            }
            self.restore(&start);
            if safe {
                return Ok(false);
            }
        }
        Ok(false)
    }

    /// What could show this goal, the most promising first.
    fn ways(&mut self, goal: &Term, how: &Search) -> Res<Vec<Way>> {
        let shape = self.whnf(goal)?;
        if matches!(shape.node(), Node::Pi(..)) {
            return Ok(vec![Way::Take]);
        }
        let (mut uses, mut rewrites, mut cases, mut absurd) = (vec![], vec![], vec![], vec![]);
        let wanted = shape.spine().0.clone();
        for i in 0..self.ctx.len() as u32 {
            let ty = self.infer(&var(i))?;
            let ty = self.settled(&ty)?;
            if self.tried(|c| c.is_prop(&ty))? != Some(Some(true)) {
                continue;
            }
            let (inputs, last) = self.conclusion(&ty)?;
            let (head, args) = last.spine();
            let Node::Const(name, _) = head.node() else {
                uses.push(Way::Use(Source::Var(i)));
                continue;
            };
            let forms = self.forms(name, args.len());
            match forms {
                Some(0) if inputs == 0 => return Ok(vec![Way::Open(i)]),
                Some(1) if inputs == 0 => return Ok(vec![Way::Open(i)]),
                Some(0) => absurd.push(Way::Absurd(Source::Var(i))),
                Some(_) if inputs == 0 => cases.push(Way::Split(i)),
                _ => {}
            }
            if !self.differ(head, &wanted) {
                uses.push(Way::Use(Source::Var(i)));
            }
            if args.len() == 3 && self.is_equality(name)? {
                rewrites.push(Way::Rewrite(Source::Var(i), false));
                rewrites.push(Way::Rewrite(Source::Var(i), true));
            }
        }
        if let Node::Const(d, _) = wanted.node() {
            let all = self.constructors(d);
            uses.extend(all.into_iter().map(Way::Constructor));
        }
        let facts = || how.facts.iter().map(|w| Source::Words(*w));
        uses.extend(facts().map(Way::Use));
        uses.extend(rewrites);
        uses.extend(facts().map(|f| Way::Rewrite(f, false)));
        uses.extend(cases);
        uses.extend(absurd);
        uses.extend(facts().map(Way::Absurd));
        Ok(uses)
    }

    fn go(&mut self, m: u32, way: &Way, goal: &Term) -> Res<Vec<Open>> {
        let g = Open { m, name: "main".into(), new: (0, 0), aside: false };
        match way {
            Way::Take => Ok(vec![self.take_inputs(&g, goal, &[])?]),
            Way::Open(i) | Way::Split(i) => {
                let ty = self.infer(&var(*i))?;
                let ty = self.whnf(&ty)?;
                let ty = self.settled(&ty)?;
                self.split(m, &var(*i), &ty, goal)
            }
            Way::Use(Source::Var(i)) => self.give(m, &var(*i), goal, vec![], &[]),
            Way::Use(Source::Words(w)) => {
                let (t, holes, scripts) = self.read(*w)?;
                self.give(m, &t, goal, holes, &scripts)
            }
            Way::Constructor(c) => {
                let shape = self.whnf(goal)?;
                let (head, args) = shape.spine();
                let Node::Const(name, levels) = head.node() else { return Err(self.reject("internal", None, None)) };
                let params = self.env.decls[name].family.as_ref().map_or(0, |f| f.params);
                let t = Term::new(Node::Const(c.clone(), levels.clone())).apps(args[..params].iter().copied());
                self.give(m, &t, goal, vec![], &[])
            }
            Way::Rewrite(s, back) => {
                let (t, ty, new) = self.source(*s)?;
                if let (_, [_, a, b]) = (ty.spine().0, &ty.spine().1[..]) {
                    let (from, to) = if *back { (b, a) } else { (a, b) };
                    if self.has_in_it(to, from)? {
                        // This could go on forever, as from `n` to `add 0 n`.
                        return Err(self.reject("nothing-to-rewrite", None, None));
                    }
                }
                let mut all = vec![self.rewrite(&g, &t, &ty, *back, goal)?];
                all.extend(new);
                Ok(all)
            }
            Way::Absurd(s) => {
                let (t, ty, mut new) = self.source(*s)?;
                let name = head_name(ty.spine().0);
                if self.forms(&name, ty.spine().1.len()) != Some(0) {
                    return Err(self.reject("nothing-to-split", None, None));
                }
                new.extend(self.split(m, &t, &ty, goal)?);
                Ok(new)
            }
        }
    }

    fn source(&mut self, s: Source) -> Res<(Term, Term, Vec<Open>)> {
        match s {
            Source::Words(w) => self.read_whole(w),
            Source::Var(i) => {
                let ty = self.infer(&var(i))?;
                let (t, ty, new) = self.saturate(&var(i), &ty)?;
                Ok((t, self.settled(&ty)?, in_order(self, new)?))
            }
        }
    }

    /// Is `part` in `t`, letter for letter?
    fn has_in_it(&mut self, t: &Term, part: &Term) -> Res<bool> {
        if self.identical(t, part)? {
            return Ok(true);
        }
        Ok(match t.node() {
            Node::App(a, b) => self.has_in_it(a, part)? || self.has_in_it(b, part)?,
            Node::Part(_, _, a) => self.has_in_it(a, part)?,
            _ => false,
        })
    }

    /// How many inputs a type has, and what is at its end.
    fn conclusion(&mut self, ty: &Term) -> Res<(u32, Term)> {
        let ty = match ty.spine().0.node() {
            Node::Const(c, _) if self.env.get(c).is_some_and(|d| d.kind == Kind::Def) => self.whnf(ty)?,
            Node::Let(..) => self.whnf(ty)?,
            _ => ty.clone(),
        };
        let Node::Pi(x, dom, cod) = ty.node() else { return Ok((0, ty)) };
        let (n, last) = self.under(x, dom, |c| c.conclusion(cod))?;
        Ok((n + 1, last))
    }

    /// Two data types are never the same.
    fn differ(&self, a: &Term, b: &Term) -> bool {
        let data = |t: &Term| match t.node() {
            Node::Const(c, _) if self.env.get(c).is_some_and(|d| d.kind == Kind::Data) => Some(c.clone()),
            _ => None,
        };
        data(a).zip(data(b)).is_some_and(|(a, b)| a != b)
    }

    /// How many forms a proof of this statement can have, if it is worth a look: it has
    /// no indices, and doesn't hold itself.
    fn forms(&self, name: &str, args: usize) -> Option<usize> {
        let d = self.env.get(name)?;
        let r = self.env.get(&format!("{name}.rec"))?.recursor.as_ref()?;
        let family = d.family.as_ref()?;
        let all = family.constructors(name);
        let holds_itself = all.iter().any(|c| {
            let (mut found, mut ty) = (false, &self.env.decls[c].ty);
            while let Node::Pi(_, dom, cod) = ty.node() {
                dom.visit(&mut |n| found |= n.name().is_some_and(|x| family.names().any(|t| t == x)));
                ty = cod;
            }
            found
        });
        (r.params == args && r.major == r.shared && !holds_itself).then_some(all.len())
    }

    fn constructors(&self, name: &str) -> Vec<Rc<str>> {
        let family = self.env.get(name).and_then(|d| d.family.as_ref());
        family.map_or(vec![], |f| f.constructors(name).to_vec())
    }
}
