//! Each term exists once: who builds the same term again gets the old one. So the same
//! address means the same term, and what the kernel remembers by address, it remembers
//! for every place where the term turns up.
//!
//! Nothing depends on it that this always works. If a term isn't found here, there are two
//! of it, and the kernel compares them part by part.
use super::{Cell, Node, Term};
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::rc::Rc;

/// With so many terms, it is time to drop those that are in no other use.
const MANY: usize = 1 << 19;
/// More terms than this in use at once, and the kernel gives up. That is a few gigabytes.
const TOO_MANY: usize = 1 << 25;
/// Levels that are larger are not compared here.
const LARGE_LEVEL: u64 = 100;

thread_local! {
    static TERMS: RefCell<Terms> = RefCell::default();
}

#[derive(Default)]
struct Terms {
    all: Known<u64, Term>,
    /// How many were still in use when they were looked through last.
    in_use: usize,
}

impl Terms {
    /// A term that is in use has to stay. If it was built again, it would have another
    /// address, and all that is known about it would have to be found out again.
    fn make_room(&mut self) {
        if self.all.len() >= MANY.max(2 * self.in_use) {
            self.all.retain(|_, t| Rc::strong_count(&t.0) > 1);
            self.in_use = self.all.len();
        }
    }
}

/// A quick way to find what belongs to an address. For names, which others choose, the
/// usual way is used, since someone could look for many that this one mixes up.
pub type Known<K, V> = HashMap<K, V, BuildHasherDefault<Quick>>;

#[derive(Default)]
pub struct Quick(u64);

impl Hasher for Quick {
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.write_u64(*b as u64));
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = mix(self.0, n);
    }
    fn write_u32(&mut self, n: u32) {
        self.write_u64(n as u64);
    }
    fn write_usize(&mut self, n: usize) {
        self.write_u64(n as u64);
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

pub(super) fn mix(a: u64, b: u64) -> u64 {
    let x = (a.rotate_left(23) ^ b).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^ (x >> 29)
}

pub(super) fn mix_text(start: u64, text: &str) -> u64 {
    let word = |b: &[u8]| b.iter().fold(0, |n, b| n << 8 | *b as u64);
    text.as_bytes().chunks(8).fold(mix(start, text.len() as u64), |n, b| mix(n, word(b)))
}

/// A number that is the same for the same terms. It is made from the numbers of the parts,
/// and not from addresses, so it is the same in every run.
pub(super) fn mark(node: &Node) -> u64 {
    let of = |t: &Term| t.0.mark;
    match node {
        Node::Var(i) => mix(1, *i as u64),
        Node::Sort(l) => mix(2, l.mark()),
        Node::Const(c, ls) => ls.iter().fold(mix_text(3, c), |n, l| mix(n, l.mark())),
        Node::App(f, a) => mix(mix(4, of(f)), of(a)),
        Node::Lam(x, a, b) => mix(mix(mix_text(5, x), of(a)), of(b)),
        Node::Pi(x, a, b) => mix(mix(mix_text(6, x), of(a)), of(b)),
        Node::Let(x, a, v, b) => mix(mix(mix(mix_text(7, x), of(a)), of(v)), of(b)),
        Node::Num(t, n) => n.parts().iter().fold(mix_text(8, t), |n, part| mix(n, *part as u64)),
        Node::Text(s) => mix_text(9, s),
        Node::Part(of_type, i, a) => mix(mix(mix_text(10, of_type), *i as u64), of(a)),
        Node::Free(i, x) => mix(mix_text(11, x), *i as u64),
        Node::Hole(x) => mix_text(12, x),
        Node::Unknown(i, x) => mix(mix_text(13, x), *i as u64),
    }
}

/// Are these the same, if the parts are the same objects?
fn same(a: &Node, b: &Node) -> bool {
    let is = |a: &Term, b: &Term| Rc::ptr_eq(&a.0, &b.0);
    match (a, b) {
        (Node::Var(i), Node::Var(j)) => i == j,
        (Node::Sort(l), Node::Sort(m)) => l == m,
        (Node::Const(c, ls), Node::Const(d, ms)) => c == d && ls == ms,
        (Node::App(f, x), Node::App(g, y)) => is(f, g) && is(x, y),
        (Node::Lam(n, d, x), Node::Lam(m, e, y)) | (Node::Pi(n, d, x), Node::Pi(m, e, y)) => {
            is(d, e) && is(x, y) && n == m
        }
        (Node::Let(n, d, v, x), Node::Let(m, e, w, y)) => is(d, e) && is(v, w) && is(x, y) && n == m,
        (Node::Num(t, m), Node::Num(u, n)) => t == u && m == n,
        (Node::Text(s), Node::Text(t)) => s == t,
        (Node::Part(t, i, x), Node::Part(u, j, y)) => i == j && is(x, y) && t == u,
        (Node::Free(i, x), Node::Free(j, y)) => i == j && x == y,
        _ => false,
    }
}

/// The term that says the same and was built before, or else this one.
pub(super) fn once(new: Cell) -> Term {
    let large = match &new.node {
        Node::Sort(l) => l.size() > LARGE_LEVEL,
        Node::Const(_, ls) => ls.iter().any(|l| l.size() > LARGE_LEVEL),
        _ => false,
    };
    // Two holes with one name are still two things to do.
    if large || new.has_hole || new.has_unknown {
        return Term(Rc::new(new));
    }
    TERMS.with_borrow_mut(|terms| {
        terms.make_room();
        match terms.all.get(&new.mark) {
            Some(old) if same(old.node(), &new.node) => old.clone(),
            _ => {
                let mark = new.mark;
                let new = Term(Rc::new(new));
                terms.all.insert(mark, new.clone());
                new
            }
        }
    })
}

/// The same for a term that is there already, and whose parts were found like this.
pub(super) fn again(t: &Term) -> Term {
    let large = matches!(t.node(), Node::Sort(l) if l.size() > LARGE_LEVEL);
    if large || t.has_hole() || t.has_unknown() {
        return t.clone();
    }
    TERMS.with_borrow_mut(|terms| {
        let old = terms.all.entry(t.0.mark).or_insert_with(|| t.clone());
        if same(old.node(), t.node()) { old.clone() } else { t.clone() }
    })
}

/// Are more terms in use than there is room for?
pub(super) fn too_many() -> bool {
    TERMS.with_borrow(|terms| terms.in_use > TOO_MANY)
}

/// Starts from nothing, so that what comes next doesn't depend on what was before.
pub fn forget() {
    drop(TERMS.take());
}
