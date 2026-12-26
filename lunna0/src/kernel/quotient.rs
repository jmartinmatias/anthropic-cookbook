//! Quotients: values of a type A, where those that a relation r connects are
//! treated as the same. `quotient Quot by Eq` brings in four names:
//!   - `Quot A r`, the type;
//!   - `Quot.mk A r a`, which is a, seen as one of its values;
//!   - `Quot.lift A r B f h q`, which uses q through f. Here h proves that f gives
//!     the same for connected values, so nobody can tell which one q came from;
//!   - `Quot.ind A r B p q`: what holds of every `Quot.mk A r a` holds of q.
//!
//! `lift` and `ind` are recursors with one rule: `Quot.lift A r B f h (Quot.mk A r a)`
//! computes to `f a`. So they compute, and are judged, as in `data.rs`.
//!
//! That connected values *are* equal is not said here. It is an axiom, and the
//! author of a policy has to state it:
//!   axiom Quot.sound {u} (A : Sort u) (r : A -> A -> Prop) (a b : A) (h : r a b) :
//!     Eq (Quot A r) (Quot.mk A r a) (Quot.mk A r b)
use super::data::{Added, Planned, Recursor, Rule, internal};
use super::*;

type Binder = fn(Rc<str>, Term, Term) -> Node;

fn var(i: u32) -> Term {
    Term::new(Node::Var(i))
}
fn sort(level: Level) -> Term {
    Term::new(Node::Sort(level))
}
fn pi(name: &str, dom: Term, cod: Term) -> Term {
    Term::new(Node::Pi(name.into(), dom, cod))
}
fn wrap(make: Binder, binders: &[(&str, Term)], body: Term) -> Term {
    binders.iter().rev().fold(body, |t, (x, ty)| Term::new(make((*x).into(), ty.clone(), t)))
}

impl Env {
    /// Admits a quotient, or nothing. `eq` names the equality that `lift` asks for.
    pub fn add_quotient(&mut self, name: &str, eq: &str, budget: u64) -> Result<Added, Failure> {
        let names: Vec<Rc<str>> = ["", ".mk", ".lift", ".ind"].iter().map(|part| format!("{name}{part}").into()).collect();
        let mut c = Checker::new(self, &[], budget);
        if names.iter().any(|n| self.decls.contains_key(n)) {
            return Err(c.reject("name-taken", None, None));
        }
        c.path = vec!["type".into()];
        if !c.is_equality(eq)? {
            return Err(c.reject("not-an-equality", None, None));
        }
        let used = c.steps;
        let result = self.stage_quotient(&names, eq, budget.saturating_sub(used));
        if result.is_err() {
            for n in &names {
                self.decls.remove(n);
            }
        }
        result.map(|steps| Added { steps: used + steps, names })
    }

    /// Variables are counted from the nearest binder, so the comments say what is
    /// in scope, the nearest first.
    fn stage_quotient(&mut self, names: &[Rc<str>], eq: &str, budget: u64) -> Result<u64, Failure> {
        let (u, v): (Rc<str>, Rc<str>) = ("u".into(), "v".into());
        let (one, two) = (vec![u.clone()], vec![u.clone(), v.clone()]);
        let at_u: Rc<[Level]> = [Level::param(&u)].into();
        let prop = || sort(Level::zero());
        let quot = |a: Term, r: Term| Term::new(Node::Const(names[0].clone(), at_u.clone())).apps(&[a, r]);
        let mk = |a: Term, r: Term, x: Term| Term::new(Node::Const(names[1].clone(), at_u.clone())).apps(&[a, r, x]);

        // (A : Sort u) (r : A -> A -> Prop)
        let start = [("A", sort(Level::param(&u))), ("r", pi("_", var(0), pi("_", var(1), prop())))];
        let ty = wrap(Node::Pi, &start, sort(Level::param(&u)));
        // (a : A) -> Quot A r                                             a r A
        let mk_ty = wrap(Node::Pi, &start, pi("a", var(1), quot(var(2), var(1))));

        // (B : Sort v) (f : A -> B)                                       f B r A
        // (h : (a b : A) -> r a b -> Eq B (f a) (f b))         _ b a f B r A
        let same = Term::new(Node::Const(eq.into(), [Level::param(&v)].into()));
        let same = same.apps(&[var(4), Term::app(var(3), var(2)), Term::app(var(3), var(1))]);
        let related = var(4).apps(&[var(1), var(0)]);
        let mut lift = start.to_vec();
        lift.push(("B", sort(Level::param(&v))));
        lift.push(("f", pi("_", var(2), var(1))));
        lift.push(("h", pi("a", var(3), pi("b", var(4), pi("_", related, same)))));
        let lift = plan(
            [&names[2], &names[1]],
            &lift,
            // (q : Quot A r) -> B                                         q h f B r A
            pi("q", quot(var(4), var(3)), var(3)),
            // fun (a : A) => f a, of type (a : A) -> B                    a h f B r A
            [var(4), Term::app(var(2), var(0)), var(3)],
        );

        // (B : Quot A r -> Prop) (p : (a : A) -> B (Quot.mk A r a))       a B r A
        let mut ind = start.to_vec();
        ind.push(("B", pi("_", quot(var(1), var(0)), prop())));
        ind.push(("p", pi("a", var(2), Term::app(var(1), mk(var(3), var(2), var(0))))));
        let ind = plan(
            [&names[3], &names[1]],
            &ind,
            // (q : Quot A r) -> B q                                       q p B r A
            pi("q", quot(var(3), var(2)), Term::app(var(2), var(0))),
            // fun (a : A) => p a, of type (a : A) -> B (Quot.mk A r a)    a p B r A
            [var(3), Term::app(var(1), var(0)), Term::app(var(2), mk(var(4), var(3), var(0)))],
        );

        self.insert(&names[0], Decl::new(Kind::Data, &one, &ty));
        self.insert(&names[1], Decl::new(Kind::Constructor, &one, &mk_ty));
        for (r, levels) in [(&lift, &two), (&ind, &one)] {
            self.insert(&r.name, Decl { recursor: Some(r.recursor.clone()), ..Decl::new(Kind::Recursor, levels, &r.ty) });
        }
        // Only a mistake above can fail here.
        let mut left = budget;
        for (levels, r) in [(&one, None), (&two, Some(lift)), (&one, Some(ind))] {
            let mut c = Checker::new(self, levels, left);
            let sound = match r {
                None => c.statement(&ty, false).and_then(|_| c.statement(&mk_ty, false)),
                Some(r) => c.recheck(&[r]),
            };
            sound.map_err(internal)?;
            left = left.saturating_sub(c.steps);
        }
        let assumptions = self.decls[eq].assumptions.clone();
        for n in names {
            self.decls.get_mut(n).unwrap().assumptions = assumptions.clone();
        }
        Ok(budget - left)
    }
}

/// A recursor for `name`, whose only constructor is `made_by A r a`. Its rule is
/// `fun (a : field) => result`, of type `(a : field) -> wanted`.
fn plan([name, made_by]: [&Rc<str>; 2], start: &[(&str, Term)], rest: Term, [field, result, wanted]: [Term; 3]) -> Planned {
    let n = start.len();
    let start: Vec<_> = start.to_vec();
    let mut whole = start.clone();
    whole.push(("a", field));
    let rule = Rule { constructor: made_by.clone(), params: 2, fields: 1, result: wrap(Node::Lam, &whole, result) };
    Planned {
        name: name.clone(),
        ty: wrap(Node::Pi, &start, rest),
        recursor: Rc::new(Recursor { params: 2, shared: n, major: n, rules: vec![rule], one_proof: false }),
        rule_types: vec![wrap(Node::Pi, &whole, wanted)],
    }
}

impl Checker<'_> {
    /// Is this what everybody means by equality: a data type with nothing in it but
    /// `refl : Eq A a a`? With another relation, `lift` could tell equal things apart.
    pub(super) fn is_equality(&mut self, name: &str) -> Res<bool> {
        let Some(d) = self.env.get(name) else { return Err(self.reject("unknown-name", None, None)) };
        let (Some(refl), [u]) = (d.family.as_ref().and_then(|f| f.only_constructor()), &d.levels[..]) else {
            return Ok(false);
        };
        let level = Level::param(u);
        let itself = Term::new(Node::Const(name.into(), [level.clone()].into()));
        let ty = pi("A", sort(level.clone()), pi("a", var(0), pi("b", var(1), sort(Level::zero()))));
        let refl_ty = pi("A", sort(level), pi("a", var(0), itself.apps(&[var(1), var(0), var(0)])));
        Ok(self.identical(&d.ty, &ty)? && self.identical(&self.env.decls[&refl].ty, &refl_ty)?)
    }
}
