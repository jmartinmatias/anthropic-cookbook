//! Text to kernel terms and back. Not trusted for soundness, but it decides
//! what a statement says, so read printed statements rather than comments.
use crate::kernel::{Author, Context, DataType, Does, Level, Node, Number, Path, Shape, Step, Term, Turn, Unread};
use crate::signature;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashSet};
use std::rc::Rc;

pub const KEYWORDS: [&str; 10] =
    ["axiom", "def", "theorem", "shortcut", "data", "quotient", "evidence", "approval", "goal", "import"];
/// What a step of a proof can start with, next to `| name`. See `steps.rs`.
pub const STEPS: [&str; 7] = ["take", "use", "split", "rewrite", "have", "let", "auto"];
/// What others call these steps.
const ELSEWHERE: [(&str, &str); 7] = [
    ("take", "intro intros assume fix"),
    ("use", "exact apply refine eapply exists constructor left right show"),
    ("split", "cases rcases obtain induction destruct elim match case"),
    ("rewrite", "rw simp subst unfold"),
    ("have", "assert suffices"),
    ("let", "set pose"),
    ("auto", "rfl reflexivity assumption trivial decide tauto omega simpa exact? aesop"),
];
const MAX_SOURCE: usize = 200_000;
const MAX_NESTING: u32 = 1_000;
/// The type that numbers in the text have.
const NUMBERS: &str = "Nat";
const TEXTS: &str = "String";
/// How many places the arguments that were left out may take: each is a function of
/// all variables in scope.
const MAX_LEFT_OUT: u32 = 200_000;
/// How much all the universe levels of one declaration may add up to.
const MAX_LEVELS: u32 = 2_000;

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
    Num(Number),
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

impl SyntaxError {
    pub fn unknown(name: &str, pos: Pos) -> SyntaxError {
        SyntaxError { code: "unknown-name", pos, message: format!("`{name}` is not in scope"), name: Some(name.into()) }
    }
}

fn error<T>(pos: Pos, message: impl Into<String>) -> Result<T, SyntaxError> {
    Err(SyntaxError { code: "syntax", pos, message: message.into(), name: None })
}

pub(crate) fn is_ident(c: char) -> bool {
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
            // Lean has names such as `List.get!`. Here, no name starts like that.
            let word = |from: usize| -> String {
                cs[from..].iter().take_while(|c| is_ident(**c) || matches!(**c, '!' | '?')).collect()
            };
            let (tok, len) = match cs[i] {
                c if c.is_whitespace() => {
                    i += 1;
                    continue;
                }
                _ if two == "--" => break,
                _ if two == "->" => (Tok::Sym("->"), 2),
                _ if two == "<-" => (Tok::Sym("<-"), 2),
                _ if two == "=>" => (Tok::Sym("=>"), 2),
                _ if two == ":=" => (Tok::Sym(":="), 2),
                '→' => (Tok::Sym("->"), 1),
                '←' => (Tok::Sym("<-"), 1),
                ':' => (Tok::Sym(":"), 1),
                '(' => (Tok::Sym("("), 1),
                ')' => (Tok::Sym(")"), 1),
                '{' => (Tok::Sym("{"), 1),
                '}' => (Tok::Sym("}"), 1),
                ',' => (Tok::Sym(","), 1),
                ';' => (Tok::Sym(";"), 1),
                '+' => (Tok::Sym("+"), 1),
                '|' => (Tok::Sym("|"), 1),
                '@' => (Tok::Sym("@"), 1),
                'λ' => (Tok::Ident("fun".into()), 1),
                '"' => {
                    let (s, len) = quoted(&cs[i..], pos)?;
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
                    match Number::parse(&w) {
                        Some(n) => (Tok::Num(n), len),
                        None if c.is_ascii_digit() => {
                            return error(pos, "this is neither a name nor a number of at most 2,400 digits");
                        }
                        None => (Tok::Ident(w), len),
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

/// Reads what is in quotes, and says how many characters that took.
fn quoted(cs: &[char], (line, column): Pos) -> Result<(String, usize), SyntaxError> {
    let (mut out, mut i) = (String::new(), 1);
    loop {
        let pos = (line, column + i);
        let (c, len) = match (cs.get(i), cs.get(i + 1)) {
            (None, _) => return error((line, column), "this string is not closed on its line"),
            (Some('"'), _) => return Ok((out, i + 1)),
            (Some('\\'), Some('n')) => ('\n', 2),
            (Some('\\'), Some('t')) => ('\t', 2),
            (Some('\\'), Some('r')) => ('\r', 2),
            (Some('\\'), Some(c @ ('"' | '\\'))) => (*c, 2),
            (Some('\\'), Some('u')) => {
                let rest: String = cs[i + 2..].iter().take(12).collect();
                let digits = rest.strip_prefix('{').and_then(|r| r.split_once('}')).map(|(d, _)| d);
                let digits = digits.filter(|d| d.chars().all(|c| c.is_ascii_hexdigit()));
                match digits.and_then(|d| Some((char::from_u32(u32::from_str_radix(d, 16).ok()?)?, d.len()))) {
                    Some((c, digits)) => (c, digits + 4),
                    None => return error(pos, "expected the number of a character, as in `\\u{e9}` for é"),
                }
            }
            (Some('\\'), _) => {
                return error(pos, "after a backslash stands one of n t r u \" or another backslash. Write `\\\\` for one backslash");
            }
            // Two texts that look the same should be the same.
            (Some(c), _) if escaped(*c) != c.to_string() => {
                return error(pos, format!("a character that can't be seen has to be written as `{}`", escaped(*c)));
            }
            (Some(c), _) => (*c, 1),
        };
        out.push(c);
        i += len;
    }
}

/// Any text, written so that it is read as this text and nothing else.
pub(crate) fn quote(text: &str) -> String {
    format!("\"{}\"", text.chars().map(escaped).collect::<String>())
}

/// How a character is written in quotes.
fn escaped(c: char) -> String {
    match c {
        '\'' => c.to_string(),
        '\0' => "\\u{0}".into(),
        _ => c.escape_debug().to_string(),
    }
}

// -------------------------------------------------------------- parsing

#[derive(Clone)]
struct Expr {
    pos: Pos,
    kind: ExprKind,
}

#[derive(Clone)]
enum ExprKind {
    Name(Name),
    Sort(Level),
    Num(Number),
    Text(String),
    /// `Pair.1`, which needs an argument. Counted from 0 here.
    Part(String, u32),
    Hole(String),
    /// What the author leaves out, and what to call it.
    Blank(String),
    App(Box<Expr>, Box<Expr>),
    Lam(Bound, Box<Expr>),
    Pi(Bound, Box<Expr>),
    /// `let x : A := value; body`.
    Let(Bound, Box<Expr>, Box<Expr>),
    /// `by`, and the number of its block of steps.
    Steps(u32),
}

#[derive(Clone)]
struct Name {
    text: String,
    /// The levels, if the author gives them.
    levels: Option<Vec<Level>>,
    /// All arguments are written out, as after `@`.
    whole: bool,
}

/// `(name : ty)`, or `{name : ty}` if it is left out where the name is used.
#[derive(Clone)]
struct Bound {
    name: String,
    ty: Box<Expr>,
    left_out: bool,
}

struct Parser {
    toks: Vec<(Tok, Pos)>,
    at: usize,
    depth: u32,
    /// The level parameters of the declaration.
    levels: Vec<Rc<str>>,
    level_room: u32,
    unknowns: u32,
    /// Is this a value? What a statement says must not depend on a search.
    in_value: bool,
    /// After `by`, and in no parentheses. There, a term ends before the next step, and
    /// another `by` would take the steps that follow.
    bare: bool,
    blocks: Vec<Vec<Step>>,
    /// The terms in all steps, and marks for steps without one.
    words: Vec<Expr>,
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
    fn end(&self) -> Result<(), SyntaxError> {
        match self.peek() {
            Tok::End => Ok(()),
            t => error(self.pos(), format!("unexpected {}", describe(t))),
        }
    }
    fn name(&mut self) -> Result<String, SyntaxError> {
        let pos = self.pos();
        match self.next() {
            Tok::Ident(n) if numbered(&n).is_some() => {
                error(pos, format!("`{n}` can't be a name, since a number after the dot means a part of a record"))
            }
            Tok::Ident(n) if !reserved(&n) => Ok(n),
            t => error(pos, format!("expected a name, found {}", describe(&t))),
        }
    }

    /// A variable with a level's name would make `f Type u` mean two things.
    fn variable(&mut self) -> Result<String, SyntaxError> {
        let pos = self.pos();
        let n = self.name()?;
        if self.levels.contains(&n.as_str().into()) {
            return error(pos, format!("`{n}` is a level here, so a variable needs another name"));
        }
        Ok(n)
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
            while !self.is("=>") {
                match self.peek().clone() {
                    Tok::Ident(n) => {
                        let pos = self.pos();
                        let name = if n == "_" { self.next(); n } else { self.variable()? };
                        let ty = Box::new(Expr { pos, kind: ExprKind::Blank(format!("the type of {name}")) });
                        binders.push(Bound { name, ty, left_out: false });
                    }
                    Tok::Sym("(") => binders.extend(self.binder()?),
                    t => return error(self.pos(), format!("expected a variable, such as x or (x : A), found {}", describe(&t))),
                }
            }
            if binders.is_empty() {
                return error(self.pos(), "expected a variable, such as x or (x : A)");
            }
            self.expect("=>")?;
            let body = self.expr()?;
            fold(pos, binders, body, ExprKind::Lam)
        } else if self.is("let") {
            self.next();
            let name = self.variable()?;
            // `let f (x : A) := b` is `let f := fun (x : A) => b`.
            let (start, binders) = (self.pos(), self.binders()?);
            let ty = self.type_or_blank(&name, start)?;
            self.expect(":=")?;
            let value = self.expr()?;
            if !self.is(";") {
                return error(self.pos(), format!("expected `;` and what `{name}` is for, as in `let x := 2; f x`, found {}", describe(self.peek())));
            }
            self.next();
            let x = Bound { name, ty: Box::new(fold(start, binders.clone(), ty, ExprKind::Pi)), left_out: false };
            let value = fold(start, binders, value, ExprKind::Lam);
            let body = self.expr()?;
            Expr { pos, kind: ExprKind::Let(x, Box::new(value), Box::new(body)) }
        } else if self.is("by") {
            self.next();
            Expr { pos, kind: self.steps()? }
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
                let left = Bound { name: "_".into(), ty: Box::new(left), left_out: false };
                let kind = ExprKind::Pi(left, Box::new(right));
                Expr { pos, kind }
            } else {
                left
            }
        };
        self.depth -= 1;
        Ok(e)
    }

    /// `: A`, or a blank for the type of this name.
    fn type_or_blank(&mut self, name: &str, pos: Pos) -> Result<Expr, SyntaxError> {
        if self.is(":") {
            self.next();
            return self.expr();
        }
        Ok(Expr { pos, kind: ExprKind::Blank(format!("the type of {name}")) })
    }

    /// What stands after `by`: one step or more, up to a `)`, a `;` or the end.
    fn steps(&mut self) -> Result<ExprKind, SyntaxError> {
        if !self.in_value {
            return error(self.pos(), "only a proof or a value can be built by steps, and not what is stated");
        }
        if self.bare {
            return error(self.pos(), "put this `by` in parentheses, as in `(by auto)`, so that it is clear which steps belong to it. After `have h : T`, you can also leave out `:= ...`, and the next steps show T");
        }
        self.bare = true;
        let mut all = vec![];
        loop {
            let pos = self.pos();
            let mark = ExprKind::Blank("step".into());
            let word = match self.peek() {
                Tok::Ident(w) => STEPS.iter().find(|s| *s == w).copied(),
                Tok::Sym("|") => Some("|"),
                _ => None,
            };
            let Some(word) = word else {
                if !all.is_empty() && (self.is(")") || self.is(";") || *self.peek() == Tok::End) {
                    break;
                }
                let hint = if let Tok::Ident(w) = self.peek() { elsewhere(w) } else { None };
                let hint = hint.map_or(String::new(), |s| format!(". Here, this is `{s}`"));
                return error(pos, format!("expected a step ({}, or | with the name of a goal), found {}{hint}", STEPS.join(", "), describe(self.peek())));
            };
            self.next();
            let (at, does) = match word {
                "take" => (self.word(Expr { pos, kind: mark }), Does::Take(self.names()?)),
                "use" => (self.words()?, Does::Use),
                "split" => (self.words()?, Does::Split),
                "rewrite" => {
                    let back = self.is("<-");
                    if back {
                        self.next();
                    }
                    (self.words()?, Does::Rewrite(back))
                }
                "have" => {
                    let name = self.variable()?;
                    let in_value = std::mem::replace(&mut self.in_value, false);
                    let binders = self.binders()?;
                    self.expect(":")?;
                    let ty = self.words_over(&binders, ExprKind::Pi)?;
                    self.in_value = in_value;
                    let value = if self.is(":=") {
                        self.next();
                        Some(self.words_over(&binders, ExprKind::Lam)?)
                    } else {
                        None
                    };
                    (ty, Does::Have(name.as_str().into(), value))
                }
                "let" => {
                    let name = self.variable()?;
                    let binders = self.binders()?;
                    let ty = if self.is(":") {
                        self.next();
                        Some(self.words_over(&binders, ExprKind::Pi)?)
                    } else {
                        None
                    };
                    self.expect(":=")?;
                    (self.words_over(&binders, ExprKind::Lam)?, Does::Let(name.as_str().into(), ty))
                }
                "auto" => {
                    let at = self.word(Expr { pos, kind: mark });
                    let mut facts = vec![];
                    while let Some(e) = self.atom()? {
                        facts.push(self.word(e));
                    }
                    (at, Does::Auto(facts))
                }
                _ => {
                    let name = self.name()?;
                    (self.word(Expr { pos, kind: mark }), Does::Case(name.as_str().into(), self.names()?))
                }
            };
            all.push(Step { at, does });
        }
        self.bare = false;
        self.blocks.push(all);
        Ok(ExprKind::Steps(self.blocks.len() as u32 - 1))
    }

    fn word(&mut self, e: Expr) -> u32 {
        self.words.push(e);
        self.words.len() as u32 - 1
    }

    fn words(&mut self) -> Result<u32, SyntaxError> {
        self.words_over(&[], ExprKind::Lam)
    }

    /// Words that may use the inputs of a name, as those of f in `let f (x : A) := b`.
    fn words_over(&mut self, binders: &[Bound], make: Binder) -> Result<u32, SyntaxError> {
        let pos = self.pos();
        let e = self.expr()?;
        Ok(self.word(fold(pos, binders.to_vec(), e, make)))
    }

    /// Names for new variables, up to the next step.
    fn names(&mut self) -> Result<Vec<Rc<str>>, SyntaxError> {
        let mut all = vec![];
        while let Tok::Ident(n) = self.peek().clone() {
            if STEPS.contains(&n.as_str()) {
                break;
            }
            let n = if n == "_" { self.next(); n } else { self.variable()? };
            all.push(n.as_str().into());
        }
        Ok(all)
    }

    /// `(x : A) {y : B}`, or nothing.
    fn binders(&mut self) -> Result<Vec<Bound>, SyntaxError> {
        let mut binders = vec![];
        while self.is("(") || self.is("{") {
            binders.extend(self.binder()?);
        }
        Ok(binders)
    }

    /// `{a, b}`, or nothing.
    fn braces<T>(
        &mut self,
        item: fn(&mut Self) -> Result<T, SyntaxError>,
    ) -> Result<Option<Vec<T>>, SyntaxError> {
        if !self.is("{") || self.binder_ahead() {
            return Ok(None);
        }
        self.next();
        let mut all = vec![item(self)?];
        while self.is(",") {
            self.next();
            all.push(item(self)?);
        }
        self.expect("}")?;
        Ok(Some(all))
    }

    /// A universe level: `u`, `2`, `u+1`, `max u v`, `imax u v`, or `_` to have it found.
    fn level(&mut self) -> Result<Level, SyntaxError> {
        let mut l = match self.peek().clone() {
            Tok::Ident(w) if (w == "max" || w == "imax") && !self.levels.contains(&w.as_str().into()) => {
                self.next();
                let (a, b) = (self.level_atom()?, self.level_atom()?);
                if w == "max" { a.max(b) } else { a.imax(b) }
            }
            _ => self.level_atom()?,
        };
        if self.is("+") {
            self.next();
            let pos = self.pos();
            let Tok::Num(n) = self.next() else {
                return error(pos, "expected a number after `+`");
            };
            let n = self.level_number(pos, &n)?;
            l = (0..n).fold(l, |l, _| l.succ());
        }
        Ok(l)
    }

    fn level_atom(&mut self) -> Result<Level, SyntaxError> {
        let pos = self.pos();
        self.spend_level(pos, 1)?;
        match self.next() {
            Tok::Num(n) => Ok(Level::num(self.level_number(pos, &n)?)),
            Tok::Ident(w) if w == "_" => {
                self.unknowns += 1;
                Ok(Level::meta(self.unknowns))
            }
            Tok::Ident(w) if self.levels.contains(&w.as_str().into()) => Ok(Level::param(&w)),
            Tok::Ident(w) if !reserved(&w) => error(
                pos,
                format!("`{w}` is not a level of this declaration. Name its levels after its own name, as in `def id {{{w}}}`"),
            ),
            Tok::Sym("(") => {
                self.depth += 1;
                if self.depth > MAX_NESTING {
                    return error(pos, format!("nested more than {MAX_NESTING} deep"));
                }
                let l = self.level()?;
                self.expect(")")?;
                self.depth -= 1;
                Ok(l)
            }
            t => error(pos, format!("expected a universe level, found {}", describe(&t))),
        }
    }

    fn level_number(&mut self, pos: Pos, n: &Number) -> Result<u32, SyntaxError> {
        let n = n.to_string().parse().unwrap_or(u32::MAX);
        self.spend_level(pos, n)?;
        Ok(n)
    }

    fn spend_level(&mut self, pos: Pos, n: u32) -> Result<(), SyntaxError> {
        match self.level_room.checked_sub(n) {
            Some(room) => self.level_room = room,
            None => return error(pos, format!("the universe levels add up to more than {MAX_LEVELS}")),
        }
        Ok(())
    }

    /// The level after `Sort` or `Type`, if there is one.
    fn sort_level(&mut self) -> Result<Option<Level>, SyntaxError> {
        let one = |p: &mut Self| p.level_atom().map(Some);
        match self.peek() {
            Tok::Num(_) => one(self),
            Tok::Ident(w) if w == "_" || self.levels.contains(&w.as_str().into()) => one(self),
            _ => match self.braces(Self::level)? {
                None => Ok(None),
                Some(l) if l.len() == 1 => Ok(l.into_iter().next()),
                Some(_) => error(self.pos(), "expected one universe level"),
            },
        }
    }

    /// Is this `(x y : ...` or `{x y : ...`, and not a level or a term, such as
    /// `(let x : A := ...`?
    fn binder_ahead(&self) -> bool {
        if !self.is("(") && !self.is("{") {
            return false;
        }
        let rest = &self.toks[self.at + 1..];
        let names = rest.iter().take_while(|(t, _)| matches!(t, Tok::Ident(_))).count();
        names > 0 && rest[names].0 == Tok::Sym(":") && rest[0].0 != Tok::Ident("let".into())
    }

    fn binder(&mut self) -> Result<Vec<Bound>, SyntaxError> {
        let left_out = self.is("{");
        self.expect(if left_out { "{" } else { "(" })?;
        let mut names = vec![self.variable()?];
        while !self.is(":") {
            names.push(self.variable()?);
        }
        self.expect(":")?;
        let start = self.at;
        let mut out = vec![];
        // `(x y : A)` is `(x : A) (y : A)`, so A is read once for each name.
        for n in names {
            self.at = start;
            out.push(Bound { name: n, ty: Box::new(self.expr()?), left_out });
        }
        self.expect(if left_out { "}" } else { ")" })?;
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
                let bare = std::mem::replace(&mut self.bare, false);
                let e = self.expr()?;
                self.bare = bare;
                self.expect(")")?;
                return Ok(Some(e));
            }
            Tok::Hole(n) => ExprKind::Hole(n),
            Tok::Num(n) => ExprKind::Num(n),
            Tok::Str(s) => ExprKind::Text(s),
            Tok::Ident(n) if n == "_" => ExprKind::Blank(n),
            Tok::Ident(n) if self.bare && STEPS.contains(&n.as_str()) => return Ok(None),
            Tok::Sym("@") => {
                self.next();
                let text = self.name()?;
                let levels = self.braces(Self::level)?;
                return Ok(Some(Expr { pos, kind: ExprKind::Name(Name { text, levels, whole: true }) }));
            }
            Tok::Ident(n) if n == "Prop" => ExprKind::Sort(Level::zero()),
            Tok::Ident(n) if n == "Type" || n == "Sort" => {
                self.next();
                let kind = match self.sort_level()? {
                    Some(l) if n == "Type" => ExprKind::Sort(l.succ()),
                    Some(l) => ExprKind::Sort(l),
                    None if n == "Type" => ExprKind::Sort(Level::num(1)),
                    None => return error(self.pos(), "`Sort` needs a level, such as `Sort u`"),
                };
                return Ok(Some(Expr { pos, kind }));
            }
            Tok::Ident(n) if numbered(&n).is_some() => {
                let (of, i) = numbered(&n).unwrap();
                let Some(i) = i.parse::<u32>().ok().and_then(|i| i.checked_sub(1)) else {
                    return error(pos, format!("`{n}`: parts are counted from 1"));
                };
                ExprKind::Part(of.into(), i)
            }
            Tok::Ident(n) if !reserved(&n) => {
                self.next();
                let levels = self.braces(Self::level)?;
                return Ok(Some(Expr { pos, kind: ExprKind::Name(Name { text: n, levels, whole: false }) }));
            }
            _ => return Ok(None),
        };
        self.next();
        Ok(Some(Expr { pos, kind }))
    }
}

/// What a step is called here that has another name elsewhere.
pub fn elsewhere(word: &str) -> Option<&'static str> {
    ELSEWHERE.iter().find(|(_, all)| all.split(' ').any(|w| w == word)).map(|(here, _)| *here)
}

/// `Pair.1` as `Pair` and `1`.
fn numbered(n: &str) -> Option<(&str, &str)> {
    n.rsplit_once('.').filter(|(of, i)| !of.is_empty() && !i.is_empty() && i.chars().all(|c| c.is_ascii_digit()))
}

fn reserved(n: &str) -> bool {
    KEYWORDS.contains(&n) || matches!(n, "fun" | "let" | "Prop" | "Type" | "Sort" | "by" | "with" | "_")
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

type Binder = fn(Bound, Box<Expr>) -> ExprKind;

fn fold(pos: Pos, binders: Vec<Bound>, body: Expr, make: Binder) -> Expr {
    binders.into_iter().rev().fold(body, |body, x| Expr { pos, kind: make(x, Box::new(body)) })
}

// ------------------------------------------------ what is left out where

/// For each of the first arguments of a name: what it is called, if it is left out.
pub type LeftOut = Rc<[Option<Rc<str>>]>;

/// What the text has to know about a declared name.
#[derive(Clone, Default)]
pub struct Known {
    /// How many level parameters it has.
    pub levels: usize,
    pub left_out: LeftOut,
}

/// None if there is no such name.
pub type Lookup<'a> = &'a dyn Fn(&str) -> Option<Known>;

/// The arguments that a type starts with, by whether they are in braces.
fn left_out(ty: &Expr) -> LeftOut {
    let (mut all, mut rest) = (vec![], ty);
    while let ExprKind::Pi(x, body) = &rest.kind {
        all.push(x.left_out.then(|| x.name.as_str().into()));
        rest = body;
    }
    while all.last().is_some_and(Option::is_none) {
        all.pop();
    }
    all.into()
}

/// Puts a blank wherever an argument was left out. The text then has the same shape
/// as the kernel's term, so that a path in one leads to the same place in the other.
struct Completer<'a> {
    scope: Vec<String>,
    known: Lookup<'a>,
    own: &'a [(Rc<str>, LeftOut)],
}

impl Completer<'_> {
    fn complete(&mut self, e: Expr) -> Expr {
        let pos = e.pos;
        let kind = match e.kind {
            ExprKind::App(..) | ExprKind::Name(_) => return self.application(e),
            ExprKind::Lam(x, b) => {
                let (x, b) = self.binder(x, b);
                ExprKind::Lam(x, b)
            }
            ExprKind::Pi(x, b) => {
                let (x, b) = self.binder(x, b);
                ExprKind::Pi(x, b)
            }
            ExprKind::Let(x, value, b) => {
                let value = Box::new(self.complete(*value));
                let (x, b) = self.binder(x, b);
                ExprKind::Let(x, value, b)
            }
            kind => kind,
        };
        Expr { pos, kind }
    }

    fn binder(&mut self, x: Bound, body: Box<Expr>) -> (Bound, Box<Expr>) {
        let ty = Box::new(self.complete(*x.ty));
        self.scope.push(x.name.clone());
        let body = Box::new(self.complete(*body));
        self.scope.pop();
        (Bound { ty, ..x }, body)
    }

    fn application(&mut self, e: Expr) -> Expr {
        let (mut head, mut args) = (e, vec![]);
        while let ExprKind::App(f, a) = head.kind {
            args.push(*a);
            head = *f;
        }
        let mut names = LeftOut::default();
        if let ExprKind::Name(n) = &mut head.kind {
            if !n.whole && !self.scope.contains(&n.text) {
                let own = self.own.iter().find(|(t, _)| **t == *n.text).map(|(_, l)| l.clone());
                names = own.or_else(|| (self.known)(&n.text).map(|k| k.left_out)).unwrap_or_default();
            }
            n.whole = true;
        } else {
            head = self.complete(head);
        }
        let pos = head.pos;
        let apply = |f: Expr, a: Expr| Expr { pos, kind: ExprKind::App(Box::new(f), Box::new(a)) };
        let (mut out, mut next) = (head, names.iter().peekable());
        loop {
            while let Some(Some(name)) = next.peek() {
                out = apply(out, Expr { pos, kind: ExprKind::Blank(name.to_string()) });
                next.next();
            }
            let Some(a) = args.pop() else { return out };
            out = apply(out, self.complete(a));
            next.next();
        }
    }
}

// ------------------------------------------------- names to kernel terms

struct Resolver<'a> {
    scope: Vec<String>,
    known: Lookup<'a>,
    /// The data types being declared, and their levels.
    own: &'a [DataText],
    levels: &'a [Rc<str>],
    next: Unread,
    /// Inside of a step a hole is a goal.
    in_steps: bool,
}

impl Resolver<'_> {
    fn binder(
        &mut self,
        x: &Bound,
        body: &Expr,
    ) -> Result<(Rc<str>, Term, Term), SyntaxError> {
        let dom = self.term(&x.ty)?;
        self.scope.push(x.name.clone());
        let body = self.term(body)?;
        self.scope.pop();
        Ok((x.name.as_str().into(), dom, body))
    }

    /// The type of a declaration. Only its first arguments can be in braces.
    fn statement(&mut self, e: &Expr) -> Result<Term, SyntaxError> {
        let ExprKind::Pi(x, body) = &e.kind else { return self.term(e) };
        let dom = self.term(&x.ty)?;
        self.scope.push(x.name.clone());
        let body = self.statement(body)?;
        self.scope.pop();
        Ok(Term::new(Node::Pi(x.name.as_str().into(), dom, body)))
    }
    /// Is `of` a declared name, so that `of.1` can mean something?
    fn record(&self, pos: Pos, of: &str, i: u32) -> Result<(), SyntaxError> {
        if self.scope.iter().any(|x| x == of) {
            return error(pos, format!("write the type first and then the record, as in `Pair.{} {of}`", i + 1));
        }
        if (self.known)(of).is_some() {
            return Ok(());
        }
        Err(SyntaxError::unknown(of, pos))
    }

    /// Something that the text doesn't say: its number, and the term for it.
    fn blank(&mut self, pos: Pos, name: &str) -> Result<(u32, Term), SyntaxError> {
        let n = self.scope.len() as u32;
        self.next.room = self.next.room.checked_sub(n + 1).ok_or_else(|| SyntaxError {
            code: "syntax",
            pos,
            message: "too much is left out in one declaration".into(),
            name: None,
        })?;
        self.next.blanks += 1;
        self.next.size += n as u64;
        let blank = Term::new(Node::Unknown(self.next.blanks, name.into()));
        Ok((self.next.blanks, (0..n).rev().fold(blank, |f, i| Term::app(f, Term::new(Node::Var(i))))))
    }

    fn term(&mut self, e: &Expr) -> Result<Term, SyntaxError> {
        self.next.size += 1;
        Ok(Term::new(match &e.kind {
            ExprKind::Sort(l) => Node::Sort(l.clone()),
            ExprKind::Hole(h) if self.in_steps => {
                let (m, t) = self.blank(e.pos, h)?;
                self.next.holes.push(m);
                return Ok(t);
            }
            ExprKind::Hole(h) => Node::Hole(h.as_str().into()),
            ExprKind::Blank(name) => return Ok(self.blank(e.pos, name)?.1),
            ExprKind::Steps(block) => {
                let (m, t) = self.blank(e.pos, "by")?;
                self.next.scripts.push((m, *block));
                return Ok(t);
            }
            ExprKind::Num(n) => {
                if (self.known)(NUMBERS).is_none() {
                    return Err(SyntaxError {
                        code: "unknown-name",
                        pos: e.pos,
                        message: format!("a number needs `data {NUMBERS} : Type` with `| zero : {NUMBERS}` and `| succ : {NUMBERS} -> {NUMBERS}` before it"),
                        name: Some(NUMBERS.into()),
                    });
                }
                Node::Num(NUMBERS.into(), Rc::new(n.clone()))
            }
            ExprKind::Text(s) => {
                if (self.known)(TEXTS).is_none() {
                    return Err(SyntaxError {
                        code: "unknown-name",
                        pos: e.pos,
                        message: format!("a text needs `data Char : Type` with `| ofNat : Nat -> Char`, and `data {TEXTS} : Type` with `| ofList : List Char -> {TEXTS}`, before it"),
                        name: Some(TEXTS.into()),
                    });
                }
                Node::Text(s.as_str().into())
            }
            ExprKind::Name(Name { text: n, levels: given, .. }) => {
                if let Some(i) = self.scope.iter().rev().position(|x| x == n) {
                    if given.is_some() {
                        return error(e.pos, format!("`{n}` is a variable, so it takes no levels"));
                    }
                    return Ok(Term::new(Node::Var(i as u32)));
                }
                let own = self.own.iter().any(|t| *t.name == **n).then_some(self.levels);
                let Some(wanted) = own.map(<[_]>::len).or_else(|| (self.known)(n).map(|k| k.levels)) else {
                    return Err(SyntaxError::unknown(n, e.pos));
                };
                let levels: Rc<[Level]> = match (given, own) {
                    (Some(l), _) if l.len() != wanted => {
                        return error(e.pos, format!("`{n}` takes {wanted} levels, and here are {}", l.len()));
                    }
                    (Some(l), _) => l.as_slice().into(),
                    (None, Some(own)) => own.iter().map(|l| Level::param(l)).collect(),
                    (None, None) => {
                        let first = self.next.levels + 1;
                        self.next.levels += wanted as u32;
                        (first..=self.next.levels).map(Level::meta).collect()
                    }
                };
                Node::Const(n.as_str().into(), levels)
            }
            ExprKind::Part(of, i) => {
                self.record(e.pos, of, *i)?;
                return error(e.pos, format!("`{of}.{}` needs the record to take it from after it", i + 1));
            }
            ExprKind::App(f, a) if matches!(f.kind, ExprKind::Part(..)) => {
                let ExprKind::Part(of, i) = &f.kind else { unreachable!() };
                self.record(f.pos, of, *i)?;
                Node::Part(of.as_str().into(), *i, self.term(a)?)
            }
            ExprKind::App(f, a) => {
                let f = self.term(f)?;
                Node::App(f, self.term(a)?)
            }
            ExprKind::Lam(x, b) => {
                let (x, d, b) = self.binder(x, b)?;
                Node::Lam(x, d, b)
            }
            ExprKind::Let(x, value, b) => {
                let (x, d, b) = self.binder(x, b)?;
                Node::Let(x, d, self.term(value)?, b)
            }
            ExprKind::Pi(x, _) if x.left_out => {
                return error(x.ty.pos, "only the first arguments of a declaration can be in braces");
            }
            ExprKind::Pi(x, b) => {
                let (x, d, b) = self.binder(x, b)?;
                Node::Pi(x, d, b)
            }
        }))
    }
}

pub struct Parsed {
    pub keyword: String,
    pub name: String,
    /// Its level parameters.
    pub levels: Vec<Rc<str>>,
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
    /// The module of a library that an import looks in.
    pub module: Option<String>,
    /// The equality that a quotient is made with.
    equality: Option<String>,
    /// How many parameters a data type has.
    pub params: usize,
    /// The data types that are declared here: one, or several joined by `with`.
    types: Vec<DataText>,
    /// What is unknown when the text has been read. It goes on from there.
    pub next: Unread,
    blocks: Vec<Vec<Step>>,
    words: Vec<Expr>,
    /// The terms of steps as they were last read, with all that was left out.
    read: RefCell<BTreeMap<u32, Expr>>,
    /// Why one of them could not be read.
    pub unread: RefCell<Option<SyntaxError>>,
}

/// Reads the terms of the steps for the kernel.
pub struct Reader<'a> {
    pub parsed: &'a Parsed,
    pub known: Lookup<'a>,
}

impl Author for Reader<'_> {
    fn steps(&self, block: u32) -> &[Step] {
        &self.parsed.blocks[block as usize]
    }

    fn read(&self, words: u32, names: &[Rc<str>], next: &mut Unread) -> Option<Term> {
        let p = self.parsed;
        let scope: Vec<String> = names.iter().map(|n| n.to_string()).collect();
        let e = p.words[words as usize].clone();
        let e = Completer { scope: scope.clone(), known: self.known, own: &[] }.complete(e);
        let mut r = Resolver { scope, next: std::mem::take(next), in_steps: true, ..p.resolver(self.known) };
        let t = r.term(&e);
        *next = r.next;
        p.read.borrow_mut().insert(words, e);
        t.map_err(|e| *p.unread.borrow_mut() = Some(e)).ok()
    }
}

struct DataText {
    name: Rc<str>,
    ty: Expr,
    /// Full names, and types that start with the parameters.
    constructors: Vec<(Rc<str>, Expr)>,
}

/// `| c : A` or `| c (x : B) : A` for each constructor of `name`.
fn constructors(p: &mut Parser, name: &str, start: Pos, params: &[Bound]) -> Result<Vec<(Rc<str>, Expr)>, SyntaxError> {
    let mut all = vec![];
    while p.is("|") {
        p.next();
        let short = p.name()?;
        let (pos, fields) = (p.pos(), p.binders()?);
        p.expect(":")?;
        let ty = fold(pos, fields, p.expr()?, ExprKind::Pi);
        // What it builds says what the parameters are, so they are never asked for.
        let params = params.iter().map(|x| Bound { left_out: true, ..x.clone() }).collect();
        let ty = fold(start, params, ty, ExprKind::Pi);
        all.push((format!("{name}.{short}").into(), ty));
    }
    Ok(all)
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
    let mut p = Parser { toks: lex(src)?, at: 0, depth: 0, levels: vec![], level_room: MAX_LEVELS, unknowns: 0, in_value: false, bare: false, blocks: vec![], words: vec![] };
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
    let pos = p.pos();
    if keyword == "import" {
        p.expect("from")?;
        let module = Some(p.name()?);
        let ty = Expr { pos, kind: ExprKind::Sort(Level::zero()) };
        p.end()?;
        return Ok(Parsed { module, ..Parsed::new(keyword, name, ty) });
    }
    if let Some(levels) = p.braces(Parser::name)? {
        if matches!(keyword.as_str(), "evidence" | "approval") {
            return error(pos, format!("an {keyword} is about one thing, so it takes no levels"));
        }
        if let Some(l) = levels.iter().find(|l| matches!(l.as_str(), "max" | "imax")) {
            return error(pos, format!("a level can't be named `{l}`"));
        }
        if let Some(l) = levels.iter().enumerate().find_map(|(i, l)| levels[..i].contains(l).then_some(l)) {
            return error(pos, format!("the level `{l}` is named twice"));
        }
        p.levels = levels.iter().map(|l| l.as_str().into()).collect();
    }
    if keyword == "quotient" {
        if !p.levels.is_empty() {
            return error(pos, "a quotient works at all levels, so it takes none here");
        }
        p.expect("by")?;
        let pos = p.pos();
        let equality = Some(p.name()?);
        let ty = Expr { pos, kind: ExprKind::Sort(Level::zero()) };
        p.end()?;
        return Ok(Parsed { equality, ..Parsed::new(keyword, name, ty) });
    }
    // `def f (x : A) : B := b` is `def f : (x : A) -> B := fun (x : A) => b`.
    let (start, binders) = (p.pos(), p.binders()?);
    p.expect(":")?;
    let ty = fold(start, binders.clone(), p.expr()?, ExprKind::Pi);
    let mut types = vec![];
    let (mut value, mut command, mut key) = (None, None, None);
    let (mut files, mut about) = (vec![], vec![]);
    match keyword.as_str() {
        "def" | "theorem" | "shortcut" => {
            p.expect(":=")?;
            p.in_value = true;
            value = Some(fold(start, binders.clone(), p.expr()?, ExprKind::Lam));
        }
        "data" => {
            let first = constructors(&mut p, &name, start, &binders)?;
            types.push(DataText { name: name.as_str().into(), ty: ty.clone(), constructors: first });
            while p.is("with") {
                p.next();
                let name = p.name()?;
                let (start, own) = (p.pos(), p.binders()?);
                if own.len() != binders.len() {
                    return error(start, format!("types that are declared together share their parameters: the first one has {}, and `{name}` has {}", binders.len(), own.len()));
                }
                p.expect(":")?;
                let ty = fold(start, own.clone(), p.expr()?, ExprKind::Pi);
                let constructors = constructors(&mut p, &name, start, &own)?;
                types.push(DataText { name: name.into(), ty, constructors });
            }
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
    p.end()?;
    Ok(Parsed {
        levels: p.levels,
        has_value: value.is_some(),
        value,
        command,
        key,
        files,
        about,
        params: binders.len(),
        types,
        next: Unread { levels: p.unknowns, room: MAX_LEFT_OUT, ..Unread::default() },
        blocks: p.blocks,
        words: p.words,
        ..Parsed::new(keyword, name, ty)
    })
}

/// Replaces a value by what `f` makes of it.
fn change(e: &mut Expr, f: impl FnOnce(Expr) -> Expr) {
    let empty = Expr { pos: e.pos, kind: ExprKind::Sort(Level::zero()) };
    *e = f(std::mem::replace(e, empty));
}

impl Parsed {
    fn new(keyword: String, name: String, ty: Expr) -> Parsed {
        Parsed {
            keyword,
            name,
            levels: vec![],
            ty,
            has_value: false,
            value: None,
            command: None,
            key: None,
            files: vec![],
            about: vec![],
            module: None,
            equality: None,
            params: 0,
            types: vec![],
            next: Unread::default(),
            blocks: vec![],
            words: vec![],
            read: RefCell::default(),
            unread: RefCell::default(),
        }
    }

    pub fn resolve(&mut self, known: Lookup) -> Result<(Term, Option<Term>), SyntaxError> {
        let mut c = Completer { scope: vec![], known, own: &[] };
        change(&mut self.ty, |e| c.complete(e));
        if let Some(v) = &mut self.value {
            change(v, |e| c.complete(e));
        }
        let mut r = self.resolver(known);
        let ty = r.statement(&self.ty)?;
        let value = self.value.as_ref().map(|v| r.term(v)).transpose()?;
        self.next = r.next;
        Ok((ty, value))
    }

    fn resolver<'a>(&'a self, known: Lookup<'a>) -> Resolver<'a> {
        Resolver { scope: vec![], known, own: &[], levels: &self.levels, next: self.next.clone(), in_steps: false }
    }

    /// The names that this brings in, with the arguments that are left out for each.
    pub fn brings_left_out(&self) -> Vec<(Rc<str>, LeftOut)> {
        if self.equality.is_some() {
            // The rest says what these are. For `ind`, it doesn't say what is proved.
            let parts = [("", &["A"][..]), (".mk", &["A"]), (".lift", &["A", "r", "B"]), (".ind", &["A", "r"])];
            let all = |names: &[&str]| names.iter().map(|n| Some((*n).into())).collect();
            return parts.iter().map(|(part, names)| (format!("{}{part}", self.name).into(), all(names))).collect();
        }
        if self.types.is_empty() {
            return vec![(self.name.as_str().into(), left_out(&self.ty))];
        }
        let constructors = self.types.iter().flat_map(|t| &t.constructors);
        self.own().into_iter().chain(constructors.map(|(c, ty)| (c.clone(), left_out(ty)))).collect()
    }

    fn own(&self) -> Vec<(Rc<str>, LeftOut)> {
        self.types.iter().map(|t| (t.name.clone(), left_out(&t.ty))).collect()
    }

    /// Can a name come in with this? Data types bring their constructors and
    /// recursors: `T.rec`, and `T.rec_1` and so on if other types hold them.
    pub fn brings(&self, name: &str) -> bool {
        if self.equality.is_some() {
            return name.strip_prefix(&*self.name).is_some_and(|rest| ["", ".mk", ".lift", ".ind"].contains(&rest));
        }
        let more = |first: &DataText| name.strip_prefix(&*first.name).is_some_and(|n| n.starts_with(".rec_"));
        self.types.first().is_some_and(more)
            || self.types.iter().any(|t| {
                *t.name == *name
                    || name.strip_prefix(&*t.name) == Some(".rec")
                    || t.constructors.iter().any(|(c, _)| **c == *name)
            })
    }

    /// The names of the types that come after the first one, by `with`.
    pub fn others(&self) -> impl Iterator<Item = &str> {
        self.types.iter().skip(1).map(|t| &*t.name)
    }

    /// The place of the equality that a quotient is made with.
    pub fn equality(&self) -> Option<(&str, Pos)> {
        Some((self.equality.as_deref()?, self.ty.pos))
    }

    pub fn resolve_data(&mut self, known: Lookup) -> Result<Vec<DataType>, SyntaxError> {
        let own = self.own();
        let mut c = Completer { scope: vec![], known, own: &own };
        for t in &mut self.types {
            change(&mut t.ty, |e| c.complete(e));
            t.constructors.iter_mut().for_each(|(_, ty)| change(ty, |e| c.complete(e)));
        }
        let mut r = self.resolver(known);
        let types = self.types.iter().map(|t| r.statement(&t.ty)).collect::<Result<Vec<_>, _>>()?;
        r.own = &self.types;
        let mut all = vec![];
        for (t, ty) in self.types.iter().zip(types) {
            let mut constructors = vec![];
            for (name, ty) in &t.constructors {
                constructors.push((name.clone(), r.statement(ty)?));
            }
            all.push(DataType { name: t.name.clone(), ty, constructors });
        }
        Ok(all)
    }

    /// Finds the text for a kernel path, so the kernel needs no positions.
    pub fn position(&self, path: &Path) -> Option<Pos> {
        // A step has its own text, wherever it stands.
        let own = path.iter().rposition(|s| matches!(s, Turn::Words(_)));
        if let Some((i, Turn::Words(w))) = own.map(|i| (i, path[i])) {
            let read = self.read.borrow();
            return Some(follow(read.get(&w).or(self.words.get(w as usize))?, &path[i + 1..]));
        }
        let path: Vec<&str> = path.iter().filter_map(|s| if let Turn::To(to) = s { Some(*to) } else { None }).collect();
        let count = |from: usize, word: &str| path[from..].iter().take_while(|s| **s == word).count();
        let k = count(0, "with");
        let mut steps = path[k..].iter();
        let e = match *steps.next()? {
            "type" => self.types.get(k).map_or(&self.ty, |t| &t.ty),
            "constructor" => {
                let skip = count(k + 1, "next");
                steps = path[k + skip + 1..].iter();
                &self.types.get(k)?.constructors.get(skip)?.1
            }
            _ => self.value.as_ref()?,
        };
        Some(follow(e, &steps.map(|s| Turn::To(s)).collect::<Vec<_>>()))
    }
}

/// The place where these turns lead.
fn follow(e: &Expr, turns: &[Turn]) -> Pos {
    let mut e = e;
    for turn in turns {
        let Turn::To(to) = turn else { break };
        e = match (&e.kind, *to) {
            (ExprKind::App(f, _), "fn") => f,
            (ExprKind::App(_, a), "arg") => a,
            (ExprKind::Lam(x, _) | ExprKind::Pi(x, _) | ExprKind::Let(x, ..), "domain") => &x.ty,
            (ExprKind::Lam(_, b) | ExprKind::Let(_, _, b), "body") | (ExprKind::Pi(_, b), "codomain") => b,
            (ExprKind::Let(_, value, _), "value") => value,
            // Inside of what was filled in, which has no text of its own.
            _ => break,
        };
    }
    e.pos
}

// ------------------------------------------------------------- printing

struct Printer<'a> {
    known: Lookup<'a>,
    names: Vec<String>,
    globals: HashSet<Rc<str>>,
    /// Then `f Type u` could be read as `f (Type u)`.
    has_levels: bool,
    out: String,
    room: usize,
}

/// Prints a term as source text. Very large terms are cut with `...`.
pub fn show(t: &Term, ctx: &Context, known: Lookup) -> String {
    show_type(t, ctx, &[], known)
}

/// Prints the type of a name, with braces around the arguments that are left out.
pub fn show_type(t: &Term, ctx: &Context, left_out: &[Option<Rc<str>>], known: Lookup) -> String {
    let mut p = Printer { known, names: context_names(ctx), globals: HashSet::new(), has_levels: false, out: String::new(), room: 2_000 };
    p.collect(t, &mut 20_000);
    p.arguments(t, left_out);
    p.out
}

/// An outer name that a nearer one hides is marked with †: it can't be written.
pub fn context_names(ctx: &Context) -> Vec<String> {
    let hidden = |i: usize| ctx[i + 1..].iter().any(|x| x.name == ctx[i].name);
    (0..ctx.len())
        .map(|i| format!("{}{}", ctx[i].name, if hidden(i) || &*ctx[i].name == "_" { "†" } else { "" }))
        .collect()
}

impl Printer<'_> {
    fn collect(&mut self, t: &Term, room: &mut usize) {
        if *room == 0 {
            return;
        }
        *room -= 1;
        match t.node() {
            Node::Const(c, ls) => {
                self.globals.insert(c.clone());
                self.has_levels |= ls.iter().any(|l| !l.is_fixed());
            }
            Node::Sort(l) => self.has_levels |= !l.is_fixed(),
            Node::Part(of, ..) => drop(self.globals.insert(of.clone())),
            _ => {}
        }
        t.node().parts().for_each(|(part, _)| self.collect(part, room));
    }

    fn arguments(&mut self, t: &Term, left_out: &[Option<Rc<str>>]) {
        let (Node::Pi(x, d, b), [first, rest @ ..]) = (t.node(), left_out) else { return self.go(t, 0) };
        match first {
            Some(_) => self.binder(x, d, ["{", "} -> "], |p| p.arguments(b, rest)),
            None if uses(b, 0, &mut 20_000) => self.binder(x, d, ["(", ") -> "], |p| p.arguments(b, rest)),
            None => self.arrow(d, |p| p.arguments(b, rest)),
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
        // It stands for a value here, with whatever variables that may use.
        let mut head = t;
        while let Node::App(f, _) = head.node() {
            head = f;
        }
        if let Node::Unknown(_, name) = head.node() {
            return self.out.push_str(if name.starts_with('?') { name } else { "_" });
        }
        let needs = match t.node() {
            Node::Lam(..) | Node::Pi(..) | Node::Let(..) => 0,
            Node::App(..) | Node::Part(..) => 1,
            Node::Sort(l) if !l.is_zero() && (self.has_levels || *l != Level::num(1)) => 1,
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
            Node::Sort(l) => match l.shape() {
                Shape::Zero => self.out.push_str("Prop"),
                Shape::Succ(l) if l.is_zero() => self.out.push_str("Type"),
                Shape::Succ(l) => self.sort("Type", l),
                _ => self.sort("Sort", l),
            },
            Node::Const(c, ls) => {
                if (self.known)(c).is_some_and(|k| !k.left_out.is_empty()) {
                    self.out.push('@');
                }
                self.out.push_str(c);
                if !ls.is_empty() {
                    let ls: Vec<String> = ls.iter().map(Level::to_string).collect();
                    self.out.push_str(&format!("{{{}}}", ls.join(", ")));
                }
            }
            Node::Free(_, x) => self.out.push_str(x),
            Node::Num(_, n) => {
                let n = n.to_string();
                self.room = self.room.saturating_sub(n.len() / 8);
                self.out.push_str(&n);
            }
            Node::Text(s) => {
                self.room = self.room.saturating_sub(s.len() / 8);
                self.out.push('"');
                s.chars().for_each(|c| self.out.push_str(&escaped(c)));
                self.out.push('"');
            }
            Node::Hole(h) => self.out.push_str(&format!("?{h}")),
            Node::Unknown(..) => unreachable!("handled above"),
            Node::App(f, a) => {
                self.go(f, 1);
                self.out.push(' ');
                self.go(a, 2);
            }
            Node::Part(of, i, a) => {
                self.out.push_str(&format!("{of}.{} ", i + 1));
                self.go(a, 2);
            }
            Node::Lam(x, d, b) => {
                self.out.push_str("fun ");
                self.binder(x, d, ["(", ") => "], |p| p.go(b, 0));
            }
            Node::Pi(x, d, b) if uses(b, 0, &mut 20_000) => self.binder(x, d, ["(", ") -> "], |p| p.go(b, 0)),
            Node::Pi(_, d, b) => self.arrow(d, |p| p.go(b, 0)),
            Node::Let(x, ty, value, b) => {
                let name = self.new_name(x);
                self.out.push_str(&format!("let {name} : "));
                self.go(ty, 0);
                self.out.push_str(" := ");
                self.go(value, 0);
                self.out.push_str("; ");
                self.names.push(name);
                self.go(b, 0);
                self.names.pop();
            }
        }
        if prec > needs {
            self.out.push(')');
        }
    }

    fn sort(&mut self, word: &str, l: &Level) {
        let level = l.to_string();
        let simple = level.chars().all(is_ident);
        self.out.push_str(&if simple { format!("{word} {level}") } else { format!("{word} {{{level}}}") });
    }

    fn arrow(&mut self, dom: &Term, body: impl FnOnce(&mut Self)) {
        self.go(dom, 1);
        self.out.push_str(" -> ");
        self.names.push("_".into());
        body(self);
        self.names.pop();
    }

    /// A name that means nothing else here.
    fn new_name(&self, x: &str) -> String {
        let mut name = if x == "_" { "x".to_string() } else { x.to_string() };
        while self.names.contains(&name) || self.globals.contains(name.as_str()) {
            name.push('\'');
        }
        name
    }

    fn binder(&mut self, x: &str, dom: &Term, [open, close]: [&str; 2], body: impl FnOnce(&mut Self)) {
        let name = self.new_name(x);
        self.out.push_str(&format!("{open}{name} : "));
        self.go(dom, 0);
        self.out.push_str(close);
        self.names.push(name);
        body(self);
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
    matches!(t.node(), Node::Var(j) if *j == i) || t.node().parts().any(|(part, under)| uses(part, i + under, room))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever stands around it, each character is read as itself.
    #[test]
    fn any_text_in_quotes_is_read_as_it_was() {
        let all: Vec<char> = (0..=0x10ffff).filter_map(char::from_u32).collect();
        let odd = ['"', '\\', 'n', 'u', '{', '}', '\n', '\'', '-'];
        let pairs = odd.iter().flat_map(|a| odd.iter().flat_map(move |b| [*a, *b, 'x']));
        for part in all.chunks(5000).map(|c| c.to_vec()).chain([pairs.collect()]) {
            let text: String = part.iter().collect();
            let written: Vec<char> = quote(&text).chars().chain("\" rest".chars()).collect();
            let (read, len) = quoted(&written, (1, 1)).ok().unwrap();
            assert!(read == text && len == written.len() - 6);
        }
    }
}
