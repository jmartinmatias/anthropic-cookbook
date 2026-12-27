//! Reads the files that Lean keeps its libraries in, such as Mathlib's: `.olean`.
//!
//! Such a file is a picture of memory. Each object starts with a header that says what it
//! is, and refers to others by their address. The first 96 bytes say which address the
//! file starts at, and where its outermost object is.
//!
//! Nothing here has to be believed: what comes out is only text in another form, and the
//! kernel checks all of it. But a file may be broken, so every address is looked at before
//! it is used, and an object can only refer to earlier ones, or this might never end.
use crate::engine::{Engine, MAX_BUDGET};
use crate::kernel::{DataDecl, DataType, Failure, Kind, Known, Level, Node, Number, Term, forget};
use crate::sha256;
use crate::syntax::{self, LeftOut};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::LazyLock;

const WAYS: &str = include_str!("../library/lean.lunna0");

type Read<T> = Result<T, String>;

/// Hears of each module that was checked, with the names in it.
type Tell<'a> = &'a mut dyn FnMut(&Loader, &str, &[Rc<str>]);

/// Where an object is, or a small number: then it is odd, and the number is in the rest.
type Place = u64;

const HEADER: usize = 96;
/// Nothing in a file may be nested deeper than this, or the stack would not do.
const DEEPEST: u32 = 100_000;
/// A name may need one that needs another, and so on, but only this often.
const LONGEST_CHAIN: u32 = 10_000;
const LONGEST_NAME: usize = 10_000;
/// The most steps for one name. The longest proof in Lean's own library takes 198 million.
const BUDGET: u64 = 500_000_000;
/// Marks of what an object is. Below these it is a constructor with that number.
const ARRAY: u8 = 246;
const STRING: u8 = 249;
const LARGE_NUMBER: u8 = 250;

/// One module: a file, or up to three that refer to each other.
pub struct Memory {
    /// The address that a file starts at, and its bytes.
    files: Vec<(u64, Vec<u8>)>,
}

impl Memory {
    pub fn open(path: &Path) -> Read<Memory> {
        let mut files = vec![];
        for end in ["olean", "olean.server", "olean.private"] {
            let path = path.with_extension(end);
            if !files.is_empty() && !path.exists() {
                break;
            }
            let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            if bytes.len() < HEADER || !bytes.starts_with(b"olean\x02") {
                return Err(format!("{}: this is no .olean file of version 2", path.display()));
            }
            let start = u64::from_le_bytes(bytes[80..88].try_into().unwrap());
            if start >= 1 << 62 {
                return Err(format!("{}: no file can start at this address", path.display()));
            }
            files.push((start, bytes));
        }
        Ok(Memory { files })
    }

    /// Of its file. If there are several, that of the list of their hashes, one in a line.
    pub fn sha256(&self) -> String {
        let all: Vec<String> = self.files.iter().map(|(_, bytes)| sha256::hex(bytes)).collect();
        if let [one] = &all[..] { one.clone() } else { sha256::hex((all.join("\n") + "\n").as_bytes()) }
    }

    /// The outermost object of the last file, which has everything.
    fn root(&self) -> Read<Place> {
        let (start, _) = self.files.last().unwrap();
        self.word(start + 88)
    }

    fn bytes(&self, at: u64, count: u64) -> Read<&[u8]> {
        let inside = |(start, bytes): &(u64, Vec<u8>)| at >= *start && at - start < bytes.len() as u64;
        let (start, bytes) = self.files.iter().find(|f| inside(f)).ok_or("an address leads out of the file")?;
        let from = (at - start) as usize;
        let to = from.checked_add(count as usize).filter(|to| *to <= bytes.len());
        Ok(&bytes[from..to.ok_or("an object leads out of the file")?])
    }
    fn word(&self, at: u64) -> Read<u64> {
        Ok(u64::from_le_bytes(self.bytes(at, 8)?.try_into().unwrap()))
    }

    /// The mark of an object, and how many others it refers to.
    fn header(&self, p: Place) -> Read<(u8, u64)> {
        if !p.is_multiple_of(8) {
            return Err("an address is not a multiple of 8".into());
        }
        let b = self.bytes(p, 8)?;
        Ok((b[7], b[6] as u64))
    }
    /// What an object refers to with this word.
    fn refers(&self, from: Place, at: u64) -> Read<Place> {
        let to = self.word(at)?;
        if to % 2 == 0 && to >= from { Err("an object refers to a later one".into()) } else { Ok(to) }
    }

    /// The number of a constructor. Those without fields are just that number.
    fn form(&self, p: Place) -> Read<u8> {
        if p % 2 == 1 {
            return u8::try_from(p >> 1).map_err(|_| "a number stands for a constructor".into());
        }
        Ok(self.header(p)?.0)
    }
    fn field(&self, p: Place, i: u64) -> Read<Place> {
        if p % 2 == 1 || i >= self.header(p)?.1 {
            return Err("an object has too few parts".into());
        }
        self.refers(p, p + 8 + 8 * i)
    }
    /// One of the small values that stand after all fields.
    fn flag(&self, p: Place, i: u64) -> Read<u8> {
        let fields = if p % 2 == 1 { return Err("an object has too few parts".into()) } else { self.header(p)?.1 };
        Ok(self.bytes(p + 8 + 8 * fields + i, 1)?[0])
    }

    fn array(&self, p: Place) -> Read<Vec<Place>> {
        if p % 2 == 1 || self.header(p)?.0 != ARRAY {
            return Err("expected an array".into());
        }
        let count = self.word(p + 8)?;
        (0..count).map(|i| self.refers(p, p + 24 + 8 * i)).collect()
    }
    fn list(&self, mut p: Place) -> Read<Vec<Place>> {
        let mut all = vec![];
        while self.form(p)? == 1 {
            all.push(self.field(p, 0)?);
            p = self.field(p, 1)?;
        }
        Ok(all)
    }
    fn string(&self, p: Place) -> Read<&str> {
        if p % 2 == 1 || self.header(p)?.0 != STRING {
            return Err("expected a text".into());
        }
        // The count includes a zero at the end.
        let count = self.word(p + 8)?.checked_sub(1).ok_or("a text has no end")?;
        std::str::from_utf8(self.bytes(p + 32, count)?).map_err(|_| "a text is no UTF-8".into())
    }
    fn number(&self, p: Place) -> Read<Number> {
        if p % 2 == 1 {
            return Ok(Number::small(p >> 1));
        }
        if self.header(p)?.0 != LARGE_NUMBER {
            return Err("expected a number".into());
        }
        // Space, count and address of the parts, which stand after this.
        let count = u32::from_le_bytes(self.bytes(p + 12, 4)?.try_into().unwrap());
        let parts = self.bytes(self.word(p + 16)?, count as u64 * 8)?;
        let parts = parts.chunks(4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).collect();
        Number::from_parts(parts).ok_or("a number is too large for Lunna 0".into())
    }
    fn small(&self, p: Place) -> Read<usize> {
        if p % 2 == 1 { Ok((p >> 1) as usize) } else { Err("expected a small number".into()) }
    }
}

/// What a file says about a name. It is not checked yet.
pub struct Entry {
    pub levels: Vec<Rc<str>>,
    pub ty: Place,
    pub left_out: LeftOut,
    pub what: What,
}

pub enum What {
    Axiom,
    Def(Place),
    Theorem(Place),
    /// Something of this type, but nobody may count on what it is.
    Opaque(Place),
    Quotient,
    /// All types that were declared together, how many parameters they share, and the
    /// constructors of this one.
    Data { all: Vec<Rc<str>>, params: usize, constructors: Vec<Rc<str>> },
    /// Of this type.
    Constructor(Rc<str>),
    /// Of the types that were declared together.
    Recursor(Vec<Rc<str>>),
    /// May break the rules of the logic, and is only there to be run as a program.
    Unsafe,
}

/// A module that was read, but not checked.
pub struct Contents {
    pub memory: Memory,
    /// The name of the module.
    pub called: Rc<str>,
    pub imports: Vec<Rc<str>>,
    pub names: Vec<Rc<str>>,
    places: HashMap<Rc<str>, Place>,
}

/// Makes terms of what is in a module.
pub struct Module {
    pub file: Rc<Contents>,
    // Files share parts, and so should what is made of them.
    known_names: Known<Place, Rc<str>>,
    levels: Known<Place, Level>,
    terms: Known<Place, Term>,
    /// How deep it is reading now.
    depth: u32,
}

impl Module {
    pub fn of(file: Rc<Contents>) -> Module {
        Module { file, known_names: Known::default(), levels: Known::default(), terms: Known::default(), depth: 0 }
    }

    /// `called` is the name of the module.
    pub fn open(path: &Path, called: &str) -> Read<Module> {
        Module::new(Memory::open(path)?, called)
    }

    pub fn new(memory: Memory, called: &str) -> Read<Module> {
        let (mut imports, mut names, mut places) = (vec![], vec![], HashMap::new());
        let file = Contents { memory, called: called.into(), imports: vec![], names: vec![], places: HashMap::new() };
        let mut m = Module::of(Rc::new(file));
        let root = m.file.memory.root()?;
        for i in m.file.memory.array(m.file.memory.field(root, 0)?)? {
            let name = m.file.memory.field(i, 0)?;
            let name = m.name(name)?;
            imports.push(name);
        }
        for c in m.file.memory.array(m.file.memory.field(root, 2)?)? {
            let name = m.file.memory.field(m.base(c)?, 0)?;
            let name = m.name(name)?;
            if places.insert(name.clone(), c).is_some() {
                return Err(format!("`{name}` is there twice"));
            }
            names.push(name);
        }
        let known_names = m.known_names;
        let file = Rc::into_inner(m.file).unwrap();
        Ok(Module { known_names, ..Module::of(Rc::new(Contents { imports, names, places, ..file })) })
    }

    /// Name, levels and type of a constant: each form starts with them.
    fn base(&self, c: Place) -> Read<Place> {
        self.file.memory.field(self.file.memory.field(c, 0)?, 0)
    }

    fn deeper<T>(&mut self, read: impl FnOnce(&mut Module) -> Read<T>) -> Read<T> {
        self.depth += 1;
        let done = if self.depth <= DEEPEST { read(self) } else { Err("something is nested too deeply".into()) };
        self.depth -= 1;
        done
    }

    /// Reads each term anew from here on. So what a name costs doesn't depend on the names
    /// before it.
    fn start_anew(&mut self) {
        self.terms.clear();
        forget();
    }

    /// Types that were declared together: their levels, how many parameters they share, and
    /// each of them with its constructors.
    fn types(&mut self, all: &[Rc<str>]) -> Read<(Vec<Rc<str>>, usize, Vec<DataType>)> {
        let (mut types, mut levels, mut shared) = (vec![], vec![], 0);
        for name in all {
            let Some(Entry { levels: l, ty, what: What::Data { params, constructors, .. }, .. }) = self.entry(name)? else {
                return Err(format!("`{name}` is no type"));
            };
            (levels, shared) = (l, params);
            let mut made = vec![];
            for c in constructors {
                let e = self.entry(&c)?.ok_or(format!("`{c}` is missing"))?;
                made.push((c, self.term(e.ty)?));
            }
            types.push(DataType { name: name.clone(), ty: self.term(ty)?, constructors: made });
        }
        Ok((levels, shared, types))
    }

    pub fn has(&self, name: &str) -> bool {
        self.file.places.contains_key(name)
    }

    pub fn entry(&mut self, name: &str) -> Read<Option<Entry>> {
        let Some(c) = self.file.places.get(name).copied() else { return Ok(None) };
        let (form, body) = (self.file.memory.form(c)?, self.file.memory.field(c, 0)?);
        let base = self.file.memory.field(body, 0)?;
        let levels = self.names_at(self.file.memory.field(base, 1)?)?;
        let ty = self.file.memory.field(base, 2)?;
        let left_out = self.left_out(ty)?;
        let is_unsafe = match form {
            // unsafe, safe, partial
            1 => self.file.memory.flag(body, 0)? != 1,
            0 | 3 | 6 => self.file.memory.flag(body, 0)? != 0,
            5 | 7 => self.file.memory.flag(body, 1)? != 0,
            _ => false,
        };
        let what = match form {
            _ if is_unsafe => What::Unsafe,
            0 => What::Axiom,
            1..=3 => {
                [What::Def, What::Theorem, What::Opaque][form as usize - 1](self.file.memory.field(body, 1)?)
            }
            4 => What::Quotient,
            5 => What::Data {
                all: self.names_at(self.file.memory.field(body, 3)?)?,
                params: self.file.memory.small(self.file.memory.field(body, 1)?)?,
                constructors: self.names_at(self.file.memory.field(body, 4)?)?,
            },
            6 => What::Constructor(self.name(self.file.memory.field(body, 1)?)?),
            7 => What::Recursor(self.names_at(self.file.memory.field(body, 1)?)?),
            _ => return Err(format!("`{name}` is of an unknown kind")),
        };
        Ok(Some(Entry { levels, ty, left_out, what }))
    }

    /// Its type, and what a text has to know to use the name.
    pub fn says(&mut self, name: &str) -> Read<Option<(Term, syntax::Known)>> {
        let Some(e) = self.entry(name)? else { return Ok(None) };
        let left_out = if matches!(e.what, What::Recursor(_)) { LeftOut::default() } else { e.left_out };
        Ok(Some((self.term(e.ty)?, syntax::Known { levels: e.levels.len(), left_out })))
    }

    /// What has to be there before this name, and what comes along with it. Also says if it
    /// is an axiom. None if it is marked as unsafe.
    pub fn needs(&mut self, name: &str) -> Read<Option<(bool, Vec<Rc<str>>)>> {
        let Some(e) = self.entry(name)? else { return Err(format!("`{name}` is missing")) };
        let (mut written, mut along) = (vec![e.ty], vec![]);
        let is_axiom = matches!(e.what, What::Axiom);
        match e.what {
            What::Unsafe => return Ok(None),
            What::Axiom => {}
            What::Def(v) | What::Theorem(v) | What::Opaque(v) => written.push(v),
            What::Quotient => along.extend(["Eq", "Quot", "Quot.mk", "Quot.lift", "Quot.ind"].map(Rc::from)),
            What::Constructor(of) => along.push(of),
            What::Recursor(all) => along = all,
            What::Data { all, constructors, .. } => {
                along.extend(all.iter().map(|t| format!("{t}.rec").into()));
                along.extend((1..).map(|i| format!("{}.rec_{i}", all[0]).into()).take_while(|n: &Rc<str>| self.has(n)));
                along.extend(all.into_iter().chain(constructors));
            }
        }
        along.extend(self.names_in(written)?);
        Ok(Some((is_axiom, along)))
    }

    /// What these terms refer to, found without building them.
    fn names_in(&mut self, mut todo: Vec<Place>) -> Read<Vec<Rc<str>>> {
        let (mut seen, mut all) = (Known::default(), vec![]);
        while let Some(p) = todo.pop() {
            if seen.insert(p, ()).is_some() {
                continue;
            }
            let parts = match self.file.memory.form(p)? {
                5 => 0..2,
                6 | 7 => 1..3,
                8 => 1..4,
                10 => 1..2,
                11 => {
                    all.push(self.name(self.file.memory.field(p, 0)?)?);
                    2..3
                }
                _ => {
                    all.extend(self.term(p)?.node().names().map(Rc::from));
                    continue;
                }
            };
            for i in parts {
                todo.push(self.file.memory.field(p, i)?);
            }
        }
        let mut told = HashSet::new();
        all.retain(|name| told.insert(name.clone()));
        Ok(all)
    }

    fn names_at(&mut self, list: Place) -> Read<Vec<Rc<str>>> {
        self.file.memory.list(list)?.into_iter().map(|p| self.name(p)).collect()
    }

    /// The arguments that a type starts with, by whether Lean finds them by itself.
    fn left_out(&mut self, mut ty: Place) -> Read<LeftOut> {
        let mut all = vec![];
        while self.file.memory.form(ty)? == 7 {
            let found = self.file.memory.flag(ty, 8)? != 0;
            all.push(if found { Some(self.variable(self.file.memory.field(ty, 0)?)?) } else { None });
            ty = self.file.memory.field(ty, 2)?;
        }
        while all.last().is_some_and(Option::is_none) {
            all.pop();
        }
        Ok(all.into())
    }

    /// `Nat.succ`, with its parts in quotes where they would be read as something else.
    fn name(&mut self, p: Place) -> Read<Rc<str>> {
        if let Some(n) = self.known_names.get(&p) {
            return Ok(n.clone());
        }
        let form = self.file.memory.form(p)?;
        let name: Rc<str> = if form == 0 {
            "".into()
        } else {
            let (before, last) = (self.file.memory.field(p, 0)?, self.file.memory.field(p, 1)?);
            let last = match form {
                1 => quoted(self.file.memory.string(last)?),
                2 => self.file.memory.number(last)?.to_string(),
                _ => return Err("expected a name".into()),
            };
            let before = self.deeper(|m| m.name(before))?;
            if before.is_empty() { last.into() } else { format!("{before}.{last}").into() }
        };
        if name.len() > LONGEST_NAME {
            return Err("a name is too long".into());
        }
        self.known_names.insert(p, name.clone());
        Ok(name)
    }

    /// Its name is only for people. Lean makes up long ones for those without a name.
    fn variable(&mut self, p: Place) -> Read<Rc<str>> {
        let name = self.name(p)?;
        Ok(name.split_once("._@").map_or(name.clone(), |(short, _)| short.into()))
    }

    fn level(&mut self, p: Place) -> Read<Level> {
        if let Some(l) = self.levels.get(&p) {
            return Ok(l.clone());
        }
        let form = self.file.memory.form(p)?;
        let mut part = |i| self.file.memory.field(p, i).and_then(|q| self.deeper(|m| m.level(q)));
        let level = match form {
            0 => Level::zero(),
            1 => part(0)?.succ(),
            2 => part(0)?.max(part(1)?),
            3 => part(0)?.imax(part(1)?),
            4 => Level::param(&self.name(self.file.memory.field(p, 0)?)?),
            _ => return Err("a level is unknown".into()),
        };
        self.levels.insert(p, level.clone());
        Ok(level)
    }

    fn term(&mut self, p: Place) -> Read<Term> {
        if let Some(t) = self.terms.get(&p) {
            return Ok(t.clone());
        }
        let t = self.deeper(|m| m.new_term(p))?;
        self.terms.insert(p, t.clone());
        Ok(t)
    }

    fn new_term(&mut self, p: Place) -> Read<Term> {
        let m = &self.file.memory;
        let at = |i| m.field(p, i);
        let node = match m.form(p)? {
            0 => Node::Var(u32::try_from(m.small(at(0)?)?).map_err(|_| "a variable is too far away")?),
            3 => Node::Sort(self.level(at(0)?)?),
            4 => {
                let (name, levels) = (at(0)?, m.list(at(1)?)?);
                let levels: Read<Vec<Level>> = levels.into_iter().map(|l| self.level(l)).collect();
                Node::Const(self.name(name)?, levels?.into())
            }
            5 => {
                let (f, a) = (at(0)?, at(1)?);
                Node::App(self.term(f)?, self.term(a)?)
            }
            form @ (6 | 7) => {
                let (x, ty, body) = (at(0)?, at(1)?, at(2)?);
                let make = if form == 6 { Node::Lam } else { Node::Pi };
                make(self.variable(x)?, self.term(ty)?, self.term(body)?)
            }
            8 => {
                let (x, ty, value, body) = (at(0)?, at(1)?, at(2)?, at(3)?);
                Node::Let(self.variable(x)?, self.term(ty)?, self.term(value)?, self.term(body)?)
            }
            9 => {
                let (form, value) = (m.form(at(0)?)?, m.field(at(0)?, 0)?);
                if form == 0 { Node::Num("Nat".into(), Rc::new(m.number(value)?)) } else { Node::Text(m.string(value)?.into()) }
            }
            // A remark, which means nothing.
            10 => {
                let t = at(1)?;
                return self.term(t);
            }
            11 => {
                let (of, i, whole) = (at(0)?, m.small(at(1)?)?, at(2)?);
                let i = u32::try_from(i).map_err(|_| "a record has fewer parts")?;
                Node::Part(self.name(of)?, i, self.term(whole)?)
            }
            _ => return Err("a term is not finished".into()),
        };
        Ok(Term::new(node))
    }
}

/// A part of a name. If it could be taken for something else, such as a number or several
/// words, it stands in «».
fn quoted(part: &str) -> String {
    let usual = |c: char| c != '.' && (syntax::is_ident(c) || matches!(c, '!' | '?'));
    let plain = !part.starts_with(|c: char| c.is_ascii_digit() || !syntax::is_ident(c)) && part.chars().all(usual) && !part.is_empty();
    if plain { part.into() } else { format!("«{}»", part.replace('»', "»»")) }
}

/// The parts of `lean.lunna0`, each with the name that it comes after.
static PARTS: LazyLock<Vec<(&str, &str)>> =
    LazyLock::new(|| WAYS.split("-- after ").skip(1).filter_map(|part| part.split_once('\n')).collect());

/// Our own proofs about a name of Lean's.
pub(crate) fn proofs_after(name: &str) -> impl Iterator<Item = String> {
    let part = PARTS.iter().find(|(after, _)| *after == name);
    part.into_iter().flat_map(|(_, texts)| syntax::split(texts)).map(|(_, text)| text)
}

/// What may be a name in them, of something that they need.
pub(crate) fn words_after(name: &str) -> Vec<Rc<str>> {
    let Some((_, texts)) = PARTS.iter().find(|(after, _)| *after == name) else { return vec![] };
    let mut told = HashSet::new();
    let lines = texts.lines().filter(|l| !l.trim_start().starts_with("--"));
    let words = lines.flat_map(|l| l.split(|c: char| c.is_whitespace() || "():".contains(c))).filter(|w| told.insert(*w));
    // The others are variables and keywords, and a library may well have a `round` too.
    let words = words.filter(|w| w.contains('.') || w.starts_with(|c: char| c.is_uppercase()));
    // One of our own names may come in with another part.
    let says = |text: &str, word: &str| text.lines().any(|l| l.split(' ').nth(1) == Some(word));
    let part = |word: &str| PARTS.iter().find(|(_, text)| word.starts_with("lunna.") && says(text, word));
    words.map(|w| part(w).map_or(w, |(after, _)| after).into()).collect()
}

/// Where a module is: `Init.Data.Nat` in `Init/Data/Nat.olean`, under one of these folders.
pub fn find(folders: &[PathBuf], module: &str) -> Option<PathBuf> {
    let file: PathBuf = module.split('.').collect();
    folders.iter().map(|f| f.join(&file).with_extension("olean")).find(|p| p.exists())
}

/// What became of a name.
#[derive(Clone, PartialEq)]
pub enum Fate {
    Admitted,
    /// With the code that the kernel gave.
    Refused(&'static str),
    /// It names this one, which was not admitted.
    Blocked(Rc<str>),
    /// Left out, since it is marked as unsafe.
    Skipped,
}

/// Gives modules to the kernel, each after the ones that it imports.
pub struct Loader {
    pub engine: Engine,
    pub folders: Vec<PathBuf>,
    /// The most steps for one name.
    pub budget: u64,
    /// What was admitted without a proof, since the files say that it is an axiom.
    pub axioms: Vec<Rc<str>>,
    pub fates: HashMap<Rc<str>, Fate>,
    pub steps: u64,
    /// Modules that were read, or that are being read.
    done: HashSet<Rc<str>>,
    /// The module that each theorem is from.
    home: HashMap<Rc<str>, Rc<str>>,
    /// How many names wait for the one that is taken now.
    waiting: u32,
}

impl Loader {
    pub fn new(folders: Vec<PathBuf>) -> Loader {
        let mut engine = Engine::default();
        engine.env.forgets_proofs = true;
        Loader::over(engine, folders)
    }

    /// Goes on from what an engine has.
    pub fn over(engine: Engine, folders: Vec<PathBuf>) -> Loader {
        Loader { engine, folders, budget: BUDGET, axioms: vec![], fates: HashMap::new(), steps: 0, done: HashSet::new(), home: HashMap::new(), waiting: 0 }
    }

    /// The axioms that an admitted name rests on.
    pub fn rests_on(&self, name: &str) -> Option<Vec<&str>> {
        self.engine.env.get(name).map(|d| d.assumptions.iter().map(|a| &**a).collect())
    }

    /// Each axiom, and how many admitted names rest on it, without itself.
    pub fn axioms_in_use(&self) -> Vec<(&str, u64)> {
        let mut uses: HashMap<&str, u64> = self.axioms.iter().map(|a| (&**a, 0)).collect();
        for (name, _) in self.fates.iter().filter(|(_, fate)| **fate == Fate::Admitted) {
            for a in self.rests_on(name).unwrap_or_default().into_iter().filter(|a| *a != &**name) {
                *uses.entry(a).or_default() += 1;
            }
        }
        let mut all: Vec<_> = uses.into_iter().collect();
        all.sort_by_key(|(name, n)| (u64::MAX - n, *name));
        all
    }

    /// Checks a module and all that it needs. `tell` hears of each module, with its names.
    pub fn load(&mut self, module: &str, tell: Tell) -> Read<()> {
        if !self.done.insert(module.into()) {
            return Ok(());
        }
        let path = find(&self.folders, module).ok_or(format!("there is no module `{module}`"))?;
        let imports = Module::open(&path, module)?.file.imports.clone();
        for i in imports {
            self.load(&i, tell)?;
        }
        let mut m = Module::open(&path, module)?;
        let (again, new): (Vec<_>, Vec<_>) = m.file.names.iter().cloned().partition(|n| self.fates.contains_key(n));
        for name in again {
            let fate = self.take_again(&mut m, &name)?;
            self.fates.insert(name, fate);
        }
        for name in new {
            self.take(&mut m, &name)?;
        }
        tell(self, module, &m.file.names);
        Ok(())
    }

    /// Checks one name of the modules on the engine's shelf.
    pub(crate) fn take_one(&mut self, name: &Rc<str>) -> Read<Fate> {
        let module = self.engine.shelf.module_of(name).ok_or(format!("`{name}` is missing"))?;
        self.take(&mut Module::of(module), name)?;
        Ok(self.fates[name].clone())
    }

    /// Checks one name, after the names that it needs.
    fn take(&mut self, m: &mut Module, name: &Rc<str>) -> Read<()> {
        if self.fates.contains_key(name) {
            return Ok(());
        }
        // For an import, the shelf says which module counts for a name, even if this one has
        // it too. What was looked at before and what is taken now are then the same.
        if let Some(other) = self.engine.shelf.module_of(name).filter(|other| !Rc::ptr_eq(other, &m.file)) {
            return self.take(&mut Module::of(other), name);
        }
        let Some(e) = m.entry(name)? else { return Ok(()) };
        // If it needs itself in a roundabout way, that is what it waits for.
        self.fates.insert(name.clone(), Fate::Blocked(name.clone()));
        self.waiting += 1;
        if self.waiting > LONGEST_CHAIN {
            return Err(format!("`{name}` is at the end of a chain of names that is too long"));
        }
        // Of a type, or of what comes along with it.
        let types = match &e.what {
            What::Data { all, .. } | What::Recursor(all) => all.clone(),
            What::Constructor(of) => match m.entry(of)?.map(|e| e.what) {
                Some(What::Data { all, .. }) => all,
                _ => return Err(format!("`{name}` belongs to no type")),
            },
            _ => vec![],
        };
        let fate = if matches!(e.what, What::Unsafe) {
            Fate::Skipped
        } else if let Some(first) = types.first() {
            if first != name {
                self.take(m, first)?;
            } else {
                self.take_data(m, &types)?;
            }
            match self.fates.get(first) {
                _ if first == name && self.engine.env.get(name).is_some() => Fate::Admitted,
                _ if self.engine.env.get(name).is_some() => self.compare(m, name, &e)?,
                Some(Fate::Admitted) | None => Fate::Refused("not-brought"),
                Some(Fate::Skipped) => Fate::Skipped,
                Some(fate) if first == name => fate.clone(),
                Some(_) => Fate::Blocked(first.clone()),
            }
        } else {
            let value = match e.what {
                What::Def(v) | What::Theorem(v) | What::Opaque(v) => Some(v),
                _ => None,
            };
            let needs = match e.what {
                What::Quotient => vec!["Eq".into()],
                _ => m.names_in([Some(e.ty), value].into_iter().flatten().collect())?,
            };
            match self.missing(m, &needs)? {
                Some(missing) => Fate::Blocked(missing),
                None => {
                    let kind = match e.what {
                        What::Def(_) => Kind::Def,
                        What::Theorem(_) => Kind::Theorem,
                        What::Opaque(_) => Kind::Opaque,
                        _ => Kind::Axiom,
                    };
                    let done = loop {
                        // What it needs was checked in between.
                        m.start_anew();
                        let ty = m.term(e.ty)?;
                        let value = value.map(|v| m.term(v)).transpose()?;
                        let done = match e.what {
                            What::Quotient if self.engine.env.get("Quot").is_some() => Ok(0),
                            What::Quotient => self.engine.env.add_quotient("Quot", "Eq", self.budget).map(|a| a.steps),
                            _ => self.engine.env.add(name, kind, &e.levels, &ty, value.as_ref(), self.budget),
                        };
                        match done {
                            Err(Failure::Rejected(r)) if self.fetch(&r.closed)? => {}
                            done => break done,
                        }
                    };
                    match self.fate(done) {
                        Fate::Admitted if matches!(e.what, What::Quotient) => self.compare(m, name, &e)?,
                        fate => fate,
                    }
                }
            }
        };
        self.waiting -= 1;
        if fate == Fate::Admitted && matches!(e.what, What::Axiom) {
            self.axioms.push(name.clone());
        }
        if fate == Fate::Admitted && matches!(e.what, What::Theorem(_)) {
            self.home.insert(name.clone(), m.file.called.clone());
        }
        // What a recursor is to prove can't be guessed, so nothing is left out there.
        if fate == Fate::Admitted && !matches!(e.what, What::Recursor(_)) {
            self.engine.left_out.insert(name.clone(), e.left_out);
        }
        self.fates.insert(name.clone(), fate);
        if self.engine.env.get(name).is_some() {
            for word in words_after(name) {
                self.take(m, &word)?;
            }
            for text in proofs_after(name) {
                forget();
                let r = self.engine.declare(&text, MAX_BUDGET, &[])?;
                if r.str("verdict") != Some("admitted") {
                    return Err(format!("a proof about `{name}` fails: {r}"));
                }
            }
        }
        Ok(())
    }

    /// Brings back the proofs of theorems that the kernel had to open. Says if there is one
    /// more than before, since then it is worth another try.
    fn fetch(&mut self, theorems: &[Rc<str>]) -> Read<bool> {
        let mut more = false;
        for name in theorems {
            // One that didn't help the first time won't help again.
            let Some(home) = self.home.remove(name) else { continue };
            let path = find(&self.folders, &home).ok_or(format!("the module `{home}` is gone"))?;
            let mut m = Module::open(&path, &home)?;
            m.start_anew();
            let Some(Entry { levels, what: What::Theorem(proof), .. }) = m.entry(name)? else {
                return Err(format!("the file of `{home}` has changed"));
            };
            let proof = m.term(proof)?;
            more |= self.engine.env.keep_proof(name, &levels, &proof, self.budget).is_ok();
        }
        Ok(more)
    }

    /// The kernel made this one by itself, along with something else. So the file only has to
    /// say the same about it.
    fn compare(&mut self, m: &mut Module, name: &str, e: &Entry) -> Read<Fate> {
        let needs = m.names_in(vec![e.ty])?;
        if let Some(missing) = self.missing(m, &needs)? {
            return Ok(Fate::Blocked(missing));
        }
        m.start_anew();
        let same = self.engine.env.check_says(name, &e.levels, &m.term(e.ty)?, self.budget);
        Ok(self.fate(same))
    }

    /// Another module has brought a name before. It counts for both, so they have to agree.
    fn take_again(&mut self, m: &mut Module, name: &str) -> Read<Fate> {
        let (before, Some(e)) = (self.fates[name].clone(), m.entry(name)?) else {
            return Err(format!("`{name}` is missing"));
        };
        match e.what {
            _ if before == Fate::Skipped && !matches!(e.what, What::Unsafe) => Ok(Fate::Refused("name-taken")),
            What::Unsafe => Ok(before),
            _ if before != Fate::Admitted => Ok(before),
            What::Def(value) => {
                let same = self.compare(m, name, &e)?;
                let needs = m.names_in(vec![value])?;
                if same != Fate::Admitted {
                    return Ok(same);
                }
                if let Some(missing) = self.missing(m, &needs)? {
                    return Ok(Fate::Blocked(missing));
                }
                let value = m.term(value)?;
                let same = self.engine.env.check_is(name, &e.levels, &value, self.budget);
                Ok(self.fate(same))
            }
            _ => self.compare(m, name, &e),
        }
    }

    fn take_data(&mut self, m: &mut Module, all: &[Rc<str>]) -> Read<()> {
        let mut written = vec![];
        for name in all {
            let e = m.entry(name)?.ok_or(format!("`{name}` is missing"))?;
            written.push(e.ty);
            if let What::Data { constructors, .. } = e.what {
                for c in constructors {
                    written.push(m.entry(&c)?.ok_or(format!("`{c}` is missing"))?.ty);
                }
            }
        }
        let mut needs = m.names_in(written)?;
        needs.retain(|n| !all.contains(n));
        let fate = match self.missing(m, &needs)? {
            Some(missing) => Fate::Blocked(missing),
            None => {
                m.start_anew();
                let (levels, params, types) = m.types(all)?;
                let done = self.engine.env.add_data(&DataDecl { levels: &levels, params, types: &types }, self.budget);
                self.fate(done.map(|a| a.steps))
            }
        };
        all.iter().for_each(|t| drop(self.fates.insert(t.clone(), fate.clone())));
        Ok(())
    }

    fn fate(&mut self, done: Result<u64, Failure>) -> Fate {
        match done {
            Ok(steps) => {
                self.steps += steps;
                Fate::Admitted
            }
            Err(Failure::Rejected(r)) => Fate::Refused(r.code),
            Err(Failure::Limit) => Fate::Refused("budget-spent"),
            Err(_) => Fate::Refused("incomplete"),
        }
    }

    /// Takes what is needed first, and says what of it is not there.
    fn missing(&mut self, m: &mut Module, needs: &[Rc<str>]) -> Read<Option<Rc<str>>> {
        for n in needs {
            self.take(m, n)?;
            if self.engine.env.get(n).is_none() {
                return Ok(Some(n.clone()));
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::DEFAULT_BUDGET;
    use crate::kernel::{Level, Node};

    const BOTH: &str = "theorem two_facts : And True True := And.intro True.intro True.intro\n\
        theorem same : And True True := two_facts\n\
        axiom given : And True True\n\
        def from (h : And True True) : Nat := And.rec True True (fun _ => Nat) (fun a b => 7) h\n\
        def seven : Nat := 7\n\
        def opened : Nat := from two_facts\n";

    /// A large library goes without the proofs. One that is brought back later has to be a proof
    /// of the same, and must not rest on more than the theorem is known to rest on.
    #[test]
    fn a_proof_that_is_brought_back_is_checked_again() {
        std::thread::Builder::new().stack_size(1 << 30).spawn(|| {
            let mut e = Engine::default();
            fn read(e: &mut Engine, text: &str) -> Vec<crate::json::Json> {
                let input = |text: String| crate::json::obj([("op", "declare".into()), ("source", text.into()), ("budget", DEFAULT_BUDGET.into())]);
                syntax::split(text).into_iter().map(|(_, text)| e.apply(&input(text)).unwrap()).collect()
            }
            read(&mut e, include_str!("../referee/start.lunna0"));
            e.env.forgets_proofs = true;
            assert!(read(&mut e, BOTH).iter().all(|r| r.str("verdict") == Some("admitted")));
            let name = |n: &str, ls: &[Level]| Term::new(Node::Const(n.into(), ls.into()));
            let of = |f: Term, args: &[Term]| args.iter().fold(f, |f, a| Term::app(f, a.clone()));
            let c = |n: &str| name(n, &[]);
            let one = [Level::num(1)];
            let ty = of(name("Eq", &one), &[c("Nat"), c("opened"), c("seven")]);
            let proof = of(name("Eq.refl", &one), &[c("Nat"), c("seven")]);
            let add = |e: &mut Engine| match e.env.add("t", Kind::Theorem, &[], &ty, Some(&proof), DEFAULT_BUDGET) {
                Err(Failure::Rejected(r)) => r.closed.iter().map(|n| n.to_string()).collect(),
                r => vec![r.is_ok().to_string()],
            };
            assert_eq!(add(&mut e), ["two_facts"]);

            let keep = |e: &mut Engine, theorem: &str, proof: &Term| match e.env.keep_proof(theorem, &[], proof, DEFAULT_BUDGET) {
                Ok(_) => "kept",
                Err(Failure::Rejected(r)) => r.code,
                Err(_) => "other",
            };
            let yes = c("True.intro");
            let good = of(c("And.intro"), &[c("True"), c("True"), yes.clone(), yes.clone()]);
            assert_eq!(keep(&mut e, "two_facts", &yes), "type-mismatch");
            assert_eq!(keep(&mut e, "two_facts", &c("nowhere")), "unknown-name");
            // An axiom, something newer, and the theorem itself.
            assert_eq!(keep(&mut e, "two_facts", &c("given")), "another-proof");
            assert_eq!(keep(&mut e, "two_facts", &c("same")), "another-proof");
            assert_eq!(keep(&mut e, "two_facts", &c("two_facts")), "another-proof");
            assert_eq!(keep(&mut e, "given", &good), "malformed-declaration");
            assert_eq!(keep(&mut e, "seven", &c("seven")), "malformed-declaration");
            assert_eq!(add(&mut e), ["two_facts"]);

            assert_eq!(keep(&mut e, "two_facts", &good), "kept");
            assert_eq!(add(&mut e), ["true"]);
        }).unwrap().join().unwrap();
    }
}
