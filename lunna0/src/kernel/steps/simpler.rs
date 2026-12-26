//! A simpler form for goals, so that what an author reads is what they would write.
//! Recursive functions are computed where it is clear which case holds, and what is left
//! is written as calls again: `add 0 (succ k)` becomes `succ (add 0 k)`, and not the
//! recursor that `add` is made of. Where that leads nowhere, the call stays as it is.
use super::*;

/// What it may cost to show a goal in a simpler form.
const SIMPLER_BUDGET: u64 = 20_000;
/// Up to here, a number is opened to compute a recursive function: `add n 1` is `succ n`.
const SMALL: u64 = 1;

impl Checker<'_> {
    pub(super) fn simpler(&mut self, t: &Term) -> Res<Term> {
        self.simpler_form(t, true)
    }

    /// The same, but calls are opened wherever that is possible. `sub 0 (succ n)` then
    /// has `sub 0 n` in it, which may be just what an equation is about.
    pub(super) fn opened_form(&mut self, t: &Term) -> Res<Term> {
        self.simpler_form(t, false)
    }

    fn simpler_form(&mut self, t: &Term, short: bool) -> Res<Term> {
        let t = self.settled(t)?;
        let done = self.within(SIMPLER_BUDGET, |c| c.simplify(&t, short))?;
        Ok(done.unwrap_or(t))
    }

    fn simplify(&mut self, t: &Term, short: bool) -> Res<Term> {
        self.tick()?;
        let t = &self.beta_with(t, false)?;
        Ok(match t.node() {
            Node::Lam(x, d, b) => {
                let d = self.simplify(d, short)?;
                let b = self.under(x, &d, |c| c.simplify(b, short))?;
                Term::new(Node::Lam(x.clone(), d, b))
            }
            Node::Pi(x, d, b) => {
                let d = self.simplify(d, short)?;
                let b = self.under(x, &d, |c| c.simplify(b, short))?;
                Term::new(Node::Pi(x.clone(), d, b))
            }
            Node::Let(x, ty, value, b) => {
                let (ty, value) = (self.simplify(ty, short)?, self.simplify(value, short)?);
                let b = self.under_let(x, &ty, &value, |c| c.simplify(b, short))?;
                Term::new(Node::Let(x.clone(), ty, value, b))
            }
            Node::Part(of, i, a) => {
                let a = self.simplify(a, short)?;
                Term::new(Node::Part(of.clone(), *i, a))
            }
            Node::App(..) => {
                let (head, args) = t.spine();
                let mut done = if matches!(head.node(), Node::Part(..)) { self.simplify(head, short)? } else { head.clone() };
                for a in args {
                    let a = self.simplify(a, short)?;
                    done = Term::app(done, a);
                }
                match self.computed(&done)? {
                    Some(next) => {
                        let next = self.simplify(&next, short)?;
                        if short && self.leads_nowhere(&done, &next) { done } else { next }
                    }
                    None => done,
                }
            }
            _ => t.clone(),
        })
    }

    /// Has a call become a recursor that waits for a variable, or for the same function
    /// again? Then the call says as much, and is what an equation would be about. If it
    /// waits for something else, that is worth to be seen: one can split it.
    fn leads_nowhere(&self, call: &Term, next: &Term) -> bool {
        let (Node::Const(f, _), (rec, args)) = (call.spine().0.node(), next.spine()) else { return false };
        let Node::Const(rec, _) = rec.node() else { return false };
        let major = |name: &str| self.env.get(name).and_then(|d| d.recursor.as_ref()).map(|r| r.major);
        let Some(waits_for) = major(rec).filter(|_| major(f).is_none()).and_then(|i| args.get(i)) else { return false };
        match waits_for.spine().0.node() {
            Node::Var(_) | Node::Free(..) => true,
            Node::Const(c, _) => c == f,
            _ => false,
        }
    }

    /// One step for a call whose case is clear.
    fn computed(&mut self, t: &Term) -> Res<Option<Term>> {
        if let Some(n) = self.fast(t)? {
            return Ok(Some(n));
        }
        let (head, args) = t.spine();
        let Node::Const(name, levels) = head.node() else { return Ok(None) };
        let env = self.env;
        let Some(d) = env.get(name) else { return Ok(None) };
        if let Some(r) = &d.recursor {
            return if args.get(r.major).is_some_and(|a| self.is_clear(a)) { self.iota(t) } else { Ok(None) };
        }
        let Some(value) = &d.value else { return Ok(None) };
        // fun x y => T.rec ... y ...
        let (mut body, mut n) = (value, 0);
        while let Node::Lam(_, _, b) = body.node() {
            (body, n) = (b, n + 1);
        }
        let (rec, inner) = body.spine();
        let Node::Const(rec, _) = rec.node() else { return Ok(None) };
        let Some(r) = env.get(rec).and_then(|d| d.recursor.as_ref()) else { return Ok(None) };
        if args.len() < n || inner.len() <= r.major {
            return Ok(None);
        }
        // Which argument each input of the recursor is that changes from call to call.
        let mut changes = vec![];
        for a in &inner[r.shared..] {
            match a.node() {
                Node::Var(i) if (*i as usize) < n && !changes.contains(&(n - 1 - *i as usize)) => changes.push(n - 1 - *i as usize),
                _ => return Ok(None),
            }
        }
        if !self.is_clear(args[changes[r.major - r.shared]]) {
            return Ok(None);
        }
        for a in &inner[..r.shared] {
            for p in &changes {
                if self.uses(a, (n - 1 - p) as u32)? {
                    return Ok(None);
                }
            }
        }
        let body = self.with_levels(body, &d.levels, levels)?;
        let first: Vec<Term> = args[..n].iter().map(|a| (*a).clone()).collect();
        let opened = self.instantiate(&body, &first, 0)?;
        let Some(next) = self.iota(&opened)? else { return Ok(None) };
        let next = self.beta_with(&next, false)?;
        let call = Call { rec: opened.clone(), shared: r.shared, function: head.clone(), args: first, changes };
        let Some(next) = self.folded(&next, &call, 0)? else { return Ok(None) };
        Ok(Some(next.apps(args[n..].iter().copied())))
    }

    /// Is this a constructor, or a small number?
    fn is_clear(&self, t: &Term) -> bool {
        match t.spine().0.node() {
            Node::Const(c, _) => self.env.get(c).is_some_and(|d| d.kind == Kind::Constructor),
            Node::Num(_, n) => n.sub(&Number::small(SMALL)).is_zero(),
            _ => false,
        }
    }

    /// `t` with each inner call of the recursor written as a call of the function. None
    /// if there is one that can't be.
    fn folded(&mut self, t: &Term, call: &Call, depth: u32) -> Res<Option<Term>> {
        self.tick()?;
        let (head, args) = t.spine();
        let (rec, inner) = call.rec.spine();
        let mut all = vec![];
        for a in &args {
            let Some(a) = self.folded(a, call, depth)? else { return Ok(None) };
            all.push(a);
        }
        let mut again = args.len() >= call.shared && self.identical(head, rec)?;
        for (a, b) in args.iter().zip(&inner[..call.shared]) {
            let b = self.shift(b, depth, 0)?;
            again = again && self.identical(a, &b)?;
        }
        if again {
            if args.len() < inner.len() {
                return Ok(None);
            }
            let mut now = vec![];
            for a in &call.args {
                now.push(self.shift(a, depth, 0)?);
            }
            for (p, a) in call.changes.iter().zip(&all[call.shared..]) {
                now[*p] = a.clone();
            }
            return Ok(Some(call.function.clone().apps(&now).apps(&all[inner.len()..])));
        }
        let head = map_if(head, |part, under| self.folded(part, call, depth + under))?;
        Ok(head.map(|head| head.apps(&all)))
    }
}

/// How to write inner calls again as calls of the function.
struct Call {
    /// The function with its arguments, opened: a call of the recursor.
    rec: Term,
    /// How many arguments all inner calls have in common.
    shared: usize,
    /// The function's name, and the arguments that it had.
    function: Term,
    args: Vec<Term>,
    /// For each argument of the recursor after the shared ones: which argument of the
    /// function it is.
    changes: Vec<usize>,
}
