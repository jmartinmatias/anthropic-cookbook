"""Grows random proofs by steps, and compares what Lunna 0 admits with Lean's kernel.

    python3 referee/steps.py PATH_TO_LEAN [SEEDS] [PROOFS_PER_SEED]

Like an agent, it adds one step at a time, and takes back what is refused. Exits with 0
if Lean accepts each proof that Lunna accepts, and no step fails for no reason.
"""
import json, pathlib, random, subprocess, sys, tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
LUNNA = ROOT / "target/release/lunna"
START = (ROOT / "referee/start.lunna0").read_text()
CLAIMS = """
(m n : Nat) (h : Eq m n) : Eq (add n 0) (add 0 m)
(m n : Nat) : Eq (add m n) (add n m)
(a b c : Nat) : Eq (add (add a b) c) (add a (add b c))
(n : Nat) : Eq (mul 0 n) 0
(n : Nat) (h : Even n) : Exists (fun k => Even (add n k))
(n : Nat) (h : Eq n 0) : Even n
(n : Nat) : Or (Even n) (Odd n)
(f : Nat -> Nat) (h : (x : Nat) -> Eq (f x) x) : Eq (f (f 2)) 2
(P : Nat -> Prop) (h : (n : Nat) -> P n) : And (P 0) (Exists P)
(P : Nat -> Prop) (n : Nat) (h : P (add 0 n)) : P n
(P Q : Prop) (h : Or P Q) (g : And P Q -> False) : Or Q P
(P Q R : Prop) (h : And P (Or Q R)) : Or (And P Q) (And P R)
(b c : Bool) : Eq (and b c) (and c b)
{A : Type} (n : Nat) (v : Vec A n) (h : Eq n (Nat.succ n)) : False
{A : Type} (l : List A) (v : Vec A (length l)) : Eq v v
{A : Type} (R : A -> A -> Prop) (x : A) (h : Acc R x) (P : Prop) (p : P) : And P (Acc R x)
(p : Pair Nat Bool) (f : Pair Nat Bool -> Nat) : Eq (f p) (f (Pair.mk (Pair.1 p) (Pair.2 p)))
(s : Sub (fun n => Eq n 1)) : Eq (Sub.1 s) 1
(d : Dir Nat) (P : Prop) : P -> Or P (Exists (fun (e : Dir Nat) => P))
(q : Quot (@Eq Nat)) : Nat
(n : Nat) : let m := add 0 n; Eq m n
(n : Nat) : let m : Nat := Nat.succ n; let k := add 0 m; And (Eq k m) (Eq m k)
{A : Type} : let T := List A; (l : T) -> let k := length l; Eq (add 0 k) k
(n : Nat) (h : let m := add n 0; Even m) : Even n
(s : String) (h : Eq s "ab") : Eq (length (String.1 s)) 2
(s : String) : Eq (String.ofList (String.1 s)) s
(s : String) (h : Eq "" s) : And (Eq (length (String.1 s)) 0) (Exists (fun t => Eq t s))
""".strip().splitlines()
STEPS = """
take|take x|take x y|split h|split n|split m|split b|split c|split l|split v|split p|split q|split x|split d|split s|split ih
split (add 0 n)|split (add ?k 0)|split (h 0)|split (length l)|split l auto auto|split n auto auto
use h|use h _|use h ?z|use ?a|use _|use 0|use p|use Eq.refl|use Eq.rec|use Nat.rec|use Nat.rec _ ?z ?s _|use False.rec _ ?f
use And.intro|use And.intro auto auto|use (And.intro ?a ?b)|use Or.left|use Or.right|use Exists.intro|use Exists.intro 0
use Even.zero|use Even.next ?o|use Odd.next ?e|use Acc.intro|use Quot.lift|use fun x => ?b|use (by auto)|use (by take)
rewrite h|rewrite <- h|rewrite (h ?z)|rewrite ih|rewrite <- ih|rewrite zero_add|rewrite <- zero_add|rewrite (zero_add ?n)
have h : False|have g : Eq 0 0 := Eq.refl|have c : Eq 1 1 auto|have k : Nat|have k : _|auto|auto zero_add|auto h|auto ih
use Exists.intro ""|use Exists.intro "ab"|split "ab"|have t : Eq "a" "a"|have t : Eq "a" "b"|let t := "a"
let k := add 0 n|let k : Nat := n|let k := Nat|let P := Eq 0 0|let f (x : Nat) := add x 1|let m := Nat.succ n|use (let k := 0; ?a)|use (let k := n; by auto)
| zero|| succ k ih|| intro x y|| cons|| main|| x a b c d|| h|| next k h|| node|| left p|| right q|| mk a h
""".strip().replace("\n", "|").replace("||", "|\x00").split("|")
STEPS = [s.replace("\x00", "|") for s in STEPS if s]


def judge(folder, proofs):
    text, ledger = folder / "text.lunna0", folder / "ledger"
    ledger.unlink(missing_ok=True)
    text.write_text(START + "".join(f"theorem {n} {c} := by\n  " + "\n  ".join(s) + "\n" for n, c, s in proofs))
    r = subprocess.run([LUNNA, "check", text, "--ledger", ledger], capture_output=True, text=True)
    assert r.returncode in (0, 1, 3, 4), r.stderr
    return {r["name"]: r for r in map(json.loads, r.stdout.splitlines()) if "name" in r}


def grow(folder, count):
    open_, done = [(f"r{i}", CLAIMS[i % len(CLAIMS)], []) for i in range(count)], []
    for _ in range(40):
        for _, _, steps in open_:
            steps.append(random.choice(STEPS))
        found = judge(folder, open_)
        for proof in open_:
            r, steps = found[proof[0]], proof[2]
            assert r.get("code") not in ("internal", "syntax"), (proof, r)
            if r["verdict"] == "admitted":
                done.append(proof)
            elif r["verdict"] != "incomplete" or len(r["goals"]) > 4 or any("auto" in g for g in r["goals"]):
                steps.pop()
            elif random.random() < 0.04:
                del steps[random.randrange(len(steps)):]
        open_ = [p for p in open_ if found[p[0]]["verdict"] != "admitted"]
    judge(folder, done)
    return done


def main():
    if len(sys.argv) not in (2, 3, 4):
        sys.exit(__doc__)
    seeds, count = (int(n) for n in (sys.argv[2:] + ["5", "1000"][len(sys.argv) - 2:]))
    for seed in range(1, seeds + 1):
        random.seed(seed)
        with tempfile.TemporaryDirectory() as d:
            folder = pathlib.Path(d)
            done = grow(folder, count)
            terms = subprocess.run([LUNNA, "export", "--ledger", folder / "ledger"], capture_output=True, text=True, check=True)
            (folder / "terms").write_text(terms.stdout)
            r = subprocess.run([sys.argv[1], "--run", ROOT / "referee/Referee.lean", folder / "terms"], capture_output=True, text=True)
            print(f"{len(done)} of {count} proved, up to {max((len(p[2]) for p in done), default=0)} steps each:", (r.stdout + r.stderr).strip())
            if r.returncode:
                sys.exit(1)
    print("no alarm")


main()
