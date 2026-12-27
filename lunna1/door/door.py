"""The door: agents ask here for what can't be undone. README.md, next to this file, says how it works.

door.py open HOUSE              runs the door, under an account of its own
door.py ask HOUSE REQUEST       asks for something. REQUEST: {"action": "pay", "id": "7-a", "with": {"order": "7", "cents": 500}}
door.py settle HOUSE WHO ID done|not-done WHY    under the door's account: a person says how something in doubt went
door.py read HOUSE              under the door's account: checks the book and says what is in doubt

Exit: 0 done, 1 no, 2 wrong call, 4 in doubt. HOUSE/front holds the way in, HOUSE/back all that agents may not see."""
import fcntl
import hashlib
import json
import os
import pathlib
import re
import signal
import socket
import stat
import struct
import subprocess
import sys
import tempfile
import threading
import time

LONGEST = 64_000  # bytes of a request

# The laws, and what it means if one says no. Each action answers every one of them, or says why it goes without.
LAWS = {
    "Enough": "There isn't enough left.",
    "Once": "It was done already.",
    "Confirmed": "What it claims isn't so.",
    "Kept": "Something would be lost for good.",
    "Still": "It would move what the laws stand on.",
    "Sound": "A check found a fault.",
}


class No(Exception):
    """Why something isn't done. Whatever else goes wrong is a no as well. The kind is for the morning page:
    form (not a proper request), rights (may not), facts (can't be told), rule (says no), shut (in doubt), door (trouble here)."""

    def __init__(self, why, kind="form"):
        super().__init__(why)
        self.kind = kind


def strict(text):
    """JSON without the parts that two readers could read in two ways."""
    def once(pairs):
        if len({name for name, _ in pairs}) != len(pairs):
            raise No("The same name stands twice in the request.")
        return dict(pairs)

    def never(what):
        raise No(f"Only whole numbers count, and not {what[:20]}.")
    try:
        return json.loads(text, object_pairs_hook=once, parse_float=never, parse_constant=never)
    except (ValueError, RecursionError):
        raise No("This isn't a request: it can't be read as JSON.") from None


def account(connection):
    """Who is at the other end. The system says so, not the request."""
    return struct.unpack("3i", connection.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, 12))[1]


class Book:
    """What was asked and what came of it, one line for each step. Every line holds the hash of the one before."""

    def __init__(self, path):
        self.file = os.open(path, os.O_RDWR | os.O_CREAT | os.O_APPEND | os.O_NOFOLLOW | os.O_CLOEXEC, 0o600)
        try:
            fcntl.flock(self.file, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            sys.exit("This door is open already.")
        whole = pathlib.Path(path).read_bytes()
        kept = whole[:whole.rfind(b"\n") + 1]
        if kept != whole:  # cut off while it was written, so the step after it was never taken
            pathlib.Path(f"{path}.cut-{time.time_ns()}").write_bytes(whole[len(kept):])
            os.ftruncate(self.file, len(kept))
        self.last, self.steps, self.broken = "", [], False
        for number, line in enumerate(kept.splitlines(), 1):
            step = json.loads(line)
            if step["after"] != self.last:
                sys.exit(f"Line {number} of the book doesn't follow from the one before. Somebody has changed it.")
            self.last = hashlib.sha256(line).hexdigest()
            self.steps.append(step)

    def write(self, **step):
        if self.broken:
            raise No("The book can't be written, so nothing is done.")
        step = {"at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), **step, "after": self.last}
        line = json.dumps(step, ensure_ascii=True).encode()
        size = os.fstat(self.file).st_size
        try:
            if os.write(self.file, line + b"\n") != len(line) + 1:
                raise OSError("only a part of the line was written")
            os.fsync(self.file)
        except OSError as e:
            self.broken = True
            os.ftruncate(self.file, size)
            raise No(f"The book can't be written, so nothing is done: {e}") from None
        self.last = hashlib.sha256(line).hexdigest()
        self.steps.append(step)

    def allowed(self):
        """Everything that got a yes, with how it went: done, not-done or in-doubt."""
        found = {}
        for step in self.steps:
            key = (step.get("who"), step.get("id"))
            if step["step"] == "yes":
                found[key] = {**step, "how": "in-doubt"}
            elif step["step"] == "end":
                found[key]["how"] = step["how"]
        return list(found.values())


def fetch(desk, name, owner, into, limit, deep=20):
    """Copies a file or folder of the asking account, and nothing else: no links, no files of others."""
    left = [limit]

    def copy(at, name, into, deep):
        if not deep:
            raise No("These folders go too deep.")
        try:
            here = os.open(name, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK | os.O_CLOEXEC, dir_fd=at)
        except OSError as e:
            raise No(f"{name!r} can't be read, or is a link: {e.strerror}", "rights") from None
        try:
            what = os.fstat(here)
            if what.st_uid != owner:
                raise No(f"{name!r} doesn't belong to the account that asks.", "rights")
            if stat.S_ISDIR(what.st_mode):
                into.mkdir()
                for inner in sorted(os.listdir(here)):
                    left[0] -= 1000
                    if left[0] < 0:
                        raise No("This is too much at once.")
                    copy(here, inner, into / inner, deep - 1)
            elif stat.S_ISREG(what.st_mode) and what.st_nlink == 1:
                with os.fdopen(os.dup(here), "rb") as file:
                    data = file.read(max(left[0], 0) + 1)
                left[0] -= len(data)
                if left[0] < 0:
                    raise No("This is too much at once.")
                into.write_bytes(data)
            else:
                raise No(f"{name!r} is neither a plain file nor a folder.")
        finally:
            os.close(here)
    try:
        at = os.open(desk, os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC)
    except OSError as e:
        raise No(f"The desk of this account can't be read: {e.strerror}") from None
    try:
        copy(at, name, into, deep)
    finally:
        os.close(at)


def run(command, given, folder, seconds):
    """Runs a command of the house, and all that it starts ends with it. Gives the exit code, or None after the time."""
    env = {"PATH": "/usr/bin:/bin", "LC_ALL": "C.UTF-8", "HOME": str(folder)}
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        child = subprocess.Popen(command, cwd=folder, env=env, stdin=subprocess.PIPE, stdout=out, stderr=err, start_new_session=True)
        try:
            child.communicate(given, timeout=seconds)
        except subprocess.TimeoutExpired:
            pass
        code = child.poll()
        try:
            os.killpg(child.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        child.wait()
        out.seek(0), err.seek(0)
        return code, out.read(LONGEST), err.read(LONGEST).decode(errors="replace").strip()[-300:]


class Door:
    def __init__(self, house):
        self.front, self.back = house / "front", house / "back"
        for folder in self.back, self.front, house, *house.parents:
            what = folder.lstat()
            others = what.st_mode & (0o077 if folder == self.back else 0 if what.st_mode & stat.S_ISVTX else 0o022)
            if not stat.S_ISDIR(what.st_mode) or what.st_uid not in (0, os.getuid()) or others:
                sys.exit(f"{folder} is open to others, or isn't a folder of this account. So the door stays shut.")
        self.rules = json.loads((self.back / "door.json").read_text())
        for name, action in self.rules["actions"].items():
            laws, without = action["laws"], action["without"]
            if sorted([*laws, *without]) != sorted(LAWS) or not laws or not all(isinstance(why, str) and why for why in without.values()):
                sys.exit(f'"{name}" has to answer each law or say why it goes without: {", ".join(LAWS)}. So the door stays shut.')
        self.book = Book(self.back / "book.jsonl")
        self.one, self.count = threading.Lock(), threading.Lock()  # one after the other

    def shape(self, who, asked):
        """The request in exactly the form that the house has laid down, or no."""
        if not isinstance(asked, dict) or set(asked) != {"action", "id", "with"}:
            raise No('A request has exactly "action", "id" and "with".')
        name, given = asked["action"], asked["with"]
        if not isinstance(name, str) or name not in self.rules["accounts"].get(str(who), {}).get("may", []):
            raise No("This account may not ask for that, or there is no such action.", "rights")
        if not isinstance(asked["id"], str) or not re.fullmatch(r"[A-Za-z0-9-]{1,40}", asked["id"]):
            raise No('"id" is a name of your own for this request: up to 40 letters, digits and "-".')
        action = self.rules["actions"][name]
        if not isinstance(given, dict) or set(given) != set(action["fields"]):
            raise No(f'"with" has exactly these fields: {", ".join(action["fields"])}.')
        for field, kind in action["fields"].items():
            value = given[field]
            if "number" in kind:
                low, high = kind["number"]
                if type(value) is not int or not low <= value <= high:
                    raise No(f'"{field}" is a whole number from {low} to {high}.')
            elif not isinstance(value, str) or not re.fullmatch(kind["text"], value, re.DOTALL) or value != value.encode(errors="replace").decode():
                raise No(f'"{field}" doesn\'t have the form {kind["text"]}')
        return action

    def handle(self, who, text):
        asked = strict(text)
        if isinstance(asked, dict) and "settle" in asked:
            return self.settle(who, asked)
        action = self.shape(who, asked)
        name, given = asked["action"], asked["with"]
        before = self.book.allowed()
        for old in before:
            if (old["who"], old["id"]) == (who, asked["id"]):
                if (old["action"], old["with"]) != (name, given):
                    raise No("This id stands for another request already. Take a new one.")
                return {"answer": "yes", "how": old["how"], "again": True}
        if any(old["action"] == name and old["how"] == "in-doubt" for old in before):
            raise No(f'Nobody knows how the last "{name}" went. Until a person has settled that, this action is shut.', "shut")
        with tempfile.TemporaryDirectory(dir=self.back) as work:
            work = pathlib.Path(work)
            for field, kind in action["fields"].items():
                if "fetch" in kind:
                    fetch(self.rules["accounts"][str(who)]["desk"], given[field], who, work / field, kind["fetch"])
            facts = json.dumps({"with": given, "before": [old for old in before if old["action"] == name and old["how"] != "not-done"]})
            code, out, err = run([*self.command(action["look"])], facts.encode(), work, action["seconds"])
            if code != 0:
                raise No(f"The facts can't be told: {err or 'it took too long'}", "facts")
            facts = json.loads(out)
            if not isinstance(facts, dict) or set(facts) != set(action["laws"]):
                raise No("The facts can't be told: they don't answer the laws of this action.", "facts")
            for law in action["laws"]:
                self.judge(law, facts[law])
            self.book.write(step="yes", who=who, id=asked["id"], action=name, **{"with": given}, facts=facts)
            # From here on it may have happened. So whatever goes wrong now is in doubt, and no longer a no.
            try:
                todo = {"with": given, "facts": facts, "who": who, "id": asked["id"]}
                code, _, err = run([*self.command(action["do"])], json.dumps(todo).encode(), work, action["seconds"])
                how = {0: "done", 10: "not-done"}.get(code, "in-doubt")
                self.book.write(step="end", who=who, id=asked["id"], how=how, said=err)
            except Exception as e:
                how, err = "in-doubt", str(e)
        return {"answer": "yes", "how": how, **({"said": err} if err else {})}

    def command(self, words):
        return [sys.executable if word == "PYTHON" else str(self.back / word[5:]) if word.startswith("BACK/") else word for word in words]

    def judge(self, law, facts):
        """Asks Lunna 0. Only a clear yes is a yes."""
        call = [str(self.back / "lunna"), "--ledger", str(self.back / "lunna.ledger"), "--anchor", self.rules["anchor"], "--budget", str(self.rules["budget"])]
        code, out, err = run([*call, "ask", law, *map(str, facts)], b"", self.back, 10)
        try:
            said = json.loads(out).get("answer")
        except (ValueError, AttributeError):
            said = None
        if code != 0 or said != "yes":
            no = (code, said) == (1, "no")
            raise No(f"{LAWS[law] if no else 'The judge gave no answer.'} ({law} {', '.join(map(str, facts))})", "rule" if no else "door")

    def settle(self, who, asked):
        """A person has looked, and says how it went. Only from the door's own account."""
        if who != os.getuid():
            raise No("Only a person at the door's own account can settle what is in doubt.", "rights")
        key = (asked["who"], asked["settle"])
        if asked["how"] not in ("done", "not-done") or not any((old["who"], old["id"]) == key and old["how"] == "in-doubt" for old in self.book.allowed()):
            raise No("Nothing with this account and id is in doubt.")
        self.book.write(step="end", who=key[0], id=key[1], how=asked["how"], said=asked["why"], settled=True)
        return {"answer": "yes", "how": "done"}

    def serve(self, connection):
        with connection:
            who = account(connection)
            try:
                text, until = b"", time.monotonic() + 5
                while not text.endswith(b"\n"):
                    connection.settimeout(max(until - time.monotonic(), 0.001))
                    part = connection.recv(65536)
                    text += part
                    if not part or len(text) > LONGEST:
                        raise No("A request is one line, and not longer than 64,000 bytes.")
                with self.one:
                    try:
                        answer = self.handle(who, text.decode())
                    except Exception as e:  # whatever goes wrong here is no yes
                        why = str(e) if isinstance(e, No) else f"Something went wrong at the door: {type(e).__name__}"
                        answer = {"answer": "no", "why": why}
                        self.book.write(step="no", who=who, kind=getattr(e, "kind", "door"), asked=text.decode(errors="replace")[:1000], why=why[:1000])
            except (No, OSError) as e:
                answer = {"answer": "no", "why": str(e)}
            try:
                connection.settimeout(5)
                connection.sendall(json.dumps(answer).encode() + b"\n")
            except OSError:
                pass

    def open(self):
        way = self.front / "door.sock"
        way.unlink(missing_ok=True)
        with socket.socket(socket.AF_UNIX) as wait:
            wait.bind(str(way))
            way.chmod(0o666)
            wait.listen(64)
            print("open", flush=True)
            here = {}  # how many of each account are at the door
            while True:
                try:
                    connection, _ = wait.accept()
                except OSError:
                    time.sleep(0.1)
                    continue
                who = account(connection)
                if here.get(who, 0) >= 32:  # so one account can't keep the others out
                    connection.close()
                    continue
                with self.count:
                    here[who] = here.get(who, 0) + 1

                def one(connection=connection, who=who):
                    try:
                        self.serve(connection)
                    finally:
                        with self.count:
                            here[who] -= 1
                threading.Thread(target=one, daemon=True).start()


def ask(house, text):
    """Asks, once it is sure that the real door is at the other end."""
    front = house / "front"
    with socket.socket(socket.AF_UNIX) as door:
        door.connect(str(front / "door.sock"))
        if account(door) != front.stat().st_uid:
            sys.exit("Somebody else is behind this door.")
        door.sendall(" ".join(text.split("\n")).encode() + b"\n")
        with door.makefile() as said:
            answer = said.readline()
    print(answer.strip())
    said = json.loads(answer)
    return 1 if said["answer"] != "yes" else {"done": 0, "in-doubt": 4}.get(said["how"], 1)


def main(words):
    os.umask(0o077)
    match words:
        case ["open", house]:
            Door(pathlib.Path(house).resolve()).open()
        case ["ask", house, text]:
            return ask(pathlib.Path(house), text)
        case ["settle", house, who, name, how, why]:
            return ask(pathlib.Path(house), json.dumps({"settle": name, "who": int(who), "how": how, "why": why}))
        case ["read", house]:
            book = pathlib.Path(house) / "back" / "book.jsonl"
            last, doubt = "", {}
            for number, line in enumerate(book.read_bytes().splitlines(), 1):
                step = json.loads(line)
                if step["after"] != last:
                    print(f"Line {number} doesn't follow from the one before. Somebody has changed the book.")
                    return 1
                last = hashlib.sha256(line).hexdigest()
                if step["step"] in ("yes", "end"):
                    doubt[step["who"], step["id"]] = step.get("how", "in-doubt")
            open_ = [f"{who} {name}" for (who, name), how in doubt.items() if how == "in-doubt"]
            print(json.dumps({"head": last, "in_doubt": open_}))
            return 4 if open_ else 0
        case _:
            print(__doc__, file=sys.stderr)
            return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
