//! Whole numbers of any size up to a limit, and how the kernel uses them.
//!
//! `100` means `Nat.succ (Nat.succ ... Nat.zero)`, written short. Nothing else is
//! special about it: any place that looks inside takes one `succ` off.
//!
//! Fast arithmetic needs no trust in a name such as `add`. When a definition is
//! admitted, the kernel compares it with the textbook one, by the same `equal`
//! that decides everything else. Only if they are equal may it skip the counting.
//!
//! Division can be written in too many ways for that. There, the kernel asks for a
//! proof: a theorem that says what division is, and rests on nothing. See `licence`.
use super::*;

/// Lowest part first, with no zeros at the end.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Number(Vec<u32>);

/// About 2,400 decimal digits.
const MAX_PARTS: usize = 256;

impl Number {
    fn trim(mut parts: Vec<u32>) -> Option<Number> {
        while parts.last() == Some(&0) {
            parts.pop();
        }
        (parts.len() <= MAX_PARTS).then_some(Number(parts))
    }
    pub fn small(n: u64) -> Number {
        Number::trim(vec![n as u32, (n >> 32) as u32]).unwrap()
    }
    /// Reads decimal digits. None if there is anything else, or too many.
    pub fn parse(digits: &str) -> Option<Number> {
        if digits.is_empty() || digits.len() > 10 * MAX_PARTS {
            return None;
        }
        let mut parts: Vec<u32> = vec![];
        for d in digits.chars() {
            let mut carry = d.to_digit(10)? as u64;
            for p in &mut parts {
                let v = *p as u64 * 10 + carry;
                *p = v as u32;
                carry = v >> 32;
            }
            if carry > 0 {
                parts.push(carry as u32);
            }
        }
        Number::trim(parts)
    }
    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }
    pub(super) fn cost(&self) -> u64 {
        self.0.len() as u64 / 8 + 1
    }

    pub fn add(&self, b: &Number) -> Option<Number> {
        let mut carry = 0u64;
        let mut out = vec![];
        for i in 0..self.0.len().max(b.0.len()) + 1 {
            carry += self.part(i) + b.part(i);
            out.push(carry as u32);
            carry >>= 32;
        }
        Number::trim(out)
    }
    /// Stops at zero, as counting down does.
    pub fn sub(&self, b: &Number) -> Number {
        let mut out = vec![];
        let mut borrow = 0i64;
        for i in 0..self.0.len().max(b.0.len()) {
            let v = self.part(i) as i64 - b.part(i) as i64 + borrow;
            out.push(v as u32);
            borrow = v >> 32;
        }
        if borrow < 0 { Number(vec![]) } else { Number::trim(out).unwrap() }
    }
    pub fn mul(&self, b: &Number) -> Option<Number> {
        let mut out = vec![0u32; self.0.len() + b.0.len()];
        for (i, x) in self.0.iter().enumerate() {
            let mut carry = 0u64;
            for (j, y) in b.0.iter().enumerate() {
                // At most (2^32 - 1)^2 + 2 (2^32 - 1), which is 2^64 - 1.
                let v = *x as u64 * *y as u64 + out[i + j] as u64 + carry;
                out[i + j] = v as u32;
                carry = v >> 32;
            }
            out[i + b.0.len()] = carry as u32;
        }
        Number::trim(out)
    }
    /// How many times b goes into this, and what is left. None if b is 0.
    pub fn divide(&self, b: &Number) -> Option<(Number, Number)> {
        // By hand, with digits up to 2^32. First, both are made larger by the same
        // factor, so that the first digit of b is at least half of what it can be.
        let factor = 1u64 << b.0.last()?.leading_zeros();
        let (mut rest, large) = (self.scaled(factor), b.scaled(factor));
        let len = b.0.len();
        let first = large[len - 1] as u64;
        let mut times = vec![0u32; self.0.len()];
        for i in (0..(self.0.len() + 1).saturating_sub(len)).rev() {
            // The first digits say how often b fits here, or up to 2 more than that.
            let mut digit = ((rest[i + len] as u64) << 32 | rest[i + len - 1] as u64) / first;
            digit = digit.min(u32::MAX as u64);
            let (mut carry, mut borrow) = (0u64, 0i64);
            for j in 0..=len {
                carry += digit * large[j] as u64;
                let v = rest[i + j] as i64 - (carry as u32) as i64 + borrow;
                rest[i + j] = v as u32;
                (carry, borrow) = (carry >> 32, v >> 32);
            }
            while borrow < 0 {
                digit -= 1;
                let mut carry = 0u64;
                for j in 0..=len {
                    carry += rest[i + j] as u64 + large[j] as u64;
                    rest[i + j] = carry as u32;
                    carry >>= 32;
                }
                borrow += carry as i64;
            }
            times[i] = digit as u32;
        }
        let times = Number::trim(times)?;
        let rest = self.sub(&times.mul(b)?);
        // Nobody has to believe the lines above: this is what it means to divide.
        let right = times.mul(b)?.add(&rest)? == *self && b.sub(&rest) != Number(vec![]);
        right.then_some((times, rest))
    }
    /// All digits times `by`, which is below 2^32, with one digit more.
    fn scaled(&self, by: u64) -> Vec<u32> {
        let mut carry = 0;
        let mut out: Vec<u32> = vec![];
        for i in 0..=self.0.len() {
            carry += self.part(i) * by;
            out.push(carry as u32);
            carry >>= 32;
        }
        out
    }
    fn part(&self, i: usize) -> u64 {
        self.0.get(i).copied().unwrap_or(0) as u64
    }
}

impl std::fmt::Display for Number {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let mut parts = self.0.clone();
        let mut groups = vec![];
        while !parts.is_empty() {
            let mut rest = 0u64;
            for p in parts.iter_mut().rev() {
                let v = rest << 32 | *p as u64;
                *p = (v / 1_000_000_000) as u32;
                rest = v % 1_000_000_000;
            }
            groups.push(rest);
            parts = Number::trim(parts).unwrap().0;
        }
        write!(f, "{}", groups.pop().unwrap_or(0))?;
        groups.iter().rev().try_for_each(|g| write!(f, "{g:09}"))
    }
}

/// What a declaration has to do with numbers. The name is that of the data type.
#[derive(Clone, PartialEq)]
pub(super) enum Role {
    /// A data type of the shape `zero : T | succ : T -> T`.
    Type { zero: Rc<str>, succ: Rc<str> },
    Zero(Rc<str>),
    Succ(Rc<str>),
    /// A definition that is equal to the textbook one, or that has a licence.
    Fast(Op, Rc<str>),
    /// A theorem that is the licence for a definition.
    Licence(Op, Rc<str>),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Op {
    Add,
    Mul,
    Sub,
    Div,
    Rest,
}

impl Op {
    fn name(self) -> &'static str {
        match self {
            Op::Add => "addition",
            Op::Mul => "multiplication",
            Op::Sub => "subtraction",
            Op::Div => "division",
            Op::Rest => "remainder",
        }
    }
}

impl Role {
    pub(super) fn operation(&self) -> Option<&'static str> {
        if let Role::Fast(op, _) = self { Some(op.name()) } else { None }
    }
    pub(super) fn licence(&self) -> Option<(&str, &'static str)> {
        if let Role::Licence(op, of) = self { Some((of, op.name())) } else { None }
    }
}

/// The steps for one comparison with a textbook definition.
const MATCH_BUDGET: u64 = 3_000;

pub(super) fn constant(name: &str) -> Term {
    Term::new(Node::Const(name.into(), [].into()))
}

impl Env {
    pub(super) fn role(&self, name: &str) -> Option<&Role> {
        self.get(name)?.role.as_ref()
    }

    /// Marks a data type whose constructors are `zero : T` and `succ : T -> T`.
    pub(super) fn mark_numbers(&mut self, d: &DataDecl) {
        let [data] = d.types else { return };
        let [(zero, zero_ty), (succ, succ_ty)] = &data.constructors[..] else { return };
        let is_it = |t: &Term| matches!(t.node(), Node::Const(c, _) if *c == data.name);
        let shape = d.levels.is_empty()
            && d.params == 0
            && matches!(data.ty.node(), Node::Sort(l) if *l == Level::num(1))
            && is_it(zero_ty)
            && matches!(succ_ty.node(), Node::Pi(_, a, b) if is_it(a) && is_it(b));
        if !shape {
            return;
        }
        let name = &data.name;
        for (part, role) in [
            (name, Role::Type { zero: zero.clone(), succ: succ.clone() }),
            (zero, Role::Zero(name.clone())),
            (succ, Role::Succ(name.clone())),
        ] {
            self.decls.get_mut(part).unwrap().role = Some(role);
        }
    }

    /// Which textbook definition is this one equal to, if any?
    pub(super) fn recognize(&self, ty: &Term, value: &Term) -> Option<Role> {
        // T -> T -> T, for a type T of numbers.
        let Node::Pi(_, a, rest) = ty.node() else { return None };
        let Node::Pi(_, b, c) = rest.node() else { return None };
        let Node::Const(t, _) = a.node() else { return None };
        let Some(Role::Type { zero, succ }) = self.role(t) else { return None };
        if ![b, c].iter().all(|x| matches!(x.node(), Node::Const(u, _) if u == t)) {
            return None;
        }
        let var = |i| Term::new(Node::Var(i));
        let nat = constant(t);
        let fun = |x: &str, body| Term::new(Node::Lam(x.into(), nat.clone(), body));
        // Counts `n` down: from `start`, once `step` for each succ. In `step`,
        // variable 1 is the number before and 0 the result so far.
        let count = |start: Term, step: Term, n: Term| {
            let rec = Term::new(Node::Const(format!("{t}.rec").into(), [Level::num(1)].into()));
            rec.apps(&[fun("t", nat.clone()), start, fun("k", fun("r", step)), n])
        };
        let next = || Term::app(constant(succ), var(0));
        // Below, m is variable 1 and n is 0; inside a step, m is 3 and n is 2.
        let add = |m, n| count(var(m), next(), var(n));
        let mul = |n, step| count(constant(zero), step, var(n));
        let before = count(constant(zero), var(1), var(0));
        let both = [
            (Op::Add, add(1, 0)),
            (Op::Add, add(0, 1)),
            // r + m, and m + r, for each n; and the same with m and n swapped.
            (Op::Mul, mul(0, count(var(0), next(), var(3)))),
            (Op::Mul, mul(0, count(var(3), next(), var(0)))),
            (Op::Mul, mul(1, count(var(0), next(), var(2)))),
            (Op::Mul, mul(1, count(var(2), next(), var(0)))),
            (Op::Sub, count(var(1), before, var(0))),
        ];
        let (op, _) = both.into_iter().find(|(_, body)| {
            let textbook = fun("m", fun("n", body.clone()));
            matches!(Checker::new(self, &[], MATCH_BUDGET).equal(value, &textbook), Ok(true))
        })?;
        Some(Role::Fast(op, t.clone()))
    }

    /// Does a theorem say what division is? It has to be, for a definition f,
    /// `(q r s : T) -> Eq (f (add (mul (succ (add r s)) q) r) (succ (add r s))) q`,
    /// or the same with r at the end, for the remainder. `r + s + 1` is any divisor but
    /// 0, with any r below it, so this leaves one choice only for each f a b.
    ///
    /// Then f a b is that number, whether or not anybody has counted it out, and the
    /// kernel may say so at once. If the theorem rested on an axiom, that could be false.
    pub(super) fn licence(&self, ty: &Term) -> Option<(Op, Rc<str>, Rc<str>)> {
        let mut inside = ty;
        let mut over = vec![];
        while let Node::Pi(_, a, b) = inside.node() {
            over.push(a);
            inside = b;
        }
        let (head, args) = inside.spine();
        let (Node::Const(eq, levels), [t, left, right]) = (head.node(), &args[..]) else { return None };
        let Node::Const(nat, _) = t.node() else { return None };
        let is_nat = |t: &&Term| matches!(t.node(), Node::Const(c, _) if c == nat);
        // With anything else there, such as a proof, it would hold under a condition only.
        if !matches!(self.role(nat), Some(Role::Type { .. })) || !over.iter().all(is_nat) {
            return None;
        }
        let two = |t: &Term, op: Op| match t.spine() {
            (f, args) if args.len() == 2 => match f.node() {
                Node::Const(c, _) if self.role(c) == Some(&Role::Fast(op, nat.clone())) => {
                    Some((args[0].clone(), args[1].clone()))
                }
                _ => None,
            },
            _ => None,
        };
        let any = |t: &Term| if let Node::Var(i) = t.node() { Some(*i) } else { None };
        // `succ (add r s)`, as r and s.
        let divisor = |t: &Term| {
            let Node::App(f, sum) = t.node() else { return None };
            let Node::Const(c, _) = f.node() else { return None };
            let (r, s) = two(sum, Op::Add).filter(|_| self.role(c) == Some(&Role::Succ(nat.clone())))?;
            Some((any(&r)?, any(&s)?))
        };
        let (f, args) = left.spine();
        let (Node::Const(f, _), [a, b]) = (f.node(), &args[..]) else { return None };
        let (r, s) = divisor(b)?;
        let (rounds, left_over) = two(a, Op::Add)?;
        let (round, q) = two(&rounds, Op::Mul)?;
        let q = any(&q)?;
        if any(&left_over)? != r || divisor(&round)? != (r, s) || q == r || q == s || r == s {
            return None;
        }
        let answer = any(right)?;
        let op = if answer == q { Op::Div } else if answer == r { Op::Rest } else { return None };
        let free = self.get(f).is_some_and(|d| d.kind == Kind::Def && d.levels.is_empty() && d.role.is_none());
        let equal = levels[..] == [Level::num(1)] && Checker::new(self, &[], MATCH_BUDGET).is_equality(eq).unwrap_or(false);
        (free && equal).then(|| (op, f.clone(), nat.clone()))
    }

    /// Lets the kernel compute what a theorem is a licence for.
    pub(super) fn grant(&mut self, theorem: &str) {
        let d = &self.decls[theorem];
        if d.kind != Kind::Theorem || !d.assumptions.is_empty() {
            return;
        }
        let Some((op, f, nat)) = self.licence(&d.ty) else { return };
        self.decls.get_mut(&f).unwrap().role = Some(Role::Fast(op, nat));
        self.decls.get_mut(theorem).unwrap().role = Some(Role::Licence(op, f));
    }
}

impl Checker<'_> {
    /// The type of a number, if its data type has the right shape.
    pub(super) fn infer_number(&mut self, t: &Rc<str>) -> Res<Term> {
        match self.env.role(t) {
            Some(Role::Type { .. }) => Ok(constant(t)),
            _ => Err(self.reject("no-numbers", None, None)),
        }
    }

    /// Looks one step inside a number: `zero`, or `succ` and what is in it.
    pub(super) fn open_number(&mut self, t: &Rc<str>, n: &Number) -> Res<Option<(Rc<str>, Option<Term>)>> {
        let Some(Role::Type { zero, succ }) = self.env.role(t) else { return Ok(None) };
        if n.is_zero() {
            return Ok(Some((zero.clone(), None)));
        }
        self.steps += n.cost();
        let less = n.sub(&Number::small(1));
        Ok(Some((succ.clone(), Some(Term::new(Node::Num(t.clone(), Rc::new(less)))))))
    }

    /// Is a number the same as `other`, which is computed and not a number?
    pub(super) fn number_is(&mut self, t: &Rc<str>, n: &Number, other: &Term) -> Res<bool> {
        let Some((name, inside)) = self.open_number(t, n)? else { return Ok(false) };
        match (other.node(), inside) {
            (Node::Const(c, _), None) => Ok(*c == name),
            (Node::App(f, x), Some(less)) if matches!(f.node(), Node::Const(c, _) if *c == name) => {
                self.equal(&less, x)
            }
            _ => Ok(false),
        }
    }

    /// Computes `t` as far as needed to see whether it is a fixed number.
    fn number(&mut self, t: &Term) -> Res<Option<Number>> {
        let (mut t, mut above) = (self.whnf(t)?, 0);
        loop {
            self.tick()?;
            let next = match t.node() {
                Node::Num(_, n) => return n.add(&Number::small(above)).map(Some).ok_or(Failure::Limit),
                Node::Const(c, _) if matches!(self.env.role(c), Some(Role::Zero(_))) => {
                    return Ok(Some(Number::small(above)));
                }
                Node::App(f, x) => match f.node() {
                    Node::Const(c, _) if matches!(self.env.role(c), Some(Role::Succ(_))) => x.clone(),
                    _ => return Ok(None),
                },
                _ => return Ok(None),
            };
            above += 1;
            t = self.whnf(&next)?;
        }
    }

    /// Computes `add 2 3` and the like at once.
    pub(super) fn fast(&mut self, t: &Term) -> Res<Option<Term>> {
        let Node::App(f, b) = t.node() else { return Ok(None) };
        let Node::App(f, a) = f.node() else { return Ok(None) };
        let Node::Const(name, _) = f.node() else { return Ok(None) };
        let Some(Role::Fast(op, ty)) = self.env.role(name) else { return Ok(None) };
        let Some(b) = self.number(b)? else { return Ok(None) };
        let Some(a) = self.number(a)? else { return Ok(None) };
        self.steps += match op {
            Op::Add | Op::Sub => a.cost() + b.cost(),
            Op::Mul => a.cost() * b.cost() * 4,
            Op::Div | Op::Rest => a.cost() * b.cost() * 16,
        };
        self.tick()?;
        let n = match op {
            // The licence says nothing about 0, so that is left to the definition.
            Op::Div | Op::Rest => match a.divide(&b) {
                Some((times, rest)) => Some(if *op == Op::Div { times } else { rest }),
                None => return Ok(None),
            },
            Op::Add => a.add(&b),
            Op::Mul => a.mul(&b),
            Op::Sub => Some(a.sub(&b)),
        };
        Ok(Some(Term::new(Node::Num(ty.clone(), Rc::new(n.ok_or(Failure::Limit)?)))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic_agrees_with_the_machine() {
        let edge = [0, 1, 2, 9, 10, (1 << 32) - 1, 1 << 32, (1 << 32) + 1, 1_000_000_000, u64::MAX - 1, u64::MAX];
        let mut all = edge.to_vec();
        let mut x = 88_172_645_463_325_252u64;
        for i in 0..60 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            all.push(x >> (i % 64));
        }
        for &a in &all {
            for &b in &all {
                let (x, y) = (Number::small(a), Number::small(b));
                let (p, q) = (a as u128, b as u128);
                assert_eq!(x.add(&y).unwrap().to_string(), (p + q).to_string());
                assert_eq!(x.mul(&y).unwrap().to_string(), (p * q).to_string());
                assert_eq!(x.sub(&y).to_string(), p.saturating_sub(q).to_string());
                assert_eq!(x == y, a == b);
                let parts = x.divide(&y).map(|(q, r)| (q.to_string(), r.to_string()));
                assert_eq!(parts, a.checked_div(b).map(|q| (q.to_string(), (a % b).to_string())));
            }
            assert_eq!(Number::parse(&a.to_string()), Some(Number::small(a)));
        }
    }

    #[test]
    fn large_numbers_and_the_limit() {
        // (10^k + 1)(10^k - 1) = 10^2k - 1
        for k in [1, 9, 10, 40, 300, 1200] {
            let ten = Number::parse(&format!("1{}", "0".repeat(k))).unwrap();
            let one = Number::small(1);
            let product = ten.add(&one).unwrap().mul(&ten.sub(&one)).unwrap();
            assert_eq!(product.to_string(), "9".repeat(2 * k));
            assert_eq!(Number::parse(&product.to_string()), Some(product));
        }
        assert_eq!(Number::parse("000"), Some(Number::small(0)));
        assert_eq!((Number::parse(""), Number::parse("1a"), Number::parse(&"9".repeat(3000))), (None, None, None));
        let big = Number(vec![u32::MAX; MAX_PARTS]);
        assert_eq!(big.add(&Number::small(1)), None);
        assert_eq!(big.mul(&big), None);
        assert_eq!(big.add(&Number::small(0)), Some(big));
    }
}
