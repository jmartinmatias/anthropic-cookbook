"""Route a chat message: practice plan, drill search, or a normal coaching question.

Numbers (minutes, players) are read with patterns, which are exact; level, age, focus and
equipment are read by the model and kept only if they are taxonomy ids. Missing minutes or
players for a plan get a short follow-up question instead of a guess.
"""
from __future__ import annotations

import json
import re
from pathlib import Path
from typing import Callable

PLAN_RE = re.compile(r"\b(plan|practice|session|training|entrenamiento|sesi[oó]n|pr[aá]ctica)\b", re.I)
DRILL_RE = re.compile(r"\b(drills?|exercises?|ejercicios?)\b", re.I)
MIN_RE = re.compile(r"(\d{2,3})\s*(?:-|\s)?(?:min|mins|minute|minutes|minuto|minutos)\b", re.I)
HOUR_RE = re.compile(r"(\d(?:[.,]\d)?)\s*(?:h|hr|hrs|hours?|horas?)\b", re.I)
PLAYERS_RE = re.compile(r"(\d{1,2})\s*(?:players|kids|girls|boys|athletes|jugadores|jugadoras|niños|niñas|chicos|chicas)\b", re.I)
JSON_RE = re.compile(r"\{.*\}", re.S)
ERROR_RE = re.compile(r"\b(fix|fixing|correct|stop|keeps?|always|never|can'?t|cannot|won'?t|struggl\w*|problem|"
                      r"mistakes?|wrong|shank\w*|swing\w*|late|early|into the net|corregir|corrijo|arreglar|"
                      r"siempre|nunca|no pueden?|errores|fallan?)\b", re.I)


def intent(text: str) -> str:
    if PLAN_RE.search(text) and (MIN_RE.search(text) or HOUR_RE.search(text) or re.search(r"\bplan\b", text, re.I)):
        return "plan"
    if DRILL_RE.search(text):
        return "drills"
    from .summaries import BROAD_RE
    if BROAD_RE.search(text):
        return "broad"
    if ERROR_RE.search(text):
        return "error"
    return "question"


def drills_for_error(text: str, drills: list[dict], k: int = 3) -> list[dict]:
    """Drills whose listed errors and cues match the problem described (keyword ranking)."""
    from .drills import merge_same_name
    from .index import BM25, tokenize
    usable = [d for d in drills if d["errors"] or d["cues"]]
    if not usable:
        return []
    def stem(w: str) -> str:
        for suffix in ("ings", "ing", "ers", "er", "es", "ed", "s"):
            if w.endswith(suffix) and len(w) - len(suffix) >= 3 and not (suffix == "s" and w.endswith("ss")):
                return w[: -len(suffix)]
        return w
    words = lambda t: [stem(w) for w in tokenize(t)]  # noqa: E731
    bm = BM25([words(" ".join(d["errors"] * 2 + d["cues"] + [d["name"], d["summary"]])) for d in usable])
    hits = [{**usable[i], "unknown": []} for i, score in bm.top(" ".join(words(text)), 20) if score > 0]
    return merge_same_name(hits)[:k]


def numbers(text: str) -> dict:
    out = {}
    if m := MIN_RE.search(text):
        out["minutes"] = int(m.group(1))
    elif m := HOUR_RE.search(text):
        out["minutes"] = round(float(m.group(1).replace(",", ".")) * 60)
    if m := PLAYERS_RE.search(text):
        out["players"] = int(m.group(1))
    return out


def team_details(text: str, terms: dict[str, dict], chat_fn: Callable[[list[dict]], str]) -> dict:
    ids = lambda prefix: ", ".join(t for t in terms if t.startswith(prefix))  # noqa: E731
    branches = ", ".join(t for t, v in terms.items() if "." not in t and v["facet"] == "Skill and technique")
    system = ("Read a volleyball coach's request and return JSON only: "
              '{"level": id|null, "age": id|null, "focus": [skill id], "have": [equipment id]}. '
              f"Level ids: {ids('level.')}. Age ids: {ids('age.')}. Skill ids: {branches}. "
              f"Equipment ids: {ids('equipment.')}. Use null or [] for anything not stated.")
    m = JSON_RE.search(chat_fn([{"role": "system", "content": system}, {"role": "user", "content": text}]))
    try:
        raw = json.loads(m.group(0)) if m else {}
    except ValueError:
        raw = {}
    pick = lambda v, p: v if isinstance(v, str) and v in terms and v.startswith(p) else None  # noqa: E731
    focus = [f for f in raw.get("focus") or [] if isinstance(f, str) and f in terms
             and terms[f]["facet"] == "Skill and technique"][:2]
    have = [h for h in raw.get("have") or [] if pick(h, "equipment.")]
    return {"level": pick(raw.get("level"), "level."), "age": pick(raw.get("age"), "age."),
            "focus": focus, "have": have or None}


def route(text: str, cfg: dict, data_dir: Path, terms: dict[str, dict], meta: dict,
          chat_fn: Callable[[list[dict]], str], answer_fn: Callable[[str], dict]) -> dict:
    kind = intent(text)
    if kind == "question":
        return {"kind": kind, **answer_fn(text)}
    if kind == "broad":
        path = data_dir / "summaries.json"
        if path.exists():
            from .ingest import load_segments, video_link
            from .chunk import chunk_segments
            from .summaries import pick_topic, render_summary
            summaries = json.loads(path.read_text(encoding="utf-8"))
            topic = pick_topic(text, summaries, terms)
            if topic:
                c = cfg["chunk"]
                chunks = chunk_segments(load_segments(data_dir / "segments.jsonl"), c["target_seconds"],
                                        c["min_seconds"], c["max_seconds"])
                return {"kind": kind, "topic": topic, "sources": [],
                        "answer": render_summary(summaries[topic], {ch.id: ch for ch in chunks}, meta, video_link)}
        return {"kind": "question", **answer_fn(text)}
    if kind == "error":
        out = {"kind": kind, **answer_fn(text)}
        if (data_dir / "drills.jsonl").exists():
            from .answer import fmt_time
            from .drills import load_drills
            from .ingest import video_link
            found = drills_for_error(text, load_drills(data_dir / "drills.jsonl"))
            if found:
                lines = ["", "Drills that work on this:"]
                for d in found:
                    m = meta.get(d["video_id"], {})
                    cues = f" Cues: {'; '.join(d['cues'])}." if d["cues"] else ""
                    link = video_link(m.get("url"), d["start"]) or ""
                    lines.append(f"- {d['name']}.{cues} Watch: {m.get('title') or d['video_id']} "
                                 f"at {fmt_time(d['start'])} {link}".rstrip())
                out["answer"] = out["answer"].rstrip() + "\n" + "\n".join(lines)
        return out
    drills_path = data_dir / "drills.jsonl"
    if not drills_path.exists():
        return {"kind": kind, "answer": "The drill library is empty. Run: python -m coach drills", "sources": []}
    from .drills import find_drills, load_drills
    from .ingest import video_link
    details = {**team_details(text, terms, chat_fn), **numbers(text)}
    have = set(details["have"]) if details["have"] else None
    if kind == "plan":
        missing = [k for k in ("minutes", "players") if k not in details]
        if missing:
            ask = {"minutes": "how many minutes of court time", "players": "how many players"}
            return {"kind": kind, "answer": "To build the plan I need " + " and ".join(ask[k] for k in missing) + ".",
                    "sources": [], "details": details}
        from .plan import Team, build_plan, check_plan, render
        team = Team(details["minutes"], details["players"], have, details["level"], details["age"], details["focus"])
        from .ratings import apply_ratings, load_ratings
        fitting = find_drills(load_drills(drills_path), team.players, team.have, team.level, team.age)
        blocks = build_plan(apply_ratings(fitting, load_ratings(data_dir / "ratings.jsonl")), team)
        text_out = render(blocks, team, meta, video_link)
        problems = check_plan(blocks, team)
        if problems:
            text_out += "\nThis plan does not fit: " + "; ".join(problems) + "\n"
        return {"kind": kind, "answer": text_out, "sources": [], "details": details}
    found = find_drills(load_drills(drills_path), details.get("players"), have, details["level"],
                        details["age"], details["focus"][0] if details["focus"] else None)
    if not found:
        return {"kind": kind, "answer": "No drill in the library fits that. Try fewer limits.", "sources": [], "details": details}
    from .answer import fmt_time
    lines = [f"{len(found)} drills fit. The best {min(5, len(found))}:"]
    for d in found[:5]:
        m = meta.get(d["video_id"], {})
        link = video_link(m.get("url"), d["start"]) or ""
        lines.append(f"- {d['name']}: {d['summary']} Watch: {m.get('title') or d['video_id']} at {fmt_time(d['start'])} {link}".rstrip())
    return {"kind": kind, "answer": "\n".join(lines), "sources": [], "details": details}
