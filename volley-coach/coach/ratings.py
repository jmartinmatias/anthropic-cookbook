"""After-practice ratings: what worked for this team feeds the next plan."""
from __future__ import annotations

import datetime
import difflib
import json
import re
from pathlib import Path

POOR = 2.0  # average at or below this pushes a drill to the back of the queue


def key(name: str) -> str:
    return re.sub(r"[^a-z0-9]+", " ", name.lower()).strip()


def add_rating(path: Path, name: str, score: int, note: str = "", today: str | None = None) -> None:
    if not 1 <= score <= 5:
        raise ValueError("score must be 1 to 5")
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("a", encoding="utf-8") as f:
        f.write(json.dumps({"drill": name, "score": score, "note": note,
                            "date": today or datetime.date.today().isoformat()}, ensure_ascii=False) + "\n")


def load_ratings(path: Path) -> dict[str, dict]:
    """{drill key: {"avg", "count", "last_note"}}"""
    if not path.exists():
        return {}
    acc: dict[str, list[dict]] = {}
    with path.open(encoding="utf-8") as f:
        for line in f:
            if line.strip():
                r = json.loads(line)
                acc.setdefault(key(r["drill"]), []).append(r)
    return {k: {"avg": round(sum(r["score"] for r in v) / len(v), 1), "count": len(v),
                "last_note": next((r["note"] for r in reversed(v) if r["note"]), "")}
            for k, v in acc.items()}


def apply_ratings(drills: list[dict], ratings: dict[str, dict]) -> list[dict]:
    return [{**d, "rating": ratings.get(key(d["name"]))} for d in drills]


def resolve_name(name: str, library_names: list[str]) -> tuple[str | None, list[str]]:
    """Exact (ignoring case and punctuation) match, else None and close suggestions."""
    by_key = {key(n): n for n in library_names}
    if key(name) in by_key:
        return by_key[key(name)], []
    return None, [by_key[k] for k in difflib.get_close_matches(key(name), list(by_key), n=3, cutoff=0.5)]
