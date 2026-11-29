"""Tag passages with taxonomy ids, then hand-check a sample against the 90% gate.

tag:        the local model reads each passage and returns taxonomy ids; ids not in
            knowledge/taxonomy.json are dropped and counted. Resumable.
tag-sample: writes a CSV of random tagged passages for a person to mark.
tag-score:  reads the marked CSV and reports how many passages were tagged correctly.
"""
from __future__ import annotations

import csv
import json
import random
import re
from pathlib import Path
from typing import Callable

from .chunk import Chunk

MAX_TAGS = 8
JSON_RE = re.compile(r"\{.*\}", re.S)
GATE = 0.9


def load_taxonomy(path: Path) -> dict[str, dict]:
    """Return {term id: {"name", "facet", "parent"}} for every term, branches included."""
    data = json.loads(path.read_text(encoding="utf-8"))
    terms: dict[str, dict] = {}

    def walk(items, facet, parent):
        for t in items:
            terms[t["id"]] = {"name": t["name"], "facet": facet, "parent": parent}
            walk(t.get("children", []), facet, t["id"])

    for f in data["facets"]:
        walk(f["terms"], f["name"], None)
    return terms


def taxonomy_prompt(terms: dict[str, dict]) -> str:
    by_facet: dict[str, list[str]] = {}
    for tid, t in terms.items():
        by_facet.setdefault(t["facet"], []).append(f"{tid} ({t['name']})")
    return "\n".join(f"{facet}: " + "; ".join(ids) for facet, ids in by_facet.items())


def build_messages(text: str, tax_text: str) -> list[dict]:
    system = (
        "You tag volleyball coaching passages with ids from a fixed taxonomy.\n"
        "Use only ids from the list. Tag what the passage actually teaches or shows, "
        f"not what it mentions in passing. At most {MAX_TAGS} ids, most specific first; "
        "use a branch id (like serve) only when no leaf fits.\n"
        'Reply with JSON only: {"tags": ["id", ...]}. Reply {"tags": []} if nothing fits.\n\n'
        f"TAXONOMY\n{tax_text}"
    )
    return [{"role": "system", "content": system}, {"role": "user", "content": f"PASSAGE\n{text}"}]


def parse_tags(reply: str, valid: set[str]) -> tuple[list[str], list[str]]:
    """Return (kept ids in order, rejected ids). Unparseable replies give ([], ["<unparseable>"])."""
    m = JSON_RE.search(reply)
    try:
        raw = json.loads(m.group(0))["tags"] if m else None
    except (ValueError, KeyError, TypeError):
        raw = None
    if not isinstance(raw, list):
        return [], ["<unparseable>"]
    kept, rejected = [], []
    for t in raw:
        t = str(t).strip()
        if t in valid and t not in kept:
            kept.append(t)
        elif t not in valid:
            rejected.append(t)
    return kept[:MAX_TAGS], rejected


def tag_chunks(chunks: list[Chunk], terms: dict[str, dict], out_path: Path,
               chat_fn: Callable[[list[dict]], str], max_videos: int | None = None) -> dict:
    """Tag every chunk not already in out_path. With max_videos, only the first N videos
    (sorted by id) are tagged, so a 50-video trial is repeatable."""
    done = set()
    if out_path.exists():
        with out_path.open(encoding="utf-8") as f:
            done = {json.loads(line)["chunk_id"] for line in f if line.strip()}
    if max_videos:
        keep = set(sorted({c.video_id for c in chunks})[:max_videos])
        chunks = [c for c in chunks if c.video_id in keep]
    tax_text, valid = taxonomy_prompt(terms), set(terms)
    stats = {"tagged": 0, "skipped": 0, "rejected_ids": 0, "empty": 0}
    out_path.parent.mkdir(parents=True, exist_ok=True)
    with out_path.open("a", encoding="utf-8") as out:
        for c in chunks:
            if c.id in done:
                stats["skipped"] += 1
                continue
            tags, rejected = parse_tags(chat_fn(build_messages(c.text, tax_text)), valid)
            out.write(json.dumps({"chunk_id": c.id, "video_id": c.video_id, "start": c.start,
                                  "tags": tags, "rejected": rejected}, ensure_ascii=False) + "\n")
            out.flush()
            stats["tagged"] += 1
            stats["rejected_ids"] += len(rejected)
            stats["empty"] += not tags
    return stats


def write_sample(tags_path: Path, chunks: list[Chunk], terms: dict[str, dict], out_csv: Path,
                 n: int = 200, seed: int = 7) -> int:
    by_id = {c.id: c for c in chunks}
    with tags_path.open(encoding="utf-8") as f:
        rows = [json.loads(line) for line in f if line.strip()]
    rows = [r for r in rows if r["chunk_id"] in by_id]
    sample = random.Random(seed).sample(rows, min(n, len(rows)))
    out_csv.parent.mkdir(parents=True, exist_ok=True)
    with out_csv.open("w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["chunk_id", "passage", "tags", "all_correct (y/n)", "wrong_tags", "missing_tags"])
        for r in sample:
            names = "; ".join(f"{t} ({terms[t]['name']})" for t in r["tags"])
            w.writerow([r["chunk_id"], by_id[r["chunk_id"]].text, names, "", "", ""])
    return len(sample)


def score_sample(csv_path: Path) -> dict:
    with csv_path.open(encoding="utf-8") as f:
        rows = list(csv.DictReader(f))
    marked = [r for r in rows if r["all_correct (y/n)"].strip().lower() in {"y", "n"}]
    correct = sum(r["all_correct (y/n)"].strip().lower() == "y" for r in marked)
    split = lambda s: [x for x in re.split(r"[;,\s]+", s.strip()) if x]  # noqa: E731
    total_tags = sum(len([t for t in r["tags"].split("; ") if t]) for r in marked)
    wrong = sum(len(split(r["wrong_tags"])) for r in marked)
    missing = sum(len(split(r["missing_tags"])) for r in marked)
    share = round(correct / len(marked), 3) if marked else None
    return {
        "marked": len(marked), "unmarked": len(rows) - len(marked),
        "passages_all_correct": share,
        "tag_precision": round(1 - wrong / total_tags, 3) if total_tags else None,
        "missing_tags": missing,
        "gate_90": None if share is None else ("pass" if share >= GATE else "fail"),
    }
