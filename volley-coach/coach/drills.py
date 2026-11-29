"""Drill library: extract drills from passages, then find drills that fit a team.

Each drill keeps the passage (and so the video moment) that shows it: the ontology's
rule that every fact carries its supporting segment.
"""
from __future__ import annotations

import json
import re
from pathlib import Path
from typing import Callable

from .chunk import Chunk
from .tagger import taxonomy_prompt

JSON_RE = re.compile(r"\{.*\}", re.S)
ALWAYS_AVAILABLE = {"equipment.balls"}


def build_messages(text: str, tax_text: str) -> list[dict]:
    system = (
        "You extract volleyball drills from coaching passages.\n"
        "A drill is an exercise a coach can run. Extract only drills the passage shows or "
        "explains well enough to run; ignore drills only named in passing.\n"
        "Use taxonomy ids from the list for trains (skill ids), format, equipment, levels and "
        "ages. Leave a field empty or null when the passage does not say; never guess numbers.\n"
        'Reply with JSON only: {"drills": [{"name": str, "summary": str, "players_min": int|null, '
        '"players_max": int|null, "minutes": int|null, "format": id|null, "trains": [id], '
        '"equipment": [id], "levels": [id], "ages": [id], "cues": [str], "errors": [str]}]}. '
        'Reply {"drills": []} if the passage has no runnable drill.\n\n'
        f"TAXONOMY\n{tax_text}"
    )
    return [{"role": "system", "content": system}, {"role": "user", "content": f"PASSAGE\n{text}"}]


def _int(v, lo: int, hi: int) -> int | None:
    try:
        v = int(v)
    except (TypeError, ValueError):
        return None
    return v if lo <= v <= hi else None


def validate(d: dict, terms: dict[str, dict]) -> dict | None:
    """Keep a drill only with a name; keep ids only from the right facet."""
    name = str(d.get("name") or "").strip()
    if not name:
        return None
    ids = lambda key, prefix: [t for t in (d.get(key) or [])  # noqa: E731
                               if isinstance(t, str) and t in terms and t.startswith(prefix)]
    skills = [t for t in (d.get("trains") or []) if isinstance(t, str) and t in terms
              and terms[t]["facet"] in {"Skill and technique", "Systems and tactics"}]
    pmin, pmax = _int(d.get("players_min"), 1, 30), _int(d.get("players_max"), 1, 30)
    if pmin and pmax and pmin > pmax:
        pmin, pmax = pmax, pmin
    fmt = d.get("format")
    return {
        "name": name[:120], "summary": str(d.get("summary") or "").strip()[:400],
        "players_min": pmin, "players_max": pmax, "minutes": _int(d.get("minutes"), 1, 120),
        "format": fmt if isinstance(fmt, str) and fmt in terms and fmt.startswith("format.") else None,
        "trains": skills, "equipment": ids("equipment", "equipment."),
        "levels": ids("levels", "level."), "ages": ids("ages", "age."),
        "cues": [str(c)[:160] for c in (d.get("cues") or [])][:5],
        "errors": [str(e)[:160] for e in (d.get("errors") or [])][:5],
    }


def parse_drills(reply: str, terms: dict[str, dict]) -> list[dict] | None:
    m = JSON_RE.search(reply)
    try:
        raw = json.loads(m.group(0))["drills"] if m else None
    except (ValueError, KeyError, TypeError):
        raw = None
    if not isinstance(raw, list):
        return None
    return [v for v in (validate(d, terms) for d in raw if isinstance(d, dict)) if v]


def extract_drills(chunks: list[Chunk], terms: dict[str, dict], out_path: Path,
                   chat_fn: Callable[[list[dict]], str], max_videos: int | None = None) -> dict:
    done = set()
    if out_path.exists():
        with out_path.open(encoding="utf-8") as f:
            done = {json.loads(line)["chunk_id"] for line in f if line.strip()}
    if max_videos:
        keep = set(sorted({c.video_id for c in chunks})[:max_videos])
        chunks = [c for c in chunks if c.video_id in keep]
    tax_text = taxonomy_prompt(terms)
    stats = {"passages": 0, "skipped": 0, "drills": 0, "unparseable": 0}
    out_path.parent.mkdir(parents=True, exist_ok=True)
    with out_path.open("a", encoding="utf-8") as out:
        for c in chunks:
            if c.id in done:
                stats["skipped"] += 1
                continue
            drills = parse_drills(chat_fn(build_messages(c.text, tax_text)), terms)
            stats["unparseable"] += drills is None
            drills = drills or []
            out.write(json.dumps({"chunk_id": c.id, "video_id": c.video_id, "start": c.start,
                                  "drills": drills}, ensure_ascii=False) + "\n")
            out.flush()
            stats["passages"] += 1
            stats["drills"] += len(drills)
    return stats


def load_drills(path: Path) -> list[dict]:
    drills = []
    with path.open(encoding="utf-8") as f:
        for line in f:
            if not line.strip():
                continue
            row = json.loads(line)
            for i, d in enumerate(row["drills"]):
                drills.append({**d, "id": f"{row['chunk_id']}#{i}", "chunk_id": row["chunk_id"],
                               "video_id": row["video_id"], "start": row["start"]})
    return drills


def find_drills(drills: list[dict], players: int | None = None, have: set[str] | None = None,
                level: str | None = None, age: str | None = None, skill: str | None = None) -> list[dict]:
    """Drills that fit the team. Unknown fields (empty in the video) do not exclude a drill,
    but they are listed in "unknown" so the coach can check them."""
    fits = []
    for d in drills:
        unknown = []
        if players is not None:
            if d["players_min"] is None:
                unknown.append("players")
            elif d["players_min"] > players:
                continue
        if have is not None and not set(d["equipment"]) <= (have | ALWAYS_AVAILABLE):
            continue
        for key, want in (("levels", level), ("ages", age)):
            if want:
                if not d[key]:
                    unknown.append(key[:-1])
                elif want not in d[key]:
                    break
        else:
            if skill and not any(t == skill or t.startswith(skill + ".") for t in d["trains"]):
                continue
            fits.append({**d, "unknown": unknown})
    return merge_same_name(fits)


def merge_same_name(drills: list[dict]) -> list[dict]:
    """One entry per drill name; every video moment that shows it is kept in "moments"."""
    groups: dict[str, list[dict]] = {}
    for d in drills:
        groups.setdefault(re.sub(r"[^a-z0-9]+", " ", d["name"].lower()).strip(), []).append(d)
    merged = []
    for group in groups.values():
        group.sort(key=lambda d: (len(d["unknown"]), d["video_id"], d["start"]))
        merged.append({**group[0], "moments": [(d["video_id"], d["start"]) for d in group]})
    return sorted(merged, key=lambda d: (len(d["unknown"]), -len(d["moments"]), d["name"]))
