"""Plants known bugs in copies of the kernel, to see that the comparison finds them.

    python3 referee/planted.py PATH_TO_LEAN [PART_OF_A_NAME]

`alarm`: Lean refused something that the broken kernel accepted.
`gap`: it refused something as mistyped that Lean accepted.
`start`: it refused a part of the start file, or crashed, and there was no alarm.
`harmless`: another check in the kernel stops the bug, so nothing false gets in.
Exits with 0 if each bug ends as listed here.
"""
import concurrent.futures, os, pathlib, queue, re, shutil, subprocess, sys, tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
DATA, KERNEL, LEVEL = "src/kernel/data.rs", "src/kernel.rs", "src/kernel/level.rs"
NUMBER, RECORD, QUOTIENT, FILL = "src/kernel/number.rs", "src/kernel/record.rs", "src/kernel/quotient.rs", "src/kernel/fill.rs"
TEXT, SHORTCUT = "src/kernel/text.rs", "src/kernel/shortcut.rs"
ONCE = "src/kernel/once.rs"
STEPS, AUTO, SIMPLER = "src/kernel/steps.rs", "src/kernel/steps/auto.rs", "src/kernel/steps/simpler.rs"
BUGS = [
    ("harmless", "nothing is changed", DATA, "fn plan(", "fn plan("),
    ("alarm", "a type may take itself as input", DATA, "if self.mentions(&input, block.own)? {", "if false {"),
    ("alarm", "a field may be too big", DATA, "if !block.level.is_zero() && !self.spending", "if false && !self.spending"),
    ("alarm", "any proof may make data", DATA, "[only] => self.gives_nothing_away(only)?,\n                    _ => false,", "[only] => self.gives_nothing_away(only)?,\n                    _ => true,"),
    ("alarm", "a witness may make data", DATA, "if !shown && !self.same_level", "if false && !self.same_level"),
    ("alarm", "a function type is as small as its result", KERNEL, "c.sort_of(cod)))?;\n                Ok(Term::new(Node::Sort(u.imax(v))))", "c.sort_of(cod)))?;\n                let _ = u;\n                Ok(Term::new(Node::Sort(v)))"),
    ("alarm", "a universe contains itself", KERNEL, "Node::Sort(l.clone().succ())", "Node::Sort(if l.is_zero() { l.clone().succ() } else { l.clone() })"),
    ("alarm", "function domains are not compared", KERNEL, "self.equal(d, e)? && self.under", "self.under"),
    ("alarm", "the levels of names are not compared", KERNEL, "if !self.same_level(i, j)? {\n                        return", "if false {\n                        return"),
    ("alarm", "max forgets one side", LEVEL, "below(x, b, d, fuel)? && below(y, b, d, fuel)?", "{ let _ = y; below(x, b, d, fuel)? }"),
    ("alarm", "imax forgets the zero case", LEVEL, "for value in [Level::zero(), ", "for value in ["),
    ("alarm", "any definition on numbers counts as addition", NUMBER, "MATCH_BUDGET).equal(value, &textbook), Ok(true))", "MATCH_BUDGET).equal(value, &textbook), Ok(_))"),
    ("alarm", "large additions lose a carry", NUMBER, "            carry += self.part(i) + b.part(i);", "            carry = self.part(i) + b.part(i) + (carry & (i < 2) as u64);"),
    ("alarm", "large subtractions lose a borrow", NUMBER, "borrow = v >> 32;", "borrow = if i == 1 { 0 } else { v >> 32 };"),
    ("alarm", "a text is read backwards", TEXT, "s.chars().rev().fold(nil,", "s.chars().fold(nil,"),
    ("alarm", "a text forgets its last letter", TEXT, "s.chars().rev().fold(nil,", "s.chars().rev().skip(1).fold(nil,"),
    ("alarm", "a letter has 16 bits", TEXT, "Number::small(c as u64)", "Number::small(c as u16 as u64)"),
    ("alarm", "texts of one length are equal", KERNEL, "(Node::Text(s), Node::Text(t)) => s == t,", "(Node::Text(s), Node::Text(t)) => s.len() == t.len(),"),
    ("alarm", "a text fits any type", KERNEL, "Node::Text(_) => self.infer_text(),", 'Node::Text(_) => Ok(Term::new(Node::Const("False".into(), [].into()))),'),
    ("alarm", "a shortcut may rest on an axiom", SHORTCUT, "if !d.assumptions.is_empty() {", "if false {"),
    ("alarm", "a shortcut may be about any relation", SHORTCUT, "Checker::new(self, &[], MATCH_BUDGET).is_equality(eq).unwrap_or(false)", "{ let _ = eq; true }"),
    ("alarm", "a shortcut may have a condition", SHORTCUT, "if !matches!(self.role(t), Some(Role::Type { .. })) {\n                return None;", "if !matches!(self.role(t), Some(Role::Type { .. })) && &**t != \"False\" {\n                return None;"),
    ("alarm", "a shortcut may have its inputs in any order", SHORTCUT, "variable(a) == Some(i as u32)", "variable(a).is_some_and(|v| v != u32::MAX || i > 9)"),
    ("alarm", "a shortcut gets its numbers in the wrong order", SHORTCUT, "let body = self.instantiate(&way.body", "let mut numbers = numbers;\n        numbers.reverse();\n        let body = self.instantiate(&way.body"),
    # A proof is right for every number, so without these a shortcut is of no use, but not wrong.
    ("harmless", "a shortcut may go round in circles", SHORTCUT, "after.contains(&None)", "after.is_empty()"),
    ("harmless", "a shortcut may have level parameters", SHORTCUT, "filter(|_| d.levels.is_empty())", "filter(|_| d.levels.len() < 9)"),
    ("alarm", "division may be for q = r only", SHORTCUT, "q == r || ", ""),
    ("alarm", "division may be for q = s only", SHORTCUT, "q == s || ", ""),
    ("alarm", "division may be for r = s only", SHORTCUT, " || r == s", ""),
    ("alarm", "whatever is no quotient is the rest", SHORTCUT, "else if answer == r { Some(Op::Rest) } else { None }", "else { Some(Op::Rest) }"),
    ("alarm", "the proof about division counts for 0 as well", NUMBER, "None => return Ok(None),\n            },", "None => Some(Number(vec![])),\n            },"),
    ("alarm", "a division gives one too many", NUMBER, "right.then_some((times, rest))", "right.then_some((times.add(&Number::small(1))?, rest))"),
    # Dividing is checked by multiplying, so with this one it only takes longer.
    ("harmless", "a digit that is too large stays", NUMBER, "while borrow < 0 {", "while borrow < -9 {"),
    ("alarm", "zero is any other thing", NUMBER, "(Node::Const(c, _), None) => Ok(*c == name),", "(_, None) => { let _ = &name; Ok(true) }"),
    ("alarm", "numbers fit any data type", NUMBER, "_ => Err(self.reject(\"no-numbers\", None, None)),", "_ => Ok(constant(t)),"),
    ("alarm", "any two things of one type are equal", KERNEL, "if level.never_zero() {\n            return Ok(Some(false));", "if level.never_zero() {\n            return Ok(Some(true));"),
    ("alarm", "what may be a proof counts as one", KERNEL, "self.spending(|fuel| level.same(&Level::zero(), fuel)).map(Some)", "Ok(Some(true))"),
    ("alarm", "a cast goes between different types", DATA, "c.equal(&proves, &ty)?.then_some(proof)", "{ let _ = proves; Some(proof) }"),
    ("alarm", "what a variable is gets mixed up", KERNEL, "if t.loose() == 0 { 0 } else { self.ctx_id }", "0"),
    ("alarm", "a proof gives out its witness", RECORD, "if of_proof && (j == i", "if false && of_proof && (j == i"),
    ("alarm", "a later part forgets which record it is from", RECORD, "if j == i {\n                return Ok(dom.clone());", "if j == i || !self.uses(cod, 0)? {\n                return Ok(dom.clone());"),
    ("alarm", "the parts are swapped", RECORD, "get(r.params + i as usize)", "get(r.params + r.fields - 1 - i as usize)"),
    ("alarm", "records are equal by their first part", RECORD, "[r.params..].iter().enumerate()", "[r.params..].iter().enumerate().take(1)"),
    ("alarm", "records with one part are all equal", RECORD, "r.of == *c && r.fields == 0 && !r.recursive", "r.of == *c && r.fields <= 1 && !r.recursive"),
    ("alarm", "a record may hold itself", RECORD, "if r.recursive || !self.same_type", "if !self.same_type"),
    ("alarm", "a recursor takes proofs apart", RECORD, "None | Some(Some(true))) {", "None) {"),
    ("alarm", "substitution captures", KERNEL, "let new = self.shift(arg, depth, 0)?;", "let new = arg.clone();"),
    ("alarm", "a closed term keeps a type from elsewhere", KERNEL, "if self.remembers(t) && (t.loose() > 0 || ty.loose() == 0) {", "if self.remembers(t) {"),
    ("alarm", "what is equal once is equal everywhere", KERNEL, "if p < q { (p, q, i.max(j)) } else { (q, p, i.max(j)) }", "if p < q { (p, q, 0 * i.max(j)) } else { (q, p, 0 * i.max(j)) }"),
    ("alarm", "contexts are told apart by their depth only", KERNEL, "self.contexts.entry((outer, Rc::as_ptr(&x.ty.0), value))", "self.contexts.entry((outer, std::ptr::null(), value))"),
    ("alarm", "what let stands for doesn't tell contexts apart", KERNEL, "let value = x.value.as_ref().map(|v| Rc::as_ptr(&v.0));", "let value = None;"),
    ("alarm", "two sides are taken out of different numbers of binders", KERNEL, "(self.outer(a, by)?, self.outer(b, by)?)", "(self.outer(a, a.lowest().min(9))?, self.outer(b, b.lowest().min(9))?)"),
    ("alarm", "a question that is asked outside counts for the inside", KERNEL, "            self.ctx_id = self.outer_ids[&self.ctx_id];\n", ""),
    ("alarm", "a term is taken out of any number of binders alike", KERNEL, "        let key = (Rc::as_ptr(&t.0), by);", "        let key = (Rc::as_ptr(&t.0), 0 * by);"),
    ("start", "a term forgets which variables its first part has", KERNEL, "cell.vars |= if under == 0", "cell.vars = if under == 0"),
    ("alarm", "universes of one size are the same term", ONCE, "(Node::Sort(l), Node::Sort(m)) => l == m,", "(Node::Sort(l), Node::Sort(m)) => l == m || !(l.has_meta() || m.has_meta()),",
     ("mix(2, l.mark())", "mix(2, if l.has_meta() { l.mark() } else { 0 })")),
    ("start", "a name with any levels is the same term", ONCE, "c == d && ls == ms,", "c == d && (ls == ms || !ls.iter().chain(&**ms).any(|l| l.has_meta())),",
     ("|n, l| mix(n, l.mark())", "|n, l| mix(n, if l.has_meta() { l.mark() } else { 0 })")),
    ("alarm", "a declaration forgets for which levels it was opened", KERNEL, "all.iter().find(|(ls, _)| ls == levels)", "all.first()"),
    ("alarm", "a name may stand for a value of another type", KERNEL, 'self.at("value", |c| c.check(value, ty))', 'self.at("value", |c| c.infer(value)).map(drop)'),
    ("alarm", "the type of a name is not looked at", KERNEL, 'self.at("domain", |c| c.sort_of(ty))?;\n        self.at("value"', 'let _ = ty;\n        self.at("value"'),
    ("alarm", "what is wanted is not moved under a name", KERNEL, "let want = self.shift(expected, 1, 0)?;", "let want = expected.clone();"),
    ("alarm", "a name stands for the value of the one before", KERNEL, "self.ctx.len().checked_sub(i as usize + 1).map(", "self.ctx.len().checked_sub(i as usize + 2).map("),
    ("alarm", "the value of a name is read one variable off", KERNEL, "self.shift(&value, i + 1, 0).map(Some)", "self.shift(&value, i, 0).map(Some)"),
    ("alarm", "a value forgets the names before it", KERNEL, "given.push(self.instantiate(value, &given, 0)?);", "given.push(value.clone());"),
    ("alarm", "a value may use its own name", KERNEL, "Node::Let(x.clone(), f(a, 0)?, f(v, 0)?, f(b, 1)?)", "Node::Let(x.clone(), f(a, 0)?, f(v, 1)?, f(b, 1)?)"),
    ("alarm", "the wrong case is computed", DATA, "rule.constructor == *made_by && rule.params", "rule.params"),
    ("alarm", "level arguments are swapped", KERNEL, "names.iter().position(|n| n == p)", "names.iter().rev().position(|n| n == p)"),
    ("alarm", "a constructor may return an equal parameter", DATA, "if !self.identical(arg, p)? {", "if !self.equal(arg, p)? {"),
    ("alarm", "a constructor may hide its form", DATA, "match self.is_member(block, k, &rest)? {", "let rest = self.whnf(&rest)?;\n        match self.is_member(block, k, &rest)? {"),
    ("alarm", "a constructor may change the parameters", DATA, "if !self.identical(arg, p)? {", "if false && !self.identical(arg, p)? {"),
    ("alarm", "a type held by another is not looked at", DATA, "if self.mentions(&input, block.own)? {", "if block.members.len() == block.own.len() && self.mentions(&input, block.own)? {"),
    ("harmless", "a type may be held for every value of a field", DATA, "if self.any(g, &|n| matches!(n, Node::Free(i, _) if !fixed.contains(i)))? {", "if false {"),
    ("alarm", "types in two universes may hold each other", DATA, "if self.same_level(wanted, &found)? {", "if true {"),
    ("alarm", "a type may be held along with claims about its values", DATA, "let ty = self.type_of_free(i);\n                if self.mentions(&ty, block.own)? {", "let ty = self.type_of_free(i);\n                if false && self.mentions(&ty, block.own)? {"),
    ("alarm", "proofs of several statements may make data", DATA, "                },\n                _ => false,", "                },\n                _ => true,"),
    ("alarm", "an index may hold the type", DATA, "for i in &args[params.len()..] {\n            if self.mentions(i, block.own)? {", "for i in &args[params.len()..] {\n            if false && self.mentions(i, block.own)? {"),
    ("harmless", "two types that are held count as one", DATA, "if self.identical(&other, &this)? {", "if self.identical(other.spine().0, head)? {"),
    ("harmless", "the levels of a type that is held don't count", DATA, "(Node::Const(c, ls), Node::Const(d, ms)) => c == d && ls == ms,", "(Node::Const(c, _), Node::Const(d, _)) => c == d,"),
    ("start", "the case for one type is used for another", DATA, "let again = Term::app(recs[r.member]", "let again = Term::app(recs[k]"),
    ("gap", "the fields of a type that is held are counted from the wrong place", DATA, "args[rule.params..].iter()", "args[r.params.min(rule.params)..].iter()"),
    ("alarm", "a type is a record though its partner holds itself", RECORD, "r.fields == 0 && !r.recursive", "r.fields == 0"),
    ("start", "arguments are put in back to front", KERNEL, "args.iter().rev().nth(", "args.iter().nth("),
    ("start", "an argument is checked before the ones it needs are put in", KERNEL, "let dom = self.instantiate(dom, &given, 0)?;", "let dom = dom.clone();"),
    ("harmless", "the shared start of a recursor is not compared", DATA, "if Rc::ptr_eq(&dom.0, &wanted.0) => next,", "if dom.loose() == dom.loose() && wanted.loose() < u32::MAX => next,"),
    ("alarm", "an index counts as no index", DATA, "[only] if m.indices.is_empty() =>", "[only] =>"),
    ("harmless", "proofs of different statements are equal", KERNEL, "self.equal(&p, &q)\n", "{ let _ = (p, q); Ok(true) }\n"),
    ("alarm", "a quotient may be used without a proof", QUOTIENT, "Term::app(var(3), var(1))]);", "Term::app(var(3), var(2))]);"),
    ("alarm", "a quotient makes data out of claims", QUOTIENT, "ind.push((\"B\", pi(\"_\", quot(var(1), var(0)), prop())));", "ind.push((\"B\", pi(\"_\", quot(var(1), var(0)), sort(Level::param(&u)))));"),
    ("start", "a quotient computes to the wrong value", QUOTIENT, "[var(4), Term::app(var(2), var(0)), var(3)],", "[var(4), var(0), var(3)],"),
    ("harmless", "a constructor may leave out indices", DATA, "args.len() != params.len() + member.indices.len()", "args.len() < params.len()"),
    # What the search comes up with is checked, so no bug in it can raise an alarm.
    ("harmless", "what was left out may be missing in the end", KERNEL, "t.has_hole() || t.has_unknown();", "t.has_hole();"),
    ("start", "the search agrees to everything", FILL, "c.compare(a, b))? {\n            return Ok(r);", "c.compare(a, b))? {\n            return Ok(r || true);"),
    ("harmless", "the search forgets what is in scope", FILL, "let Some(value) = self.value_of(i - depth)? else { return Ok(None) };", "let Some(value) = self.value_of(i - depth)? else { return Ok(Some(t.clone())) };"),
    ("harmless", "the search takes answers of the wrong type", FILL, "if agree == Some(false) {\n            self.undo(before);\n        }\n        Ok(agree != Some(false))", "let _ = (agree, before);\n        Ok(true)"),
    # The same holds for proofs by steps. Here `steps.py` makes the comparison.
    ("harmless", "auto says yes without a proof", AUTO, "            Some(false) => Some(Gap::NotFound),", "            Some(false) => None,"),
    ("harmless", "auto forgets what still has to agree", AUTO, "            return Ok(self.waiting() <= how.waiting);", "            return Ok(true);"),
    ("harmless", "rewrite shows the old goal", STEPS, "        let next = self.instantiate(&body, &[to], 0)?;", "        let next = self.instantiate(&body, &[from.clone()], 0)?;"),
    ("harmless", "rewrite goes the wrong way", STEPS, "        let (from, to) = if back { (b, a) } else { (a, b) };\n        let mut found", "        let (from, to) = if back { (a, b) } else { (b, a) };\n        let mut found"),
    ("harmless", "split loses a goal", STEPS, "                new.push(g);\n                minor", "                let _ = g;\n                minor"),
    ("harmless", "use takes any type", STEPS, "                if self.agree(|c| c.equal(&ty, goal))? {", "                if self.agree(|c| c.equal(&ty, &ty))? {"),
    ("harmless", "a goal shows less than it asks for", SIMPLER, "        let done = self.within(SIMPLER_BUDGET, |c| c.simplify(&t, short))?;", "        let done = Some(match t.node() { Node::Pi(_, _, b) if b.loose() == 0 => b.clone(), _ if short => t.clone(), _ => t.clone() });"),
]
# How a shortcut notices that a function gives something else than before.
TRIAL = "before.iter().zip(&after).any(|(a, b)| a.is_some() && a != b)"


def plant(bug, lean, folders):
    folder = folders.get()
    try:
        return plant_in(folder, bug, lean)
    finally:
        folders.put(folder)


def plant_in(folder, bug, lean):
    # The levels of a term are looked at twice, so a bug there needs more than one change.
    _, _, file, old, new, *more = bug
    for part in ["src", "library", "referee", "examples", "Cargo.toml", "Cargo.lock"]:
        # Every file gets today's time, so that cargo sees the last bug go.
        if (ROOT / part).is_dir():
            shutil.copytree(ROOT / part, folder / part, copy_function=shutil.copy, dirs_exist_ok=True)
        else:
            shutil.copy(ROOT / part, folder / part)
    # A shortcut is tried with small numbers, which would hide what else is wrong.
    trial = (folder / SHORTCUT).read_text()
    assert trial.count(TRIAL) == 1
    (folder / SHORTCUT).write_text(trial.replace(TRIAL, "false"))
    text = (folder / file).read_text()
    for old, new in [(old, new), *more]:
        assert old in text, bug[1]
        text = text.replace(old, new)
    (folder / file).write_text(text)
    by_steps = file.startswith("src/kernel/steps")
    what = ["--bin", "lunna"] if by_steps else ["--example", "fuzz"]
    subprocess.run(["cargo", "build", "--release", "--quiet", *what], cwd=folder, check=True, env={**os.environ, "RUSTFLAGS": "-Awarnings", "CARGO_PROFILE_RELEASE_OPT_LEVEL": "1", "CARGO_INCREMENTAL": "1"})
    if by_steps:
        r = subprocess.run([sys.executable, "referee/steps.py", lean, "2", "400"], cwd=folder, capture_output=True, text=True)
        if os.environ.get("SHOW"):
            print(bug[1], r.stdout, r.stderr[-1500:])
        # It may also stop since a step fails for no reason, which lets nothing false in.
        return "alarm" if re.search("ALARMS [1-9]", r.stdout) else "harmless"
    found = "harmless"
    first = int(os.environ.get("SEED", 1))
    for seed in range(first, first + int(os.environ.get("SEEDS", 6))):
        cases = folder / "cases"
        with cases.open("w") as out:
            fuzz = [folder / "target/release/examples/fuzz", str(seed), "4000"]
            if subprocess.run(fuzz, stdout=out, stderr=subprocess.DEVNULL).returncode:
                found = "start"
        result = subprocess.run([lean, "--run", "referee/Referee.lean", cases], cwd=folder, capture_output=True, text=True)
        assert result.returncode in (0, 1), result.stderr
        if result.returncode == 1:
            return "alarm"
        if found == "harmless" and "gap no:type-mismatch" in result.stdout:
            found = "gap"
    return found


def main():
    if len(sys.argv) not in (2, 3):
        sys.exit(__doc__)
    bugs = [b for b in BUGS if sys.argv[2:] == [] or sys.argv[2] in b[1]]
    lean, good = str(pathlib.Path(sys.argv[1]).resolve()), True
    stale = [old for b in BUGS for old, _ in [b[3:5], *b[5:]] if (ROOT / b[2]).read_text().count(old) != 1]
    if stale:
        sys.exit("the kernel has changed, so update these: " + "\n".join(stale))
    with tempfile.TemporaryDirectory() as base, concurrent.futures.ThreadPoolExecutor(4) as pool:
        folders = queue.Queue()
        for i in range(4):
            (pathlib.Path(base) / str(i)).mkdir()
            folders.put(pathlib.Path(base) / str(i))
        for bug, found in zip(bugs, pool.map(plant, bugs, [lean] * len(bugs), [folders] * len(bugs))):
            good &= found == bug[0]
            print(f"{found:9}{bug[1]}" + ("" if found == bug[0] else f"   EXPECTED {bug[0]}"))
    sys.exit(not good)


main()
