//! Facts of a library in a ledger, such as `import Nat.add_comm from Init`.
//!
//! The kernel checks the fact and all that it needs, now and at every replay. The input names
//! the modules that hold them, each with the SHA-256 of its file, so the same files are read
//! each time, wherever they are. `Search` finds out which ones these are. Nobody has to
//! believe it: with the wrong ones, the import is refused.
use crate::engine::Engine;
use crate::kernel::Term;
use crate::syntax::{self, Known};
use crate::library::{self, Contents, Fate, Loader, Memory, Module, find};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;

type Read<T> = Result<T, String>;

/// The modules that a history has read, and what came out of them.
#[derive(Clone, Default)]
pub struct Shelf {
    /// Where the files are. This is no part of the history.
    pub folders: Vec<PathBuf>,
    modules: HashMap<Rc<str>, Rc<Contents>>,
    /// The module of each name.
    place: HashMap<Rc<str>, Rc<Contents>>,
    pub(crate) fates: HashMap<Rc<str>, Fate>,
}

/// Why a fact can't be imported.
pub enum Obstacle {
    /// None of the modules has this name.
    Unknown(Rc<str>),
    /// It may break the rules of the logic.
    Unsafe(Rc<str>),
    /// The ledger has another one of this name.
    Taken(Rc<str>),
    /// It is an axiom, and the policy is sealed.
    Sealed,
    /// These axioms are needed, and nobody has said yes to them. Each with its module.
    Axioms(Vec<(Rc<str>, Rc<str>)>),
    /// The kernel refused this one.
    Refused(Rc<str>, &'static str),
}

/// Something that a fact needs.
struct Needed {
    name: Rc<str>,
    module: Rc<str>,
    axiom: bool,
}

enum Todo {
    Need(Rc<str>),
    /// A word in one of our own proofs. It may be the name of something, or a variable.
    Word(Rc<str>),
    /// All that it needs has been seen to.
    Ready(Needed),
}

/// The name and all that it needs, each after what it needs itself. What `had` knows is there
/// already, and `place` gives the module of a name.
fn needed(
    name: &str,
    had: impl Fn(&str) -> bool,
    mut place: impl FnMut(&str) -> Read<Option<Rc<Contents>>>,
) -> Read<Result<Vec<Needed>, Obstacle>> {
    let (mut all, mut seen) = (vec![], HashSet::new());
    let mut todo = vec![Todo::Need(name.into())];
    while let Some(next) = todo.pop() {
        let (name, is_word) = match next {
            Todo::Ready(n) => {
                todo.extend(library::words_after(&n.name).into_iter().map(Todo::Word));
                all.push(n);
                continue;
            }
            Todo::Need(name) => (name, false),
            Todo::Word(name) => (name, true),
        };
        if had(&name) || seen.contains(&name) {
            continue;
        }
        let Some(m) = place(&name)? else {
            if is_word {
                continue;
            }
            return Ok(Err(Obstacle::Unknown(name)));
        };
        seen.insert(name.clone());
        let module = m.called.clone();
        let Some((axiom, needs)) = Module::of(m).needs(&name)? else { return Ok(Err(Obstacle::Unsafe(name))) };
        todo.push(Todo::Ready(Needed { name, module, axiom }));
        todo.extend(needs.into_iter().map(Todo::Need));
    }
    Ok(Ok(all))
}

/// Does the same to all, on all processors.
fn in_parallel<T: Sync, U: Send>(all: &[T], work: impl Fn(&T) -> U + Sync) -> Vec<U> {
    let workers = std::thread::available_parallelism().map_or(1, usize::from);
    let share = all.len().div_ceil(workers).max(1);
    std::thread::scope(|s| {
        let each: Vec<_> = all.chunks(share).map(|part| s.spawn(|| part.iter().map(&work).collect::<Vec<U>>())).collect();
        each.into_iter().flat_map(|w| w.join().unwrap()).collect()
    })
}

fn read_all(paths: &[PathBuf]) -> Read<Vec<(Memory, String)>> {
    let read = |path: &PathBuf| Memory::open(path).map(|m| { let sha256 = m.sha256(); (m, sha256) });
    in_parallel(paths, read).into_iter().collect()
}

impl Shelf {
    /// Puts modules on the shelf, if their files are the ones that were meant.
    fn put(&mut self, modules: &[(String, String)]) -> Read<()> {
        let mut found = vec![];
        for (name, _) in modules {
            if self.modules.contains_key(&**name) {
                return Err(format!("the module `{name}` is given twice"));
            }
            found.push(find(&self.folders, name).ok_or(match self.folders.is_empty() {
                true => format!("this needs the module `{name}`. Say where the library is, with `--library FOLDERS` or in the variable LUNNA_LIBRARY"),
                false => format!("this needs the module `{name}`, which is not in {:?}", self.folders),
            })?);
        }
        for ((name, wanted), (memory, sha256)) in modules.iter().zip(read_all(&found)?) {
            if sha256 != *wanted {
                return Err(format!("the file of the module `{name}` is not the one that was used: it is from another version of the library, or was changed"));
            }
            let m = Module::new(memory, name)?;
            for n in &m.file.names {
                self.place.entry(n.clone()).or_insert_with(|| m.file.clone());
            }
            self.modules.insert(name.as_str().into(), m.file);
        }
        Ok(())
    }

    pub(crate) fn module_of(&self, name: &str) -> Option<Rc<Contents>> {
        self.place.get(name).cloned()
    }
}

impl Engine {
    /// Imports a fact with all that it needs, or leaves everything as it was.
    pub(crate) fn import(&mut self, name: &str, modules: &[(String, String)]) -> Read<Result<Imported, Obstacle>> {
        let before = self.clone();
        let done = self.try_import(name, modules);
        if !matches!(done, Ok(Ok(_))) {
            *self = before;
        }
        done
    }

    fn try_import(&mut self, name: &str, modules: &[(String, String)]) -> Read<Result<Imported, Obstacle>> {
        self.shelf.put(modules)?;
        let shelf = &self.shelf;
        let all = match needed(name, |n| shelf.fates.contains_key(n), |n| Ok(shelf.module_of(n)))? {
            Ok(all) => all,
            Err(obstacle) => return Ok(Err(obstacle)),
        };
        let own = |n: &str| library::proofs_after(n).filter_map(|text| Some(text.split(' ').nth(1)?.into())).collect();
        let mut names = all.iter().flat_map(|n| [vec![n.name.clone()], own(&n.name)].concat());
        if let Some(taken) = names.find(|n| self.is_taken(n)) {
            return Ok(Err(Obstacle::Taken(taken)));
        }
        if self.sealed && all.iter().any(|n| n.axiom && *n.name == *name) {
            return Ok(Err(Obstacle::Sealed));
        }
        let axioms = all.iter().filter(|n| n.axiom && *n.name != *name);
        let axioms: Vec<_> = axioms.map(|n| (n.name.clone(), n.module.clone())).collect();
        if !axioms.is_empty() {
            return Ok(Err(Obstacle::Axioms(axioms)));
        }

        let fates = std::mem::take(&mut self.shelf.fates);
        let mut loader = Loader::over(std::mem::take(self), vec![]);
        loader.fates = fates;
        for n in &all {
            let obstacle = match loader.take_one(&n.name)? {
                Fate::Admitted => continue,
                Fate::Refused(code) => Obstacle::Refused(n.name.clone(), code),
                Fate::Blocked(by) => Obstacle::Refused(by, "blocked"),
                Fate::Skipped => Obstacle::Unsafe(n.name.clone()),
            };
            return Ok(Err(obstacle));
        }
        // Looked at once more, by what the kernel was really given.
        if loader.axioms.iter().any(|a| **a != *name || loader.engine.sealed) {
            return Err("an axiom came in unasked, which is a bug in Lunna 0".into());
        }
        let steps = loader.steps;
        let fates = std::mem::take(&mut loader.fates);
        *self = loader.engine;
        self.shelf.fates = fates;
        Ok(Ok(Imported { new: all.len(), steps }))
    }
}

pub struct Imported {
    /// How many names came in.
    pub new: usize,
    pub steps: u64,
}

/// Finds the modules that a fact needs.
pub struct Search {
    folders: Vec<PathBuf>,
    /// For a module: where each name is that it knows of, itself or by what it imports.
    known: HashMap<String, Rc<HashMap<Rc<str>, Rc<str>>>>,
    /// Those that something was found in.
    open: HashMap<Rc<str>, Rc<Contents>>,
}

impl Search {
    pub fn new(folders: Vec<PathBuf>) -> Search {
        Search { folders, known: HashMap::new(), open: HashMap::new() }
    }

    fn module(&mut self, name: &str) -> Read<Option<Rc<Contents>>> {
        if let Some(m) = self.open.get(name) {
            return Ok(Some(m.clone()));
        }
        let Some(path) = find(&self.folders, name) else { return Ok(None) };
        Ok(Some(Module::open(&path, name)?.file))
    }

    /// Notes where the names are that a module knows of. Says if there is such a module.
    fn note(&mut self, module: &str) -> Read<bool> {
        if self.known.contains_key(module) {
            return Ok(true);
        }
        if find(&self.folders, module).is_none() {
            return Ok(false);
        }
        let mut place: HashMap<Rc<str>, Rc<str>> = HashMap::new();
        let (mut todo, mut seen): (Vec<Rc<str>>, HashSet<Rc<str>>) = (vec![module.into()], HashSet::new());
        while let Some(name) = todo.pop() {
            if seen.insert(name.clone()) {
                let m = self.module(&name)?.ok_or(format!("there is no module `{name}`, and `{module}` needs it"))?;
                todo.extend(m.imports.iter().cloned());
                for n in &m.names {
                    place.entry(n.clone()).or_insert_with(|| name.clone());
                }
            }
        }
        self.known.insert(module.into(), Rc::new(place));
        Ok(true)
    }

    /// The facts with all these words in their name, the shortest first: name, module and
    /// statement. Nothing of this is checked.
    pub fn find(&mut self, module: &str, words: &[&str]) -> Read<Vec<(String, String, String)>> {
        if !self.note(module)? {
            return Err(format!("there is no module `{module}` in {:?}", self.folders));
        }
        let place = self.known[module].clone();
        // Lean's helpers are of no use to others.
        let helper = |n: &str| n.split('.').any(|part| part.starts_with('_') || part.starts_with("match_"));
        let mut all: Vec<_> = place.iter().filter(|(n, _)| words.iter().all(|w| n.contains(w)) && !helper(n)).collect();
        all.sort_by_key(|(n, _)| (n.chars().count(), (*n).clone()));
        let mut found = vec![];
        for (name, module) in all {
            found.push((name.to_string(), module.to_string(), self.statement(name, &place)?));
        }
        Ok(found)
    }

    fn statement(&mut self, name: &str, place: &HashMap<Rc<str>, Rc<str>>) -> Read<String> {
        let search = RefCell::new(self);
        let look = |n: &str| -> Read<Option<(Term, Known)>> {
            let Some(module) = place.get(n) else { return Ok(None) };
            let mut search = search.borrow_mut();
            let Some(m) = search.module(module)? else { return Ok(None) };
            search.open.insert(m.called.clone(), m.clone());
            Module::of(m).says(n)
        };
        let (ty, own) = look(name)?.ok_or(format!("`{name}` is missing"))?;
        Ok(syntax::show_type(&ty, &vec![], &own.left_out, &|n| look(n).ok()?.map(|(_, known)| known)))
    }

    /// The modules that this import needs and that the history has not read yet, each with
    /// its SHA-256. It is empty for a module that doesn't exist.
    pub fn modules_for(&mut self, engine: &Engine, name: &str, module: &str) -> Read<Vec<(String, String)>> {
        let shelf = &engine.shelf;
        if shelf.fates.contains_key(name) {
            return Ok(vec![]);
        }
        if !self.note(module)? {
            return Ok(vec![(module.into(), "".into())]);
        }
        let place = self.known[module].clone();
        // Two modules may have the same name. The kernel's side takes the first one that it is
        // given, so this has to do the same, and may then need one more module.
        let mut modules: Vec<Rc<Contents>> = vec![];
        loop {
            let mut first: HashMap<&str, &Rc<Contents>> = HashMap::new();
            for m in &modules {
                for n in &m.names {
                    first.entry(n).or_insert(m);
                }
            }
            let mut more: Vec<Rc<Contents>> = vec![];
            let _ = needed(name, |n| shelf.fates.contains_key(n), |n| {
                if let Some(m) = shelf.module_of(n).or_else(|| first.get(n).map(|m| (*m).clone())) {
                    return Ok(Some(m));
                }
                let Some(m) = place.get(n).map(|m| self.module(m)).transpose()?.flatten() else { return Ok(None) };
                self.open.insert(m.called.clone(), m.clone());
                if !more.iter().any(|o| Rc::ptr_eq(o, &m)) {
                    more.push(m.clone());
                }
                Ok(Some(m))
            })?;
            if more.is_empty() {
                break;
            }
            modules.extend(more);
        }
        let hashes = in_parallel(&modules.iter().map(|m| &m.memory).collect::<Vec<_>>(), |m| m.sha256());
        Ok(modules.iter().map(|m| m.called.to_string()).zip(hashes).collect())
    }
}
