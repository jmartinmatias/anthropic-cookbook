//! Records: data types with one constructor and no indices, such as pairs.
//! `Pair.1 p` is the first part of p, and a record is nothing but its parts:
//!   - `Pair.1 (Pair.mk a b)` computes to a;
//!   - p equals `Pair.mk (Pair.1 p) (Pair.2 p)`, whatever p is.
//!
//! A proof doesn't give out data. `Exists.1 h` would be the witness, and then two
//! proofs of one statement could be told apart, although they are equal.
use super::*;

pub(super) struct Record {
    pub of: Rc<str>,
    pub constructor: Rc<str>,
    pub params: usize,
    pub fields: usize,
    /// It holds itself, or a type declared along with it does, so taking it apart
    /// might never end. It has parts, but the second law is left out.
    pub recursive: bool,
}

impl Env {
    /// By the name of the record or of its constructor.
    fn record(&self, name: &str) -> Option<&Record> {
        self.get(name)?.record.as_deref()
    }
}

impl<'e> Checker<'e> {
    /// The type of part `i`, counted from 0, of a `whole` of type `ty`.
    pub(super) fn part_type(&mut self, name: &Rc<str>, i: u32, whole: &Term, ty: &Term) -> Res<Term> {
        self.tick()?;
        let Some(r) = self.env.record(name).filter(|r| r.of == *name) else {
            return Err(self.reject("not-a-record", None, None));
        };
        let ty = self.whnf(ty)?;
        let (head, args) = ty.spine();
        let levels = match head.node() {
            Node::Const(c, levels) if c == name => levels,
            _ => return Err(self.reject("wrong-record", None, Some(ty))),
        };
        if i as usize >= r.fields {
            return Err(self.reject("no-such-part", None, Some(ty)));
        }
        if args.len() != r.params {
            return Err(self.reject("internal", None, Some(ty)));
        }
        let made = &self.env.decls[&r.constructor];
        let mut rest = self.with_levels(&made.ty, &made.levels, levels)?;
        for p in &args {
            let Node::Pi(_, _, cod) = rest.node() else { return Err(self.reject("internal", None, None)) };
            rest = self.instantiate(cod, std::slice::from_ref(p), 0)?;
        }
        let of_proof = self.is_prop(&ty)? == Some(true);
        for j in 0.. {
            let Node::Pi(_, dom, cod) = rest.node() else { break };
            if of_proof && (j == i || self.uses(cod, 0)?) && self.is_prop(dom)? == Some(false) {
                return Err(self.reject("hidden-part", None, Some(dom.clone())));
            }
            if j == i {
                return Ok(dom.clone());
            }
            rest = self.instantiate(cod, &[part(name, j, whole)], 0)?;
        }
        Err(self.reject("internal", None, None))
    }

    pub(super) fn uses(&mut self, t: &Term, i: u32) -> Res<bool> {
        if t.loose() <= i {
            return Ok(false);
        }
        self.tick()?;
        Ok(match t.node() {
            Node::Var(j) => *j == i,
            Node::App(a, b) => self.uses(a, i)? || self.uses(b, i)?,
            Node::Lam(_, a, b) | Node::Pi(_, a, b) => self.uses(a, i)? || self.uses(b, i + 1)?,
            Node::Part(_, _, a) => self.uses(a, i)?,
            _ => false,
        })
    }

    /// If `t` is a record's constructor with all its arguments: the record.
    fn made(&self, t: &Term) -> Option<&'e Record> {
        let (head, args) = t.spine();
        let Node::Const(c, _) = head.node() else { return None };
        let r = self.env.record(c)?;
        (r.constructor == *c && args.len() == r.params + r.fields).then_some(r)
    }

    /// `Pair.1 (Pair.mk a b)` is a.
    pub(super) fn take(&mut self, name: &str, i: u32, whole: &Term) -> Res<Option<Term>> {
        self.tick()?;
        let whole = self.whnf(whole)?;
        let Some(r) = self.made(&whole).filter(|r| *r.of == *name) else { return Ok(None) };
        Ok(whole.spine().1.get(r.params + i as usize).map(|t| (*t).clone()))
    }

    /// What a recursor gets from a record that is not taken apart yet. Proofs
    /// stay whole, since their parts may be hidden.
    pub(super) fn parts(&mut self, constructor: &str, whole: &Term) -> Res<Option<Vec<Term>>> {
        let Some(r) = self.env.record(constructor).filter(|r| !r.recursive) else { return Ok(None) };
        if whole.has_hole() {
            return Ok(None);
        }
        let proof = self.look(|c| {
            let ty = c.type_of(whole)?;
            c.is_prop(&ty)
        });
        if matches!(proof?, None | Some(Some(true))) {
            return Ok(None);
        }
        Ok(Some((0..r.fields as u32).map(|i| part(&r.of, i, whole)).collect()))
    }

    /// Are two values, computed as far as they go, equal by all their parts?
    pub(super) fn same_records(&mut self, a: &Term, b: &Term) -> Res<bool> {
        let (r, made, other) = match (self.made(a), self.made(b)) {
            (Some(r), None) => (r, a, b),
            (None, Some(r)) => (r, b, a),
            (Some(_), Some(_)) => return Ok(false), // the parts were compared already
            (None, None) => return self.same_empty(a, b),
        };
        if r.recursive || !self.same_type(made, other)? {
            return Ok(false);
        }
        for (i, field) in made.spine().1[r.params..].iter().enumerate() {
            if !self.equal(field, &part(&r.of, i as u32, other))? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// A record without parts has only one value.
    fn same_empty(&mut self, a: &Term, b: &Term) -> Res<bool> {
        let value = |t: &Term| matches!(t.node(), Node::Var(_) | Node::Free(..) | Node::Const(..) | Node::App(..) | Node::Part(..));
        if a.has_hole() || b.has_hole() || !value(a) || !value(b) {
            return Ok(false);
        }
        let ty = self.type_of(a)?;
        let ty = self.whnf(&ty)?;
        let Node::Const(c, _) = ty.spine().0.node() else { return Ok(false) };
        let empty = self.env.record(c).is_some_and(|r| r.of == *c && r.fields == 0 && !r.recursive);
        Ok(empty && self.same_type(a, b)?)
    }

    /// Parts have a meaning only within one type. With a hole nothing can be
    /// admitted anyway, and it may have no type yet.
    fn same_type(&mut self, a: &Term, b: &Term) -> Res<bool> {
        if a.has_hole() || b.has_hole() {
            return Ok(true);
        }
        let (s, t) = (self.type_of(a)?, self.type_of(b)?);
        self.equal(&s, &t)
    }
}

fn part(of: &Rc<str>, i: u32, whole: &Term) -> Term {
    Term::new(Node::Part(of.clone(), i, whole.clone()))
}
