//! Text to kernel terms and back. Not trusted for soundness, but it decides
//! what a statement says, so read printed statements rather than comments.
use crate::kernel::{Context, Node, Path, Term};
use crate::signature;
use std::collections::HashSet;
use std::rc::Rc;

pub const KEYWORDS: [&str; 6] =
    ["axiom", "def", "theorem", "evidence", "approval", "goal"];
const MAX_SOURCE: usize = 200_000;
const MAX_NESTING: u32 = 1_000;

pub type Pos = (usize, usize);

/// Splits a file at every line that starts with a keyword. Each declaration is
/// parsed alone, so one syntax error can't hide the other results.
pub fn split(file: &str) -> Vec<(usize, String)> {
    let mut chunks: Vec<(usize, Vec<&str>)> = vec![(1, vec![])];
    for (i, line) in file.lines().enumerate() {
        let word = line.split(|c: char| !is_ident(c)).next().unwrap_or("");
        if KEYWORDS.contains(&word) {
            chunks.push((i + 1, vec![]));
        }
        chunks.last_mut().unwrap().1.push(line);
    }
    let blank = |l: &str| l.trim().is_empty() || l.trim_start().starts_with("--");
    for (_, lines) in &mut chunks {
        while lines.last().is_some_and(|l| blank(l)) {
            lines.pop();
        }
    }
    chunks.retain(|(_, l)| !l.is_empty());
    chunks.into_iter().map(|(n, l)| (n, l.join("\n"))).collect()
}

// --------------------------------------------------------------- lexing

#[derive(Clone, PartialEq, Debug)]
enum Tok {
    Ident(String),
    Num(u32),
    Str(String),
    Hole(String),
    Sym(&'static str),
    End,
}

pub struct SyntaxError {
    pub code: &'static str,
    pub pos: Pos,
    pub message: String,
    pub name: Option<String>,
}

fn error<T>(pos: Pos, message: impl Into<String>) -> Result<T, SyntaxError> {
    Err(SyntaxError { code: "syntax", pos, message: message.into(), name: None })
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() && c != 'λ' || matches!(c, '_' | '\'' | '.')
}

fn lex(src: &str) -> Result<Vec<(Tok, Pos)>, SyntaxError> {
    let mut out = vec![];
    let mut end = (1, 1);
    for (l, line) in src.lines().enumerate() {
        let cs: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < cs.len() {
            let pos = (l + 1, i + 1);
            let two: String = cs[i..].iter().take(2).collect();
            let word = |from: usize| -> String {
                cs[from..].iter().take_while(|c| is_ident(**c)).collect()
            };
            let (tok, len) = match cs[i] {
                c if c.is_whitespace() => {
                    i += 1;
                    continue;
                }
                _ if two == "--" => break,
                _ if two == "->" => (Tok::Sym("->"), 2),
                _ if two == "=>" => (Tok::Sym("=>"), 2),
                _ if two == ":=" => (Tok::Sym(":="), 2),
                '→' => (Tok::Sym("->"), 1),
                ':' => (Tok::Sym(":"), 1),
                '(' => (Tok::Sym("("), 1),
                ')' => (Tok::Sym(")"), 1),
                'λ' => (Tok::Ident("fun".into()), 1),
                '"' => {
                    let s: String = cs[i + 1..].iter().take_while(|c| **c != '"').collect();
                    let len = s.chars().count() + 2;
                    if i + len > cs.len() {
                        return error(pos, "this string is not closed on its line");
                    }
                    (Tok::Str(s), len)
                }
                '?' => {
                    let w = word(i + 1);
                    if w.is_empty() {
                        return error(pos, "a hole needs a name, such as ?todo");
                    }
                    let len = w.chars().count() + 1;
                    (Tok::Hole(w), len)
                }
                c if is_ident(c) => {
                    let w = word(i);
                    let len = w.chars().count();
                    match w.parse::<u32>() {
                        Ok(n) => (Tok::Num(n), len),
                        Err(_) if c.is_ascii_digit() => {
                            return error(pos, format!("`{w}` is neither a name nor a small number"));
                        }
                        Err(_) => (Tok::Ident(w), len),
                    }
                }
                c => return error(pos, format!("unexpected character `{c}`")),
            };
            out.push((tok, pos));
            i += len;
        }
        end = (l + 1, cs.len() + 1);
    }
    out.push((Tok::End, end));
    Ok(out)
}

// -------------------------------------------------------------- parsing

struct Expr {
    pos: Pos,
    kind: ExprKind,
}

enum ExprKind {
    Name(String),
    Sort(u32),
    Hole(String),
    App(Box<Expr>, Box<Expr>),
    Lam(String, Box<Expr>, Box<Expr>),
    Pi(String, Box<Expr>, Box<Expr>),
}

struct Parser {
    toks: Vec<(Tok, Pos)>,
    at: usize,
    depth: u32,
}

impl Parser {
    fn peek(&self) -> &Tok {
        &self.toks[self.at].0
    }
    fn pos(&self) -> Pos {
        self.toks[self.at].1
    }
    fn next(&mut self) -> Tok {
        let t = self.peek().clone();
        if self.at + 1 < self.toks.len() {
            self.at += 1;
        }
        t
    }
    fn is(&self, s: &str) -> bool {
        match self.peek() {
            Tok::Sym(x) => *x == s,
            Tok::Ident(x) => x == s,
            _ => false,
        }
    }
    fn expect(&mut self, s: &str) -> Result<(), SyntaxError> {
        if self.is(s) {
            self.next();
            return Ok(());
        }
        error(self.pos(), format!("expected `{s}`, found {}", describe(self.peek())))
    }
    fn name(&mut self) -> Result<String, SyntaxError> {
        let pos = self.pos();
        match self.next() {
            Tok::Ident(n) if !reserved(&n) => Ok(n),
            t => error(pos, format!("expected a name, found {}", describe(&t))),
        }
    }

    fn expr(&mut self) -> Result<Expr, SyntaxError> {
        self.depth += 1;
        if self.depth > MAX_NESTING {
            return error(self.pos(), format!("nested more than {MAX_NESTING} deep"));
        }
        let pos = self.pos();
        let e = if self.is("fun") {
            self.next();
            let mut binders = vec![];
            while self.is("(") {
                binders.extend(self.binder()?);
            }
            if binders.is_empty() {
                return error(self.pos(), "expected a binder with its type, such as (x : A)");
            }
            self.expect("=>")?;
            let body = self.expr()?;
            fold(pos, binders, body, ExprKind::Lam)
        } else if self.binder_ahead() {
            let binders = self.binder()?;
            self.expect("->")?;
            let body = self.expr()?;
            fold(pos, binders, body, ExprKind::Pi)
        } else {
            let left = self.application()?;
            if self.is("->") {
                self.next();
                let right = self.expr()?;
                let kind = ExprKind::Pi("_".into(), Box::new(left), Box::new(right));
                Expr { pos, kind }
            } else {
                left
            }
        };
        self.depth -= 1;
        Ok(e)
    }

    /// Is this `(x y : ...`, and not a term in parentheses?
    fn binder_ahead(&self) -> bool {
        if !self.is("(") {
            return false;
        }
        let rest = &self.toks[self.at + 1..];
        let names = rest.iter().take_while(|(t, _)| matches!(t, Tok::Ident(_))).count();
        names > 0 && rest[names].0 == Tok::Sym(":")
    }

    fn binder(&mut self) -> Result<Vec<(String, Expr)>, SyntaxError> {
        self.expect("(")?;
        let mut names = vec![self.name()?];
        while !self.is(":") {
            names.push(self.name()?);
        }
        self.expect(":")?;
        let start = self.at;
        let mut out = vec![];
        // `(x y : A)` is `(x : A) (y : A)`, so A is read once for each name.
        for n in names {
            self.at = start;
            out.push((n, self.expr()?));
        }
        self.expect(")")?;
        Ok(out)
    }

    fn application(&mut self) -> Result<Expr, SyntaxError> {
        let Some(mut e) = self.atom()? else {
            return error(self.pos(), format!("expected a term, found {}", describe(self.peek())));
        };
        while let Some(a) = self.atom()? {
            e = Expr { pos: e.pos, kind: ExprKind::App(Box::new(e), Box::new(a)) };
        }
        Ok(e)
    }

    fn atom(&mut self) -> Result<Option<Expr>, SyntaxError> {
        let pos = self.pos();
        let kind = match self.peek().clone() {
            Tok::Sym("(") => {
                self.next();
                let e = self.expr()?;
                self.expect(")")?;
                return Ok(Some(e));
            }
            Tok::Hole(n) => ExprKind::Hole(n),
            Tok::Ident(n) if n == "Prop" => ExprKind::Sort(0),
            Tok::Ident(n) if n == "Type" => {
                if let (Tok::Num(k), _) = self.toks[self.at + 1] {
                    if k > 1_000 {
                        return error(pos, "universes above `Type 1000` are not supported");
                    }
                    self.next();
                    ExprKind::Sort(k + 1)
                } else {
                    ExprKind::Sort(1)
                }
            }
            Tok::Ident(n) if !reserved(&n) => ExprKind::Name(n),
            _ => return Ok(None),
        };
        self.next();
        Ok(Some(Expr { pos, kind }))
    }
}

fn reserved(n: &str) -> bool {
    KEYWORDS.contains(&n) || matches!(n, "fun" | "Prop" | "Type" | "by" | "_")
}

fn describe(t: &Tok) -> String {
    match t {
        Tok::Ident(s) => format!("`{s}`"),
        Tok::Num(n) => format!("`{n}`"),
        Tok::Str(_) => "a string".into(),
        Tok::Hole(h) => format!("`?{h}`"),
        Tok::Sym(s) => format!("`{s}`"),
        Tok::End => "the end of the declaration".into(),
    }
}

type Binder = fn(String, Box<Expr>, Box<Expr>) -> ExprKind;

fn fold(pos: Pos, binders: Vec<(String, Expr)>, body: Expr, make: Binder) -> Expr {
    binders.into_iter().rev().fold(body, |body, (x, dom)| Expr {
        pos,
        kind: make(x, Box::new(dom), Box::new(body)),
    })
}

// ------------------------------------------------- names to kernel terms

struct Resolver<'a> {
    scope: Vec<String>,
    known: &'a dyn Fn(&str) -> bool,
}

impl Resolver<'_> {
    fn binder(
        &mut self,
        x: &str,
        dom: &Expr,
        body: &Expr,
    ) -> Result<(Rc<str>, Term, Term), SyntaxError> {
        let dom = self.term(dom)?;
        self.scope.push(x.into());
        let body = self.term(body)?;
        self.scope.pop();
        Ok((x.into(), dom, body))
    }
    fn term(&mut self, e: &Expr) -> Result<Term, SyntaxError> {
        Ok(Term::new(match &e.kind {
            ExprKind::Sort(s) => Node::Sort(*s),
            ExprKind::Hole(h) => Node::Hole(h.as_str().into()),
            ExprKind::Name(n) => match self.scope.iter().rev().position(|x| x == n) {
                Some(i) => Node::Var(i as u32),
                None if (self.known)(n) => Node::Const(n.as_str().into()),
                None => {
                    return Err(SyntaxError {
                        code: "unknown-name",
                        pos: e.pos,
                        message: format!("`{n}` is not in scope"),
                        name: Some(n.clone()),
                    });
                }
            },
            ExprKind::App(f, a) => {
                let f = self.term(f)?;
                Node::App(f, self.term(a)?)
            }
            ExprKind::Lam(x, d, b) => {
                let (x, d, b) = self.binder(x, d, b)?;
                Node::Lam(x, d, b)
            }
            ExprKind::Pi(x, d, b) => {
                let (x, d, b) = self.binder(x, d, b)?;
                Node::Pi(x, d, b)
            }
        }))
    }
}

pub struct Parsed {
    pub keyword: String,
    pub name: String,
    ty: Expr,
    pub has_value: bool,
    value: Option<Expr>,
    pub command: Option<String>,
    /// Whose signature this approval needs.
    pub key: Option<String>,
    /// The files that this evidence pins.
    pub files: Vec<String>,
    /// What it is about: when these change, the evidence expires.
    pub about: Vec<String>,
}

fn paths(p: &mut Parser) -> Result<Vec<String>, SyntaxError> {
    let mut list = vec![];
    while let Tok::Str(f) = p.peek().clone() {
        p.next();
        list.push(f);
    }
    if list.is_empty() {
        return error(p.pos(), "expected a file or folder in quotes, such as \"tests/run.sh\"");
    }
    Ok(list)
}

pub fn parse(src: &str) -> Result<Parsed, SyntaxError> {
    if src.len() > MAX_SOURCE {
        return error((1, 1), format!("a declaration may have {MAX_SOURCE} bytes at most"));
    }
    let mut p = Parser { toks: lex(src)?, at: 0, depth: 0 };
    let pos = p.pos();
    let keyword = match p.next() {
        Tok::Ident(k) if KEYWORDS.contains(&k.as_str()) => k,
        t => {
            return error(
                pos,
                format!("expected one of {}, found {}", KEYWORDS.join(", "), describe(&t)),
            );
        }
    };
    let name = p.name()?;
    p.expect(":")?;
    let ty = p.expr()?;
    let (mut value, mut command, mut key) = (None, None, None);
    let (mut files, mut about) = (vec![], vec![]);
    match keyword.as_str() {
        "def" | "theorem" => {
            p.expect(":=")?;
            value = Some(p.expr()?);
        }
        "approval" => {
            p.expect("by")?;
            let pos = p.pos();
            let Tok::Str(s) = p.next() else {
                return error(pos, "expected a public key in quotes, such as \"ssh-ed25519 AAAA...\"");
            };
            key = signature::public_key(&s);
            if key.is_none() {
                return error(pos, "this is not a public key: paste the line of a .pub file, such as ~/.ssh/id_ed25519.pub");
            }
            // Approving nothing in particular would be a signed blank page.
            p.expect("about")?;
            about = paths(&mut p)?;
        }
        "evidence" => {
            p.expect("by")?;
            let pos = p.pos();
            match p.next() {
                Tok::Str(s) if !s.trim().is_empty() => command = Some(s),
                _ => return error(pos, "expected a command, such as \"cargo test\""),
            }
            for (word, list) in [("using", &mut files), ("about", &mut about)] {
                if p.is(word) {
                    p.next();
                    *list = paths(&mut p)?;
                }
            }
        }
        _ => {}
    }
    if *p.peek() != Tok::End {
        return error(p.pos(), format!("unexpected {}", describe(p.peek())));
    }
    Ok(Parsed { keyword, name, ty, has_value: value.is_some(), value, command, key, files, about })
}

impl Parsed {
    pub fn resolve(
        &self,
        known: &dyn Fn(&str) -> bool,
    ) -> Result<(Term, Option<Term>), SyntaxError> {
        let mut r = Resolver { scope: vec![], known };
        let ty = r.term(&self.ty)?;
        let value = self.value.as_ref().map(|v| r.term(v)).transpose()?;
        Ok((ty, value))
    }

    /// Finds the text for a kernel path, so the kernel needs no positions.
    pub fn position(&self, path: &Path) -> Option<Pos> {
        let mut steps = path.iter();
        let mut e = match *steps.next()? {
            "type" => &self.ty,
            _ => self.value.as_ref()?,
        };
        for step in steps {
            e = match (&e.kind, *step) {
                (ExprKind::App(f, _), "fn") => f,
                (ExprKind::App(_, a), "arg") => a,
                (ExprKind::Lam(_, d, _) | ExprKind::Pi(_, d, _), "domain") => d,
                (ExprKind::Lam(_, _, b), "body") | (ExprKind::Pi(_, _, b), "codomain") => b,
                _ => return None,
            };
        }
        Some(e.pos)
    }
}

// ------------------------------------------------------------- printing

struct Printer {
    names: Vec<String>,
    globals: HashSet<Rc<str>>,
    out: String,
    room: usize,
}

/// Prints a term as source text. Very large terms are cut with `...`.
pub fn show(t: &Term, ctx: &Context) -> String {
    let mut p = Printer { names: context_names(ctx), globals: HashSet::new(), out: String::new(), room: 2_000 };
    p.collect(t, &mut 20_000);
    p.go(t, 0);
    p.out
}

/// An outer name that a nearer one hides is marked with †: it can't be written.
pub fn context_names(ctx: &Context) -> Vec<String> {
    let hidden = |i: usize| ctx[i + 1..].iter().any(|(n, _)| *n == ctx[i].0);
    (0..ctx.len())
        .map(|i| format!("{}{}", ctx[i].0, if hidden(i) || &*ctx[i].0 == "_" { "†" } else { "" }))
        .collect()
}

impl Printer {
    fn collect(&mut self, t: &Term, room: &mut usize) {
        if *room == 0 {
            return;
        }
        *room -= 1;
        match t.node() {
            Node::Const(c) => {
                self.globals.insert(c.clone());
            }
            Node::App(a, b) | Node::Lam(_, a, b) | Node::Pi(_, a, b) => {
                self.collect(a, room);
                self.collect(b, room);
            }
            _ => {}
        }
    }

    /// Precedence: 0 anything, 1 left of an arrow or function position, 2 argument.
    fn go(&mut self, t: &Term, prec: u8) {
        if self.room == 0 {
            if !self.out.ends_with("...") {
                self.out.push_str("...");
            }
            return;
        }
        self.room -= 1;
        let needs = match t.node() {
            Node::Lam(..) | Node::Pi(..) => 0,
            Node::App(..) => 1,
            Node::Sort(s) if *s > 1 => 1,
            _ => 2,
        };
        if prec > needs {
            self.out.push('(');
        }
        match t.node() {
            Node::Var(i) => {
                let name = self.names.iter().rev().nth(*i as usize).cloned();
                self.out.push_str(name.as_deref().unwrap_or("<unbound>"));
            }
            Node::Sort(0) => self.out.push_str("Prop"),
            Node::Sort(1) => self.out.push_str("Type"),
            Node::Sort(s) => self.out.push_str(&format!("Type {}", s - 1)),
            Node::Const(c) => self.out.push_str(c),
            Node::Hole(h) => self.out.push_str(&format!("?{h}")),
            Node::App(f, a) => {
                self.go(f, 1);
                self.out.push(' ');
                self.go(a, 2);
            }
            Node::Lam(x, d, b) => {
                self.out.push_str("fun ");
                self.binder(x, d, " => ", b);
            }
            Node::Pi(x, d, b) if uses(b, 0, &mut 20_000) => self.binder(x, d, " -> ", b),
            Node::Pi(_, d, b) => {
                self.go(d, 1);
                self.out.push_str(" -> ");
                self.names.push("_".into());
                self.go(b, 0);
                self.names.pop();
            }
        }
        if prec > needs {
            self.out.push(')');
        }
    }

    fn binder(&mut self, x: &str, dom: &Term, arrow: &str, body: &Term) {
        let mut name = if x == "_" { "x".to_string() } else { x.to_string() };
        while self.names.contains(&name) || self.globals.contains(name.as_str()) {
            name.push('\'');
        }
        self.out.push_str(&format!("({name} : "));
        self.go(dom, 0);
        self.out.push(')');
        self.out.push_str(arrow);
        self.names.push(name);
        self.go(body, 0);
        self.names.pop();
    }
}

/// Does variable `i` occur? Says yes when it runs out of room, which is safe.
fn uses(t: &Term, i: u32, room: &mut usize) -> bool {
    if t.loose() <= i {
        return false;
    }
    if *room == 0 {
        return true;
    }
    *room -= 1;
    match t.node() {
        Node::Var(j) => *j == i,
        Node::App(a, b) => uses(a, i, room) || uses(b, i, room),
        Node::Lam(_, a, b) | Node::Pi(_, a, b) => uses(a, i, room) || uses(b, i + 1, room),
        _ => false,
    }
}
