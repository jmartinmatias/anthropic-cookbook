"""Plants known bugs in copies of the kernel, to see that the comparison finds them.

    python3 referee/planted.py PATH_TO_LEAN [PART_OF_A_NAME]

`alarm`: Lean refused something that the broken kernel accepted.
`start`: the broken kernel fails on the start file already.
`harmless`: another check in the kernel stops the bug, so nothing false gets in.
Exits with 0 if each bug ends as listed here.
"""
import concurrent.futures, os, pathlib, shutil, subprocess, sys, tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
DATA, KERNEL, LEVEL, NUMBER = ("src/kernel/data.rs", "src/kernel.rs", "src/kernel/level.rs", "src/kernel/number.rs")
BUGS = [
    ("harmless", "nothing is changed", DATA, "fn plan(", "fn plan("),
    ("alarm", "a type may take itself as input", DATA, "if self.type_of_free(&x).mentions(data.name) {", "if false {"),
    ("alarm", "a field may be too big", DATA, "if !level.is_zero() && !self.spending", "if false && !self.spending"),
    ("alarm", "any proof may make data", DATA, "_ => false,\n            };\n        let mut levels", "_ => true,\n            };\n        let mut levels"),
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
    ("alarm", "zero is any other thing", NUMBER, "(Node::Const(c, _), None) => Ok(*c == name),", "(_, None) => { let _ = &name; Ok(true) }"),
    ("alarm", "numbers fit any data type", NUMBER, "_ => Err(self.reject(\"no-numbers\", None, None)),", "_ => Ok(constant(t)),"),
    ("alarm", "any two things of one type are equal", KERNEL, "let is_proof = !level.never_zero()", "let is_proof = level.never_zero()\n            || !level.never_zero()"),
    ("alarm", "what may be a proof counts as one", KERNEL, "&& self.spending(|fuel| level.same(&Level::zero(), fuel))?;", ";"),
    ("alarm", "a cast goes between different types", DATA, "self.equal(&proves, &ty)?.then_some(proof)", "{ let _ = proves; Some(proof) }"),
    ("alarm", "what a variable is gets mixed up", KERNEL, "if t.loose() == 0 { 0 } else { self.ctx_id }", "0"),
    ("start", "substitution captures", KERNEL, "Node::Var(i) if *i == depth => return self.shift(arg, depth, 0),", "Node::Var(i) if *i == depth => return Ok(arg.clone()),"),
    ("start", "the wrong case is computed", DATA, "find(|(c, _, _)| *c == made_by)", "find(|(c, _, _)| c.len() == made_by.len())"),
    ("start", "level arguments are swapped", KERNEL, "names.iter().position(|n| n == p)", "names.iter().rev().position(|n| n == p)"),
    ("alarm", "a constructor may return an equal parameter", DATA, "if !matches!((arg.node(), p.node()), (Node::Free(i, _), Node::Free(j, _)) if i == j) {", "if !self.equal(arg, p)? {"),
    ("alarm", "a constructor may hide its form", DATA, "match self.is_this(data, &rest)? {\n            Some(indices) => Ok(Built {", "let rest = self.whnf(&rest)?;\n        match self.is_this(data, &rest)? {\n            Some(indices) => Ok(Built {"),
    ("alarm", "a constructor may change the parameters", DATA, "if !matches!((arg.node(), p.node()), (Node::Free(i, _), Node::Free(j, _)) if i == j) {", "if false {"),
    ("harmless", "proofs of different statements are equal", KERNEL, "self.equal(&p, &q)\n", "{ let _ = (p, q); Ok(true) }\n"),
    ("harmless", "a constructor may leave out indices", DATA, "args.len() != n + data.indices", "args.len() < n"),
]


def plant(bug, lean, folder):
    _, _, file, old, new = bug
    for part in ["src", "referee", "Cargo.toml", "Cargo.lock"]:
        copy = shutil.copytree if (ROOT / part).is_dir() else shutil.copy
        copy(ROOT / part, folder / part)
    text = (folder / file).read_text()
    (folder / file).write_text(text.replace(old, new))
    subprocess.run(["cargo", "build", "--release", "--quiet", "--example", "fuzz"], cwd=folder, check=True, env={**os.environ, "RUSTFLAGS": "-Awarnings", "CARGO_PROFILE_RELEASE_OPT_LEVEL": "1"})
    for seed in range(1, 7):
        cases = folder / "cases"
        with cases.open("w") as out:
            fuzz = [folder / "target/release/examples/fuzz", str(seed), "4000"]
            if subprocess.run(fuzz, stdout=out, stderr=subprocess.DEVNULL).returncode:
                return "start"
        result = subprocess.run([lean, "--run", "referee/Referee.lean", cases], cwd=folder, capture_output=True, text=True)
        assert result.returncode in (0, 1), result.stderr
        if result.returncode == 1:
            return "alarm"
    return "harmless"


def main():
    if len(sys.argv) not in (2, 3):
        sys.exit(__doc__)
    bugs = [b for b in BUGS if sys.argv[2:] == [] or sys.argv[2] in b[1]]
    lean, good = str(pathlib.Path(sys.argv[1]).resolve()), True
    stale = [b[3] for b in BUGS if (ROOT / b[2]).read_text().count(b[3]) != 1]
    if stale:
        sys.exit("the kernel has changed, so update these: " + "\n".join(stale))
    with tempfile.TemporaryDirectory() as base, concurrent.futures.ThreadPoolExecutor(4) as pool:
        folders = [pathlib.Path(base) / str(i) for i in range(len(bugs))]
        for f in folders:
            f.mkdir()
        for bug, found in zip(bugs, pool.map(plant, bugs, [lean] * len(bugs), folders)):
            good &= found == bug[0]
            print(f"{found:9}{bug[1]}" + ("" if found == bug[0] else f"   EXPECTED {bug[0]}"))
    sys.exit(not good)


main()
