//! Text in quotes, and how the kernel uses it.
//!
//! `"ab"` means `String.ofList (List.cons (Char.ofNat 97) (List.cons (Char.ofNat 98)
//! List.nil))`, written short. Nothing else is special about it: any place that looks
//! inside gets the long form.
//!
//! A name such as `String` needs no trust. A text is refused unless everything in its
//! long form has the type that makes the whole a `String`. Otherwise `"a"` could be a
//! member of an empty type, and prove anything.
use super::*;
use number::{Role, constant};

/// All that a text rests on. An axiom among them counts for each text.
pub(super) const TEXT_NAMES: [&str; 8] =
    ["String", "String.ofList", "List", "List.nil", "List.cons", "Char", "Char.ofNat", "Nat"];

fn at_zero(name: &str) -> Term {
    Term::new(Node::Const(name.into(), [Level::zero()].into()))
}

impl Checker<'_> {
    /// The type of a text, if its long form has it.
    pub(super) fn infer_text(&mut self) -> Res<Term> {
        if !self.has_texts {
            self.has_texts = self.fits_texts()?;
        }
        if self.has_texts { Ok(constant("String")) } else { Err(self.reject("no-texts", None, None)) }
    }

    fn fits_texts(&mut self) -> Res<bool> {
        if !matches!(self.env.role("Nat"), Some(Role::Type { .. })) {
            return Ok(false);
        }
        let [string, char, nat] = ["String", "Char", "Nat"].map(constant);
        let ty = Term::new(Node::Sort(Level::num(1)));
        let var = |i| Term::new(Node::Var(i));
        let to = |a: Term, b| Term::new(Node::Pi("x".into(), a, b));
        let list = |a| Term::app(at_zero("List"), a);
        let wanted = [
            ("String", 0, ty.clone()),
            ("Char", 0, ty.clone()),
            ("Char.ofNat", 0, to(nat, char.clone())),
            ("String.ofList", 0, to(list(char), string)),
            ("List.nil", 1, to(ty.clone(), list(var(0)))),
            ("List.cons", 1, to(ty, to(var(0), to(list(var(1)), list(var(2)))))),
        ];
        for (name, levels, ty) in wanted {
            let Some(d) = self.env.get(name).filter(|d| d.levels.len() == levels) else { return Ok(false) };
            let found = self.with_levels(&d.ty, &d.levels, &vec![Level::zero(); levels])?;
            if !self.identical(&found, &ty)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Are these two texts that can't be equal? Constructors keep apart what they are
    /// given, so if texts are made of nothing else, two that are written differently
    /// are different.
    pub(super) fn texts_differ(&self, a: &Term, b: &Term) -> bool {
        let made = |n: &&str| self.env.get(n).is_some_and(|d| d.kind == Kind::Constructor);
        matches!((a.node(), b.node()), (Node::Text(s), Node::Text(t)) if s != t)
            && ["String.ofList", "List.cons", "List.nil", "Char.ofNat"].iter().all(made)
    }

    /// The long form of a text. None for anything else.
    pub(super) fn open_text(&mut self, t: &Term) -> Res<Option<Term>> {
        let Node::Text(s) = t.node() else { return Ok(None) };
        self.steps += s.len() as u64;
        self.tick()?;
        let char = constant("Char");
        let nil = Term::app(at_zero("List.nil"), char.clone());
        let cons = Term::app(at_zero("List.cons"), char);
        let all = s.chars().rev().fold(nil, |rest, c| {
            let number = Term::new(Node::Num("Nat".into(), Rc::new(Number::small(c as u64))));
            cons.clone().apps(&[Term::app(constant("Char.ofNat"), number), rest])
        });
        Ok(Some(Term::app(constant("String.ofList"), all)))
    }

    /// Computes until the constructor is visible, also that of a text.
    pub(super) fn opened(&mut self, t: &Term) -> Res<Term> {
        let t = self.whnf(t)?;
        match self.open_text(&t)? {
            Some(long) => self.whnf(&long),
            None => Ok(t),
        }
    }
}
