//! Writes declarations for another checker, so that nobody has to take this
//! kernel's word for it. One declaration a line, in words with spaces between,
//! operators first:
//!
//!   level  0 | + l | m a b (max) | i a b (imax) | p name
//!   term   V index | S level | C name count level* | A f a | L type body | P type body
//!          N type-name number | R record-name part term (part counts from 0)
//!   line   axiom name count level-name* type
//!          def|theorem name count level-name* type value
//!          data name count level-name* params type count (name type)* recursor
//!   recursor   count level-name* type (fields rule)*
use crate::kernel::{Env, Level, Node, Shape, Term};
use std::rc::Rc;

pub fn level(l: &Level, out: &mut String) {
    let mut two = |op: &str, a, b| {
        out.push_str(op);
        level(a, out);
        level(b, out);
    };
    match l.shape() {
        Shape::Zero => out.push_str("0 "),
        Shape::Succ(a) => {
            out.push_str("+ ");
            level(a, out);
        }
        Shape::Max(a, b) => two("m ", a, b),
        Shape::IMax(a, b) => two("i ", a, b),
        Shape::Param(p) => out.push_str(&format!("p {p} ")),
        Shape::Meta(_) => out.push_str("unknown "),
    }
}

pub fn term(t: &Term, out: &mut String) {
    let mut two = |op: &str, a, b| {
        out.push_str(op);
        term(a, out);
        term(b, out);
    };
    match t.node() {
        Node::Var(i) => out.push_str(&format!("V {i} ")),
        Node::Sort(l) => {
            out.push_str("S ");
            level(l, out);
        }
        Node::Const(c, ls) => {
            out.push_str(&format!("C {c} {} ", ls.len()));
            ls.iter().for_each(|l| level(l, out));
        }
        Node::App(f, a) => two("A ", f, a),
        Node::Lam(_, d, b) => two("L ", d, b),
        Node::Pi(_, d, b) => two("P ", d, b),
        Node::Num(t, n) => out.push_str(&format!("N {t} {n} ")),
        Node::Part(of, i, whole) => {
            out.push_str(&format!("R {of} {i} "));
            term(whole, out);
        }
        Node::Hole(_) | Node::Free(..) => out.push_str("hole "),
    }
}

fn names(ns: &[Rc<str>], out: &mut String) {
    out.push_str(&format!("{} ", ns.len()));
    ns.iter().for_each(|n| out.push_str(&format!("{n} ")));
}

pub fn declaration(word: &str, name: &str, levels: &[Rc<str>], ty: &Term, value: Option<&Term>) -> String {
    let mut out = format!("{word} {name} ");
    names(levels, &mut out);
    term(ty, &mut out);
    if let Some(v) = value {
        term(v, &mut out);
    }
    out.trim_end().into()
}

/// The first half of a data type's line, which is what the author wrote.
pub fn data_head(name: &str, levels: &[Rc<str>], params: usize, ty: &Term, constructors: &[(Rc<str>, Term)]) -> String {
    let mut out = format!("data {name} ");
    names(levels, &mut out);
    out.push_str(&format!("{params} "));
    term(ty, &mut out);
    out.push_str(&format!("{} ", constructors.len()));
    for (c, ty) in constructors {
        out.push_str(&format!("{c} "));
        term(ty, &mut out);
    }
    out
}

/// A data type that `env` has admitted, with the recursor that it was given.
pub fn data(env: &Env, name: &str, params: usize, constructors: &[Rc<str>]) -> Option<String> {
    let d = env.get(name)?;
    let cs: Option<Vec<_>> = constructors.iter().map(|c| Some((c.clone(), env.get(c)?.ty.clone()))).collect();
    let mut out = data_head(name, &d.levels, params, &d.ty, &cs?);
    let rec = env.get(&format!("{name}.rec"))?;
    names(&rec.levels, &mut out);
    term(&rec.ty, &mut out);
    for (_, fields, rule) in rec.rules() {
        out.push_str(&format!("{fields} "));
        term(rule, &mut out);
    }
    Some(out.trim_end().into())
}
