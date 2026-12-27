//! Universe levels. `Sort 0` is Prop and `Sort (n + 1)` is `Type n`.
use super::once::{mix, mix_text};
use std::rc::Rc;

#[derive(Clone, PartialEq, Debug)]
pub struct Level(Rc<Cell>);

/// A shape, and what would be slow to find out again and again: a level can
/// share its parts, and so be far bigger than the memory it takes.
#[derive(PartialEq, Debug)]
struct Cell {
    /// The same number for the same levels. See `once.rs`.
    mark: u64,
    size: u64,
    never_zero: bool,
    fixed: bool,
    has_meta: bool,
    shape: Shape,
}

/// The kernel gives up on levels above this size. It is far beyond any use.
pub const MAX_SIZE: u64 = 3_000;

#[derive(PartialEq, Debug)]
pub enum Shape {
    Zero,
    Succ(Level),
    Max(Level, Level),
    /// Zero when the second is zero, and otherwise the larger one. The level of
    /// `(x : A) -> B`: a statement about all x is a statement, however big A is.
    IMax(Level, Level),
    Param(Rc<str>),
    /// Left out by the author. Found before the real check, which refuses it.
    Meta(u32),
}
use Shape::*;

/// The work ran out before there was an answer.
pub struct Spent;

impl Level {
    fn new(shape: Shape) -> Level {
        let (size, never_zero, fixed, has_meta) = match &shape {
            Zero => (1, false, true, false),
            Param(_) => (1, false, false, false),
            Meta(_) => (1, false, false, true),
            Succ(a) => (a.size() + 1, true, a.is_fixed(), a.has_meta()),
            Max(a, b) | IMax(a, b) => (
                a.size().saturating_add(b.size()).saturating_add(1),
                b.never_zero() || a.never_zero() && matches!(shape, Max(..)),
                a.is_fixed() && b.is_fixed(),
                a.has_meta() || b.has_meta(),
            ),
        };
        let mark = match &shape {
            Zero => 1,
            Succ(a) => mix(2, a.mark()),
            Max(a, b) => mix(mix(3, a.mark()), b.mark()),
            IMax(a, b) => mix(mix(4, a.mark()), b.mark()),
            Param(name) => mix_text(5, name),
            Meta(i) => mix(6, *i as u64),
        };
        Level(Rc::new(Cell { mark, size, never_zero, fixed, has_meta, shape }))
    }
    pub fn zero() -> Level {
        Level::new(Zero)
    }
    pub fn num(n: u32) -> Level {
        (0..n).fold(Level::zero(), |l, _| l.succ())
    }
    pub fn param(name: &str) -> Level {
        Level::new(Param(name.into()))
    }
    pub fn meta(n: u32) -> Level {
        Level::new(Meta(n))
    }
    pub fn succ(self) -> Level {
        Level::new(Succ(self))
    }
    pub fn max(self, b: Level) -> Level {
        match (self.shape(), b.shape()) {
            (Zero, _) => b,
            (_, Zero) => self,
            _ if self.is_small() && self == b => self,
            _ => match (self.number(), b.number()) {
                (Some(i), Some(j)) => if i > j { self } else { b },
                _ => Level::new(Max(self, b)),
            },
        }
    }
    pub fn imax(self, b: Level) -> Level {
        if b.is_zero() || self.is_zero() {
            b
        } else if b.never_zero() {
            self.max(b)
        } else {
            Level::new(IMax(self, b))
        }
    }

    pub fn shape(&self) -> &Shape {
        &self.0.shape
    }
    pub fn is_zero(&self) -> bool {
        matches!(self.shape(), Zero)
    }
    /// At least 1, whatever the parameters are.
    pub fn never_zero(&self) -> bool {
        self.0.never_zero
    }
    pub fn size(&self) -> u64 {
        self.0.size
    }
    pub(super) fn mark(&self) -> u64 {
        self.0.mark
    }
    fn number(&self) -> Option<u64> {
        let mut l = self;
        while let Succ(a) = l.shape() {
            l = a;
        }
        l.is_zero().then(|| self.size() - 1)
    }
    fn is_small(&self) -> bool {
        self.size() <= 50
    }

    /// Calls `f` on every parameter and unknown.
    pub fn atoms(&self, f: &mut impl FnMut(&Shape)) {
        match self.shape() {
            Zero => {}
            Succ(a) => a.atoms(f),
            Max(a, b) | IMax(a, b) => {
                a.atoms(f);
                b.atoms(f);
            }
            s => f(s),
        }
    }
    pub fn is_fixed(&self) -> bool {
        self.0.fixed
    }
    pub fn has_meta(&self) -> bool {
        self.0.has_meta
    }

    /// Replaces parameters and unknowns where `f` gives something.
    pub fn replace(&self, f: &impl Fn(&Shape) -> Option<Level>) -> Level {
        if self.is_fixed() {
            return self.clone();
        }
        match self.shape() {
            Zero => self.clone(),
            Succ(a) => a.replace(f).succ(),
            Max(a, b) => a.replace(f).max(b.replace(f)),
            IMax(a, b) => a.replace(f).imax(b.replace(f)),
            s => f(s).unwrap_or_else(|| self.clone()),
        }
    }

    pub fn same(&self, other: &Level, fuel: &mut u64) -> Result<bool, Spent> {
        spend(fuel, self.size().saturating_add(other.size()))?;
        Ok(self == other || (self.at_most(other, fuel)? && other.at_most(self, fuel)?))
    }

    /// Is this <= other for every value of the parameters?
    pub fn at_most(&self, other: &Level, fuel: &mut u64) -> Result<bool, Spent> {
        // An `imax` that is left depends on whether some parameter is zero.
        // Once both cases are settled, only `max` and `+ 1` remain.
        let Some(p) = self.undecided().or_else(|| other.undecided()) else {
            return below(self, other, 0, fuel);
        };
        for value in [Level::zero(), Level::new(copy(&p)).succ()] {
            let set = |l: &Level| l.replace(&|s| (*s == p).then(|| value.clone()));
            spend(fuel, self.size().saturating_add(other.size()))?;
            if !set(self).at_most(&set(other), fuel)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// A parameter that decides whether some `imax` in here is zero.
    fn undecided(&self) -> Option<Shape> {
        match self.shape() {
            Succ(a) => a.undecided(),
            Max(a, b) => a.undecided().or_else(|| b.undecided()),
            IMax(_, b) => b.decider(),
            _ => None,
        }
    }
    fn decider(&self) -> Option<Shape> {
        match self.shape() {
            Param(_) | Meta(_) => Some(copy(self.shape())),
            Max(a, b) => a.decider().or_else(|| b.decider()),
            IMax(_, b) => b.decider(),
            _ => None,
        }
    }
}

fn copy(atom: &Shape) -> Shape {
    match atom {
        Param(p) => Param(p.clone()),
        Meta(m) => Meta(*m),
        _ => Zero,
    }
}

fn spend(fuel: &mut u64, work: u64) -> Result<(), Spent> {
    *fuel = fuel.checked_sub(work).ok_or(Spent)?;
    Ok(())
}

/// a <= b + d, for levels without `imax`. Complete, since each side is then a
/// maximum of parameters and zeros with something added.
fn below(a: &Level, b: &Level, d: i64, fuel: &mut u64) -> Result<bool, Spent> {
    spend(fuel, 1)?;
    Ok(match (a.shape(), b.shape()) {
        (Zero, _) if d >= 0 => true,
        (Max(x, y), _) => below(x, b, d, fuel)? && below(y, b, d, fuel)?,
        (Succ(x), _) => below(x, b, d - 1, fuel)?,
        (_, Succ(y)) => below(a, y, d + 1, fuel)?,
        (_, Max(x, y)) => below(a, x, d, fuel)? || below(a, y, d, fuel)?,
        (x, y) => x == y && d >= 0,
    })
}

impl std::fmt::Display for Level {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let (mut base, mut n) = (self, 0);
        while let Succ(b) = base.shape() {
            (base, n) = (b, n + 1);
        }
        let two = |f: &mut std::fmt::Formatter, word, a: &Level, b: &Level| {
            let open = if n > 0 { "(" } else { "" };
            write!(f, "{open}{word}")?;
            for l in [a, b] {
                match l.shape() {
                    Zero | Param(_) | Meta(_) => write!(f, " {l}")?,
                    _ if l.is_fixed() => write!(f, " {l}")?,
                    _ => write!(f, " ({l})")?,
                }
            }
            write!(f, "{}", if n > 0 { ")" } else { "" })
        };
        match base.shape() {
            Zero => return write!(f, "{n}"),
            Param(p) => write!(f, "{p}")?,
            Meta(_) => write!(f, "_")?,
            Max(a, b) => two(f, "max", a, b)?,
            IMax(a, b) => two(f, "imax", a, b)?,
            Succ(_) => unreachable!(),
        }
        if n > 0 { write!(f, "+{n}") } else { Ok(()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(l: &Level, p: u32, q: u32) -> u32 {
        match l.shape() {
            Zero | Meta(_) => 0,
            Succ(a) => value(a, p, q) + 1,
            Max(a, b) => value(a, p, q).max(value(b, p, q)),
            IMax(a, b) => match value(b, p, q) {
                0 => 0,
                b => b.max(value(a, p, q)),
            },
            Param(n) => if &**n == "p" { p } else { q },
        }
    }

    /// Compares the answers with plain arithmetic, for all small levels.
    #[test]
    fn the_order_of_levels_is_the_order_of_their_values() {
        let mut all = vec![Level::zero(), Level::param("p"), Level::param("q")];
        for _ in 0..2 {
            let old = all.clone();
            all.extend(old.iter().map(|l| l.clone().succ()));
            for a in old.iter().take(9) {
                for b in old.iter().take(9) {
                    // `max` and `imax` take shortcuts, so compare them with the raw shapes.
                    let raw = Level::new(Max(a.clone(), b.clone()));
                    let short = a.clone().max(b.clone());
                    let raw_i = Level::new(IMax(a.clone(), b.clone()));
                    let short_i = a.clone().imax(b.clone());
                    for (p, q) in (0..4).flat_map(|p| (0..4).map(move |q| (p, q))) {
                        assert_eq!(value(&raw, p, q), value(&short, p, q));
                        assert_eq!(value(&raw_i, p, q), value(&short_i, p, q));
                    }
                    all.extend([short, short_i]);
                }
            }
        }
        all.dedup();
        assert!(all.len() > 150);
        for a in &all {
            for b in &all {
                // Two parameters and at most 3 added: values up to 6 tell all apart.
                let truth = (0..7).all(|p| (0..7).all(|q| value(a, p, q) <= value(b, p, q)));
                let mut fuel = 100_000;
                assert_eq!(a.at_most(b, &mut fuel).ok(), Some(truth), "{a} <= {b}");
            }
        }
    }
}
