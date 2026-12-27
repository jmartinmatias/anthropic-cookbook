"""Sets up a small made-up factory hall with its door in a new folder.
Usage: python3 open.py HOUSE LUNNA ACCOUNT=DESK...   as the account that the door is to run under"""
import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from build import build  # noqa: E402

job, grams = {"text": "[a-z0-9-]{1,40}"}, {"number": [1, 1_000_000]}
actions = {
    "make": {
        "fields": {"job": job, "grams": grams, "degrees": {"number": [0, 5000]}}, "laws": ["Enough", "Once", "Sound"],
        "without": {"Confirmed": "It claims nothing.", "Kept": "Powder can't be had back. That is why it has to be enough.", "Still": "It only adds to what is used, and so leaves less."},
        "words": ["part made", "parts made", "make {job} from {grams} g at {degrees} °C"]},
    "release": {
        "fields": {"job": job}, "laws": ["Confirmed", "Once"],
        "without": {"Enough": "It uses up nothing that is counted.", "Kept": "The part is still there, only elsewhere.", "Still": "It writes nowhere that the laws look.", "Sound": "The scale is the check, and that is asked already."},
        "words": ["part released", "parts released", "release {job}"]},
    "wipe": {
        "fields": {"program": job}, "laws": ["Kept"],
        "without": {"Enough": "It uses up nothing that is counted.", "Once": "What is gone can't be wiped again.", "Confirmed": "It claims nothing.", "Still": "It writes nowhere that the laws look.", "Sound": "There is nothing to check but the archive."},
        "words": ["program wiped", "programs wiped", "wipe {program}"]},
    "adjust": {
        "fields": {"setting": {"text": "light|fan|silo_grams|most_degrees"}, "to": {"number": [0, 1_000_000]}}, "laws": ["Still"],
        "without": {"Enough": "It uses up nothing that is counted.", "Once": "The same setting twice is still the same setting.", "Confirmed": "It claims nothing.", "Kept": "The setting before is in the book.", "Sound": "Light and fan can't do harm."},
        "words": ["setting changed", "settings changed", "set {setting} to {to}"]},
}

if __name__ == "__main__":
    house, lunna, *desks = sys.argv[1:]
    back, anchor = build(house, lunna, HERE / "hall.py", actions, dict(d.split("=", 1) for d in desks))
    live = back / "live"
    (live / "settings.json").write_text(json.dumps({"light": 0, "fan": 3, "silo_grams": 10_000, "most_degrees": 900}))
    (live / "scale.json").write_text(json.dumps({"gear-1": "good", "gear-2": "good", "gear-3": "too light"}))
    for file in "made.jsonl", "released.jsonl":
        (live / file).touch()
    for folder in live / "programs", back / "elsewhere":
        folder.mkdir()
        for program in "drill", "mill", "polish":
            (folder / program).write_text(f"G0 X0 ; {program}\n")
    (live / "programs" / "mill").write_text("G0 X1 ; mill, corrected yesterday\n")
    print(anchor)
