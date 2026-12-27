//! Writes declarations for another checker, so that nobody has to take this
//! kernel's word for it. One declaration a line, in words with spaces between,
//! operators first:
//!
//!   level  0 | + l | m a b (max) | i a b (imax) | p name
//!   term   V index | S level | C name count level* | A f a | L type body | P type body
//!          N type-name number | Q count character-number* (a text) | R record-name part term (part counts from 0)
//!          E type value body (let)
//!   line   axiom name count level-name* type
//!          def|theorem name count level-name* type value
//!          data name count level-name* params count type* [recursors]
//!          quotient name 0 equality count (name count level-name* type)*
//!          import name module (a fact of Lean's library, which Lean has by itself)
//!   type       name type count (name type)*, where the last are its constructors
//!   recursors  count level-name* count (name type count (constructor fields rule)*)*
use crate::kernel::{DataDecl, DataType, Env, Level, Node, Shape, Term};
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
        Node::Let(_, d, v, b) => {
            two("E ", d, v);
            term(b, out);
        }
        Node::Num(t, n) => out.push_str(&format!("N {t} {n} ")),
        Node::Text(s) => {
            out.push_str(&format!("Q {} ", s.chars().count()));
            s.chars().for_each(|c| out.push_str(&format!("{} ", c as u32)));
        }
        Node::Part(of, i, whole) => {
            out.push_str(&format!("R {of} {i} "));
            term(whole, out);
        }
        Node::Hole(_) | Node::Unknown(..) | Node::Free(..) => out.push_str("hole "),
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

/// The four names that a quotient brings, with their types.
pub fn quotient(env: &Env, name: &str, eq: &str) -> Option<String> {
    let mut out = format!("quotient {name} 0 {eq} 4 ");
    for part in ["", ".mk", ".lift", ".ind"] {
        let d = env.get(&format!("{name}{part}"))?;
        out.push_str(&format!("{name}{part} "));
        names(&d.levels, &mut out);
        term(&d.ty, &mut out);
    }
    Some(out.trim_end().into())
}

/// The first half of the line for data types, which is what the author wrote.
pub fn data_head(d: &DataDecl) -> String {
    let mut out = format!("data {} ", d.types[0].name);
    names(d.levels, &mut out);
    out.push_str(&format!("{} {} ", d.params, d.types.len()));
    for t in d.types {
        out.push_str(&format!("{} ", t.name));
        term(&t.ty, &mut out);
        out.push_str(&format!("{} ", t.constructors.len()));
        for (c, ty) in &t.constructors {
            out.push_str(&format!("{c} "));
            term(ty, &mut out);
        }
    }
    out
}

/// Data types that `env` has admitted, with all the recursors that they were given.
pub fn data(env: &Env, d: &DataDecl) -> Option<String> {
    let ty = |name: &Rc<str>| Some(env.get(name)?.ty.clone());
    let mut types = vec![];
    for t in d.types {
        let constructors = t.constructors.iter().map(|(c, _)| Some((c.clone(), ty(c)?))).collect::<Option<_>>()?;
        types.push(DataType { name: t.name.clone(), ty: ty(&t.name)?, constructors });
    }
    let mut out = data_head(&DataDecl { types: &types, ..*d });
    let own = d.types.iter().map(|t| format!("{}.rec", t.name));
    let held = (1..).map(|i| format!("{}.rec_{i}", d.types[0].name)).take_while(|n| env.get(n).is_some());
    let recursors: Vec<String> = own.chain(held).collect();
    names(&env.get(&recursors[0])?.levels, &mut out);
    out.push_str(&format!("{} ", recursors.len()));
    for name in recursors {
        let rec = env.get(&name)?;
        out.push_str(&format!("{name} "));
        term(&rec.ty, &mut out);
        out.push_str(&format!("{} ", rec.rules().len()));
        for rule in rec.rules() {
            out.push_str(&format!("{} {} ", rule.constructor, rule.fields));
            term(&rule.result, &mut out);
        }
    }
    Some(out.trim_end().into())
}
