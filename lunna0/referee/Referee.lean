/- Judges the lines of `lunna export` or `fuzz` with Lean's own kernel, and
   compares recursors and their computation rules. A line may start with the
   verdict that Lunna gave (`yes` or `no:code`); without one it counts as `yes`.

   What matters is `ALARM`: Lunna admitted something that Lean refuses, or built
   another recursor. A `gap` is the reverse: true, but not accepted by Lunna yet.

   Names get a prefix, as Lean's kernel treats some specially. `Nat` keeps its name,
   for the numbers, as do `Eq` and `Quot`, for the quotient, those that a text in quotes
   is made of, and `big.add` and its like become the operations that Lean's
   kernel computes fast. So `add` is counted out by Lean, and `big.add` is not.

   `import NAME MODULE` is a fact of Lean's own library. Lean reads it by itself, from the
   folders in LEAN_PATH, and judges what was built on it. -/
import Lean
open Lean

/-- Knows which names come from a library that was imported. -/
abbrev P := ReaderT (Name → Bool) (StateT (List String) (Except String))

def word : P String := do
  match ← get with
  | w :: ws => set ws; return w
  | [] => throw "the line ends too early"

def num : P Nat := do
  let w ← word
  match w.toNat? with
  | some n => return n
  | none => throw s!"expected a number, found {w}"

/-- Lean's kernel knows these by their names. -/
def kept := ["Nat", "Eq", "Quot", "String", "Char", "List"]

def name : P Name := do
  match ← word with
  | "big.add" => return `Nat.add
  | "big.mul" => return `Nat.mul
  | "big.sub" => return `Nat.sub
  | "big.div" => return `Nat.div
  | "big.rest" => return `Nat.mod
  | w => return if kept.contains (w.takeWhile (· != '.')).toString || (← read) w.toName then w.toName else `Lunna ++ w.toName

def many (n : Nat) (p : P α) : P (List α) := (List.range n).mapM fun _ => p

partial def level : P Level := do
  match ← word with
  | "0" => return .zero
  | "+" => return .succ (← level)
  | "m" => return .max (← level) (← level)
  | "i" => return .imax (← level) (← level)
  | "p" => return .param (.mkSimple (← word))
  | w => throw s!"not a level: {w}"

partial def term : P Expr := do
  match ← word with
  | "V" => return .bvar (← num)
  | "S" => return .sort (← level)
  | "C" => return .const (← name) (← many (← num) level)
  | "A" => return .app (← term) (← term)
  | "L" => return .lam `x (← term) (← term) .default
  | "P" => return .forallE `x (← term) (← term) .default
  | "E" => return .letE `x (← term) (← term) (← term) false
  | "N" =>
    let type ← name
    let n ← num
    return if type == `Nat then .lit (.natVal n) else .const `NotNumbers []
  | "Q" => return .lit (.strVal (String.ofList (← many (← num) (return Char.ofNat (← num)))))
  | "R" => return .proj (← name) (← num) (← term)
  | w => throw s!"not a term: {w}"

def levelNames : P (List Name) := do many (← num) (return .mkSimple (← word))

structure Rec where
  name : Name
  type : Expr
  rules : List (Name × Nat × Expr)
  deriving Inhabited

structure Item where
  name : Name
  decl : Declaration
  /-- The levels of the recursors that Lunna made, and the recursors. -/
  made : Option (List Name × List Rec) := none
  /-- What a quotient brings, by Lunna's account. -/
  brought : List (Name × List Name × Expr) := []

def item : P Item := do
  let kind ← word
  let name ← name
  let levelParams ← levelNames
  match kind with
  | "axiom" => return ⟨name, .axiomDecl { name, levelParams, type := ← term, isUnsafe := false }, none, []⟩
  | "theorem" => return ⟨name, .thmDecl { name, levelParams, type := ← term, value := ← term }, none, []⟩
  | "def" =>
    let (type, value) := (← term, ← term)
    return ⟨name, .defnDecl { name, levelParams, type, value, hints := .abbrev, safety := .safe }, none, []⟩
  | "data" =>
    let params ← num
    let types ← many (← num) do
      let (name, type) := (← _root_.name, ← term)
      let ctors ← many (← num) (return { name := ← _root_.name, type := ← term : Constructor })
      return { name, type, ctors : InductiveType }
    let decl := .inductDecl levelParams params types false
    if (← get).isEmpty then return ⟨name, decl, none, []⟩
    let levels ← levelNames
    let recs ← many (← num) do
      let (name, type) := (← _root_.name, ← term)
      let rules ← many (← num) (return (← _root_.name, ← num, ← term))
      return { name, type, rules : Rec }
    return ⟨name, decl, some (levels, recs), []⟩
  | "quotient" =>
    if (← _root_.name) != `Eq || name != `Quot then throw "Lean has one quotient: `Quot` by `Eq`"
    let brought ← many (← num) (return (← _root_.name, ← levelNames, ← term))
    return { name, decl := .quotDecl, brought }
  | w => throw s!"not a declaration: {w}"

def same (env : Environment) (a b : Expr) : Bool :=
  match Kernel.isDefEq env {} a b with
  | .ok r => r
  | .error _ => false

/-- Is Lunna's recursor the one that Lean makes? -/
def compareRec (env : Environment) (levels : List Name) (r : Rec) : Option String := Id.run do
  -- `Environment.find?` doesn't know of `T.rec_1` here, though Lean's kernel does.
  let some (.recInfo l) := env.toKernelEnv.find? r.name | return some s!"Lean has no recursor {r.name}"
  if l.levelParams.length != levels.length then return some "one recursor makes data, the other only proofs"
  let rename (e : Expr) := e.instantiateLevelParams levels (l.levelParams.map .param)
  if !same env (rename r.type) l.type then return some s!"recursors differ:\n  {rename r.type}\n  {l.type}"
  if l.rules.length != r.rules.length then return some "one recursor has more rules"
  for ((ctor, fields, rule), theirs) in r.rules.zip l.rules do
    if ctor != theirs.ctor || fields != theirs.nfields || !same env (rename rule) theirs.rhs then
      return some s!"rules differ:\n  {rename rule}\n  {theirs.rhs}"
  return none

/-- The same for all recursors, of which neither side may have more. -/
def compareRecs (env : Environment) (made : List Name × List Rec) : Option String := Id.run do
  let first := made.2.head!.name
  if (env.toKernelEnv.find? (first.getPrefix ++ .mkSimple s!"rec_{(made.2.filter (·.name.getPrefix == first.getPrefix)).length}")).isSome then
    return some "Lean has more recursors"
  made.2.findSome? (compareRec env made.1)

/-- Has Lean the same names, with the same types? -/
def compareTypes (env : Environment) (all : List (Name × List Name × Expr)) : Option String :=
  all.findSome? fun (name, levels, type) => Id.run do
    let some l := env.toKernelEnv.find? name | return some s!"Lean has no {name}"
    if l.levelParams.length != levels.length then return some s!"the levels of {name} differ"
    if !same env (type.instantiateLevelParams levels (l.levelParams.map .param)) l.type then
      return some s!"the types of {name} differ:\n  {type}\n  {l.type}"
    return none

def Item.names (i : Item) : List Name :=
  match i.decl with
  | .inductDecl _ _ ts _ => ts.map (·.name)
  | _ => [i.name]

/-- The declaration for fixed levels instead of parameters. -/
def Item.instance (i : Item) (levels : List Level) : Declaration :=
  let own (n : Name) := i.names.any (·.isPrefixOf n)
  let fix (ps : List Name) (e : Expr) := (e.instantiateLevelParams ps levels).replace fun
    | .const n _ => if own n then some (.const n []) else none
    | _ => none
  match i.decl with
  | .thmDecl v => .thmDecl { v with levelParams := [], type := fix v.levelParams v.type, value := fix v.levelParams v.value }
  | .defnDecl v => .defnDecl { v with levelParams := [], type := fix v.levelParams v.type, value := fix v.levelParams v.value }
  | .inductDecl ps n ts u => .inductDecl [] n (ts.map fun t =>
      { t with type := fix ps t.type, ctors := t.ctors.map fun c => { c with type := fix ps c.type } }) u
  | d => d

/-- Lean doesn't know every law of levels: it takes `max (imax u v) v` and
    `imax u v` for different, though they are equal for all numbers. So when it
    refuses, this asks about the numbers from 0 to 3 in place of two levels. -/
def acceptsNumbers (env : Environment) (i : Item) : Bool :=
  let count := match i.decl with
    | .thmDecl v => v.levelParams.length
    | .defnDecl v => v.levelParams.length
    | .inductDecl ps .. => ps.length
    | _ => 0
  let numbers := [Level.zero, .succ .zero, .succ (.succ .zero), .succ (.succ (.succ .zero))]
  count == 2 && numbers.all fun a => numbers.all fun b =>
    (env.addDeclCore 0 10000 (i.instance [a, b]) none).isOk

/-- What Lean's kernel says, or none after `seconds`. On some data types that hold each
    other in a turned order it never ends, whatever limit it is given, and what comes
    after them in the file would not be compared. -/
def ask (env : Environment) (d : Declaration) (seconds : Nat := 5) : IO (Option (Except Kernel.Exception Environment)) := do
  let answer := Task.spawn (prio := .dedicated) fun _ => env.addDeclCore 0 10000 d none
  let start ← IO.monoMsNow
  while !(← IO.hasFinished answer) do
    let waited := (← IO.monoMsNow) - start
    if waited > seconds * 1000 then return none
    IO.sleep (if waited < 5 then 0 else 1)
  return some answer.get

def reason : Kernel.Exception → String
  | .unknownConstant .. => "unknown constant"
  | .alreadyDeclared .. => "already declared"
  | .declTypeMismatch .. => "type mismatch"
  | .funExpected .. => "function expected"
  | .typeExpected .. => "type expected"
  | .exprTypeMismatch .. | .appTypeMismatch .. => "type mismatch"
  | .thmTypeIsNotProp .. => "not a proposition"
  | .other m => m
  | .deterministicTimeout | .excessiveMemory | .deepRecursion => "gave up"
  | _ => "refused"

def main (args : List String) : IO UInt32 := do
  let [path] := args | IO.eprintln "Referee.lean FILE"; return 2
  let lines ← IO.FS.lines path
  let imports := lines.toList.filterMap fun l => match l.splitOn " " with
    | ["import", name, module] => some (name.toName, module.toName)
    | _ => none
  if let some home := (← IO.appDir).parent then initSearchPath home
  let library ← if imports.isEmpty then mkEmptyEnvironment else
    importModules ((imports.map fun i => { module := i.2 : Import }).toArray) {} 0
  let has (n : Name) := library.contains n
  let mut env := library
  let mut (both, neither, alarms, unsure, laws, skipped) := (0, 0, 0, 0, 0, 0)
  -- Data types that Lean only takes for numbers, so what uses them can't be compared.
  let mut absent : NameSet := {}
  let mut gaps : Std.HashMap String (Nat × String) := {}
  for line in lines do
    let words := (line.splitOn " ").filter (· != "")
    let some first := words.head? | continue
    if let ["import", name, module] := words then
      if has name.toName then both := both + 1
      else alarms := alarms + 1; IO.println s!"ALARM Lean has no {name} in {module}"
      continue
    let marked := first == "yes" || first.startsWith "no:"
    let lunna := if marked then first else "yes"
    let item ← match ((item.run has).run (if marked then words.tail else words)) with
      | .ok (i, []) => pure i
      | .ok (_, rest) => IO.eprintln s!"words left over: {rest.take 5} in {line}"; return 2
      | .error e => IO.eprintln s!"{e} in {line}"; return 2
    let some answer ← ask env item.decl |
      unsure := unsure + 1
      absent := item.names.foldl .insert absent
      if lunna == "yes" then IO.println s!"Lean never ends on what Lunna 0 accepts:\n{line}"
      continue
    match answer with
    | .ok new =>
      if lunna == "yes" then
        env := new
        match (item.made.bind (compareRecs new)).or (compareTypes new item.brought) with
        | none => both := both + 1
        | some why => alarms := alarms + 1; IO.println s!"ALARM {why}\n{line}"
      else
        gaps := gaps.alter lunna fun | some (n, l) => some (n + 1, if line.length < l.length then line else l) | none => some (1, line)
    | .error e =>
      let onAbsent := match e with
        | .unknownConstant _ n => absent.contains n || absent.contains n.getPrefix
        | _ => false
      if onAbsent then
        skipped := skipped + 1
        absent := item.names.foldl .insert absent
      else if lunna != "yes" then neither := neither + 1
      else if reason e == "gave up" then
        unsure := unsure + 1
        absent := item.names.foldl .insert absent
      else if acceptsNumbers env item then
        laws := laws + 1
        absent := item.names.foldl .insert absent
      else alarms := alarms + 1; IO.println s!"ALARM Lean says: {reason e}\n{line}"
  IO.println s!"both accept {both}, both refuse {neither}, Lean gave up {unsure}, right by a law of levels that Lean lacks {laws}, skipped {skipped}, ALARMS {alarms}"
  for (code, n, shortest) in gaps do
    IO.println s!"gap {code} {n} times, such as\n  {shortest}"
  (← IO.getStdout).flush
  -- This also ends what Lean is still at.
  IO.Process.exit (if alarms == 0 then 0 else 1)
