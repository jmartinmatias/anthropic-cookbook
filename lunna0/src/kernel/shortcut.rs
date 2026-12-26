//! Quicker ways to compute, that somebody has proved to be right.
//!
//! `shortcut t (x y : Nat) : Eq (f x y) b := ..` is a theorem. After it, the kernel turns
//! f into b wherever x and y are fixed numbers. So most of what other kernels have built
//! in, and have to be trusted with, can be a definition here and a proof.
//!
//! Why that is right: put 3 and 4 into the proof. If it rests on nothing, it computes to
//! `Eq.refl`, and that only fits if both sides compute to the same. So a shortcut never
//! makes two things equal that were not, it only saves the way there. Where x is not
//! known, the proof may be stuck halfway, and so the kernel takes no shortcut.
use super::number::{Op, Role, constant};
use super::*;

pub(super) struct Shortcut {
    /// The type of numbers of each input.
    inputs: Vec<Rc<str>>,
    /// The type of the value.
    of: Rc<str>,
    /// What to compute instead. Variable 0 is the last input.
    body: Term,
}

/// The steps for one comparison with what the kernel knows.
const MATCH_BUDGET: u64 = 3_000;
/// The steps for one of the small numbers that a shortcut is tried with.
const TRIAL_BUDGET: u64 = 10_000;

/// What a shortcut says, taken apart.
struct Equation {
    inputs: Vec<Rc<str>>,
    /// The type of both sides.
    of: Rc<str>,
    left: Term,
    right: Term,
}

fn variable(t: &Term) -> Option<u32> {
    if let Node::Var(i) = t.node() { Some(*i) } else { None }
}

impl Env {
    /// Admits a theorem, and computes with it from then on.
    pub fn add_shortcut(
        &mut self,
        name: &str,
        levels: &[Rc<str>],
        ty: &Term,
        value: &Term,
        budget: u64,
    ) -> Result<u64, Failure> {
        let steps = self.add(name, Kind::Theorem, levels, ty, Some(value), budget)?;
        if let Err(code) = self.grant(name) {
            self.decls.remove(name);
            return Err(Checker::new(self, levels, budget).reject(code, None, None));
        }
        Ok(steps)
    }

    fn grant(&mut self, theorem: &str) -> Result<(), &'static str> {
        let d = &self.decls[theorem];
        if !d.assumptions.is_empty() {
            return Err("shortcut-on-trust");
        }
        let e = self.equation(&d.ty).filter(|_| d.levels.is_empty()).ok_or("not-a-shortcut")?;
        let (f, args) = e.left.spine();
        let Node::Const(f, _) = f.node() else { return Err("not-a-shortcut") };
        let old = &self.decls[f];
        if old.kind != Kind::Def || !old.levels.is_empty() {
            return Err("not-a-shortcut");
        }
        if old.role.is_some() {
            return Err("already-fast");
        }
        let count = e.inputs.len();
        let in_order = args.len() == count && args.iter().rev().enumerate().all(|(i, a)| variable(a) == Some(i as u32));
        let (role, way) = if in_order && self.is_plain(&e.of) {
            (None, Some(Rc::new(Shortcut { inputs: e.inputs.clone(), of: e.of.clone(), body: e.right.clone() })))
        } else {
            let op = self.division(&e).ok_or("not-a-shortcut")?;
            (Some(Role::Fast(op, e.of.clone())), None)
        };

        // A proof is no reason to skip this: `f x y = f y x` is true as well, and never ends.
        let kinds: Vec<Rc<str>> = if way.is_some() { e.inputs } else { vec![e.of.clone(); 2] };
        let before = self.trials(f, &kinds, &e.of);
        let decl = self.decls.get_mut(f).unwrap();
        let old = (decl.role.take(), decl.shortcut.take());
        (decl.role, decl.shortcut) = (role, way);
        let after = self.trials(f, &kinds, &e.of);
        let verdict = if after.contains(&None) {
            Err("shortcut-too-slow")
        } else if before.iter().zip(&after).any(|(a, b)| a.is_some() && a != b) {
            // Never, unless something in the kernel is wrong.
            Err("internal")
        } else {
            self.decls.get_mut(theorem).unwrap().role = Some(Role::Shortcut(f.clone()));
            return Ok(());
        };
        let decl = self.decls.get_mut(f).unwrap();
        (decl.role, decl.shortcut) = old;
        verdict
    }

    /// What f gives for some small numbers, and None where that takes too long.
    fn trials(&self, f: &str, inputs: &[Rc<str>], of: &Rc<str>) -> Vec<Option<String>> {
        let count = 1 << (2 * inputs.len().min(3));
        let one = |i: usize| {
            let input = |(k, t): (usize, &Rc<str>)| {
                let n = Number::small([0, 1, 2, 5][i >> (2 * (k % 3)) & 3]);
                Term::new(Node::Num(t.clone(), Rc::new(n)))
            };
            let args: Vec<Term> = inputs.iter().enumerate().map(input).collect();
            let mut c = Checker::new(self, &[], TRIAL_BUDGET);
            match c.plain_value(of, &constant(f).apps(&args)).ok()??.node() {
                Node::Num(_, n) => Some(n.to_string()),
                Node::Const(c, _) => Some(c.to_string()),
                _ => None,
            }
        };
        (0..count).map(one).collect()
    }

    /// Are its values numbers, or a few that hold nothing, such as yes and no? Then
    /// `trials` can compare them.
    fn is_plain(&self, of: &str) -> bool {
        if matches!(self.role(of), Some(Role::Type { .. })) {
            return true;
        }
        let Some(Decl { ty, family: Some(family), kind: Kind::Data, .. }) = self.get(of) else { return false };
        let is_it = |c: &Rc<str>| matches!(self.decls[c].ty.node(), Node::Const(t, _) if **t == *of);
        matches!(ty.node(), Node::Sort(l) if *l == Level::num(1)) && family.constructors(of).iter().all(is_it)
    }

    /// `(x y : Nat) -> Eq left right`, with nothing but numbers for x and y. With anything
    /// else there, such as a proof, it would hold under a condition only.
    fn equation(&self, ty: &Term) -> Option<Equation> {
        let (mut inside, mut inputs) = (ty, vec![]);
        while let Node::Pi(_, a, b) = inside.node() {
            let Node::Const(t, _) = a.node() else { return None };
            if !matches!(self.role(t), Some(Role::Type { .. })) {
                return None;
            }
            inputs.push(t.clone());
            inside = b;
        }
        let (eq, args) = inside.spine();
        let (Node::Const(eq, levels), [of, left, right]) = (eq.node(), &args[..]) else { return None };
        let Node::Const(of, _) = of.node() else { return None };
        let equal = levels[..] == [Level::num(1)] && Checker::new(self, &[], MATCH_BUDGET).is_equality(eq).unwrap_or(false);
        equal.then(|| Equation { inputs, of: of.clone(), left: (*left).clone(), right: (*right).clone() })
    }

    /// Division is what the others are made of, so it can't be made of them. It has to be
    /// `(q r s : T) -> Eq (f (add (mul (succ (add r s)) q) r) (succ (add r s))) q`,
    /// or the same with r at the end, for the remainder. `r + s + 1` is any divisor but
    /// 0, with any r below it, so this leaves one choice only for each f a b.
    fn division(&self, e: &Equation) -> Option<Op> {
        let two = |t: &Term, op: Op| {
            let (f, args) = t.spine();
            let (Node::Const(c, _), [a, b]) = (f.node(), &args[..]) else { return None };
            (self.role(c) == Some(&Role::Fast(op, e.of.clone()))).then(|| ((*a).clone(), (*b).clone()))
        };
        // `succ (add r s)`, as r and s.
        let divisor = |t: &Term| {
            let Node::App(f, sum) = t.node() else { return None };
            let Node::Const(c, _) = f.node() else { return None };
            let (r, s) = two(sum, Op::Add).filter(|_| self.role(c) == Some(&Role::Succ(e.of.clone())))?;
            Some((variable(&r)?, variable(&s)?))
        };
        let (_, args) = e.left.spine();
        let [a, b] = args[..] else { return None };
        let (r, s) = divisor(b)?;
        let (rounds, left_over) = two(a, Op::Add)?;
        let (round, q) = two(&rounds, Op::Mul)?;
        let q = variable(&q)?;
        if variable(&left_over)? != r || divisor(&round)? != (r, s) || q == r || q == s || r == s {
            return None;
        }
        let answer = variable(&e.right)?;
        if answer == q { Some(Op::Div) } else if answer == r { Some(Op::Rest) } else { None }
    }
}

impl Checker<'_> {
    /// Computes `t` to the end, for a type that `is_plain`. None if it is not fixed.
    fn plain_value(&mut self, of: &Rc<str>, t: &Term) -> Res<Option<Term>> {
        if matches!(self.env.role(of), Some(Role::Type { .. })) {
            return Ok(self.number(t)?.map(|n| Term::new(Node::Num(of.clone(), Rc::new(n)))));
        }
        let t = self.whnf(t)?;
        let done = matches!(t.node(), Node::Const(c, _) if self.env.get(c).is_some_and(|d| d.kind == Kind::Constructor));
        Ok(done.then_some(t))
    }

    /// `f 3 4` by the shortcut of f, if its inputs are fixed numbers. The value is kept,
    /// since the way to `f 100` may lead to `f 50` more than once.
    pub(super) fn take_shortcut(&mut self, f: &Rc<str>, way: &Shortcut, t: &Term) -> Res<Option<Term>> {
        let (_, args) = t.spine();
        if args.len() != way.inputs.len() {
            return Ok(None);
        }
        let mut numbers = vec![];
        for (a, of) in args.into_iter().zip(&way.inputs) {
            let Some(n) = self.number(a)? else { return Ok(None) };
            numbers.push((of, Rc::new(n)));
        }
        let key = (f.clone(), numbers.iter().map(|(_, n)| n.clone()).collect());
        if let Some(value) = self.values.get(&key) {
            return Ok(Some(value.clone()));
        }
        let numbers: Vec<Term> = numbers.into_iter().map(|(of, n)| Term::new(Node::Num(of.clone(), n))).collect();
        let body = self.instantiate(&way.body, &numbers, 0)?;
        let value = self.plain_value(&way.of, &body)?;
        if let Some(value) = &value {
            self.values.insert(key, value.clone());
        }
        Ok(value)
    }
}
