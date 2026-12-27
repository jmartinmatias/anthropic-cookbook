"""Did a pass in force come by repeating? Exits with 1 if the same command had failed before with
the very same files. Usage: lunna replay --anchor HEAD && python3 -B history.py lunna.ledger"""
import json
import sys
from collections import Counter

passed, failed = {}, {}  # for each evidence: the files of its pass, and how often which files failed
for line in open(sys.argv[1], encoding="utf-8"):
    record = json.loads(line)
    what, verdict = record["input"], record["result"]["verdict"]
    if verdict == "expired":
        passed.pop(what["name"], None)
    if what["op"] != "run":
        continue
    files = json.dumps([what["files"], what["about"]])
    if verdict == "attested":
        passed[what["name"]] = files
    elif what["exit"] != 0:
        # Whatever the verdict: a failing test may also have left a file among the code.
        failed.setdefault(what["name"], Counter())[files] += 1

lucky = False
for name, files in passed.items():
    all_runs = failed.get(name, Counter())
    same = all_runs[files]
    lucky |= same > 0
    if same:
        print(f"{name}: failed {same} times and then passed, with the same files")
    else:
        print(f"{name}: passed at once with these files, and failed {sum(all_runs.values())} times with others")
sys.exit(lucky)
