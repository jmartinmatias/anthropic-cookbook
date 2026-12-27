"""Asks lunna whether an agent may change a file. For the hooks of Claude Code, see files.json.
Before a tool writes a file, it asks about this file. When the agent wants to end its turn, it asks
about every file that git says is not as in BASE, so also about those that a shell command wrote.
Usage: python3 -I guard.py ANCHOR RULE BASE   with the hook's input on stdin. Exit 0: yes, 2: no"""
import json
import os
import subprocess
import sys


def git(folder, *words):
    out = subprocess.run(["git", "-C", folder, *words], stdout=subprocess.PIPE, check=True).stdout
    return [os.fsdecode(name) for name in out.split(b"\0") if name]


refused = False
try:
    anchor, rule, base = sys.argv[1:]
    root = os.path.realpath(os.environ["CLAUDE_PROJECT_DIR"])
    call = json.load(sys.stdin)
    if call["hook_event_name"] == "PreToolUse":
        tool = call["tool_input"]
        # The rule sees only the text of a path. So links are followed here, and `..` goes.
        paths = [os.path.realpath(os.path.join(root, tool["file_path"] if "file_path" in tool else tool["notebook_path"]))]
        then = "Not written. Do without this file. If the task needs it, say so and why."
    else:
        top = git(root, "rev-parse", "--show-toplevel")[0].removesuffix("\n")
        names = git(top, "diff", "--merge-base", "--name-only", "--no-renames", "-z", base)
        names += git(top, "ls-files", "--others", "--exclude-standard", "-z")
        paths = [os.path.join(os.path.realpath(top), name) for name in names]
        then = f"Not done yet. Make each of these files as it is in {base}. If the task needs one of them, say so then, and why."
    ask = [os.environ.get("LUNNA", "lunna"), "--ledger", root + "/lunna.ledger", "--anchor", anchor, "ask", rule]
    for path in paths:
        name = os.path.relpath(path, root)
        asked = subprocess.run([*ask, name], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        if asked.returncode != 0:
            refused = True
            print(f"{name!r}: no.", asked.stdout.decode(errors="replace").strip()[-300:], file=sys.stderr)
except Exception as e:  # whatever goes wrong here is no yes
    refused, then = True, f"The guard could not ask lunna, so the answer is no: {e!r}"
if refused:
    print(then, file=sys.stderr)
sys.exit(2 if refused else 0)
