"""Puts up a house with its door. What the house is for comes from outside: its program, its files, and its actions."""
import json
import os
import pathlib
import shutil
import subprocess

HERE = pathlib.Path(__file__).resolve().parent


def build(house, lunna, program, actions, desks):
    """`actions`: for each one its fields, the laws it answers, why it goes without the others, and how to speak about it.
    `desks`: the folder of each account that may ask. Gives the folder for the live data, and the anchor."""
    house = pathlib.Path(house)
    back = house / "back"
    os.umask(0o022)
    (house / "front").mkdir()
    back.mkdir(mode=0o700)
    (back / "live").mkdir()
    shutil.copy(lunna, back / "lunna")
    shutil.copy(HERE / "laws.lunna0", back)
    shutil.copy(HERE / "door.py", house / "front")
    shutil.copy(program, back / "program.py")
    ask = [str(back / "lunna"), "--ledger", str(back / "lunna.ledger")]
    for words in ["check", str(back / "laws.lunna0")], ["seal"]:
        out = subprocess.run([*ask, *words], stdout=subprocess.PIPE, check=True, text=True).stdout
    run = ["PYTHON", "-I", "-B", "BACK/program.py"]
    (back / "door.json").write_text(json.dumps({
        "anchor": json.loads(out)["anchor"], "budget": 1_000_000,
        "accounts": {who: {"desk": desk, "may": list(actions)} for who, desk in desks.items()},
        "actions": {name: {**action, "look": [*run, "look", name], "do": [*run, "do", name], "seconds": 10} for name, action in actions.items()},
    }, indent=1))
    return back, json.loads(out)["anchor"]
