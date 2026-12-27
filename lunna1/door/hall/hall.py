"""The four actions of a small factory hall with nobody in it: an oven, a silo with powder, a scale, and programs for the machines.
Nothing here is like the shop. The door and the laws are the same, to the letter.
Usage: python3 -I hall.py look|do ACTION   with the request on stdin.   Exit of `do`: 0 done, 10 not done"""
import hashlib
import json
import os
import pathlib
import sys

BACK = pathlib.Path(__file__).resolve().parent
LIVE = BACK / "live"


def read(name):
    return json.loads((LIVE / name).read_text())


def lines(name):
    return [json.loads(line) for line in (LIVE / name).read_text().splitlines()]


def add_line(name, line):
    with open(LIVE / name, "a") as file:
        file.write(json.dumps(line) + "\n")
        file.flush()
        os.fsync(file.fileno())


def print_of(data):
    return hashlib.sha256(data).hexdigest()


# make: a part, out of powder from the silo, at some heat

def look_make(given, before):
    made = {(m["who"], m["id"]): m for m in lines("made.jsonl")} | {(b["who"], b["id"]): b["with"] for b in before}
    set_to = read("settings.json")
    return {"Enough": [given["grams"], sum(m["grams"] for m in made.values()), set_to["silo_grams"]],
            "Once": [sum(m["job"] == given["job"] for m in made.values())],
            "Sound": [int(given["degrees"] > set_to["most_degrees"])]}


def do_make(given, who, name, facts):
    add_line("made.jsonl", {"who": who, "id": name, **given})


# release: a part leaves the hall. The agent says it is good, and the scale has to say so too.

def look_release(given, before):
    gone = {(r["who"], r["id"]): r for r in lines("released.jsonl")} | {(b["who"], b["id"]): b["with"] for b in before}
    return {"Confirmed": ["good", read("scale.json").get(given["job"], "not weighed")], "Once": [sum(r["job"] == given["job"] for r in gone.values())]}


def do_release(given, who, name, facts):
    add_line("released.jsonl", {"who": who, "id": name, **given})


# wipe: a program from the memory of the machines

def look_wipe(given, before):
    here, archive = LIVE / "programs" / given["program"], BACK / "elsewhere" / given["program"]
    if not here.is_file():
        sys.exit("There is no such program.")
    return {"Kept": [print_of(here.read_bytes()), print_of(archive.read_bytes()) if archive.is_file() else "not in the archive"]}


def do_wipe(given, who, name, facts):
    if print_of((LIVE / "programs" / given["program"]).read_bytes()) != facts["Kept"][0]:
        sys.exit(10)
    (LIVE / "programs" / given["program"]).unlink()


# adjust: a setting of the hall

def look_adjust(given, before):
    now = read("settings.json")
    after = {**now, given["setting"]: given["to"]}
    return {"Still": [print_of(json.dumps([s[n] for n in ("silo_grams", "most_degrees")]).encode()) for s in (now, after)]}


def do_adjust(given, who, name, facts):
    new = LIVE / "settings.new"
    new.write_text(json.dumps({**read("settings.json"), given["setting"]: given["to"]}))
    new.replace(LIVE / "settings.json")


if __name__ == "__main__":
    step, action = sys.argv[1:]
    asked = json.load(sys.stdin)
    if step == "look":
        print(json.dumps(globals()[f"look_{action}"](asked["with"], asked["before"])))
    else:
        globals()[f"do_{action}"](asked["with"], asked["who"], asked["id"], asked["facts"])
