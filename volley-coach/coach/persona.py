"""Draft the coach's persona from the videos: principles, recurring phrases, teaching style.

Map: batches of passages, spread across videos, each give items with the passage ids that
show them. Reduce: the model merges the items; every merged item must cite passage ids
that were really sampled, or it is dropped. The draft is written for a person to review;
persona.md is never overwritten.
"""
from __future__ import annotations

import json
import re
from collections import defaultdict
from typing import Callable

from .answer import fmt_time
from .chunk import Chunk

JSON_RE = re.compile(r"\{.*\}", re.S)
KINDS = {"principles": "Coaching principles", "phrases": "Phrases and cues they repeat",
         "style": "How they teach"}
LIMITS = {"principles": 10, "phrases": 10, "style": 6}


def spread_sample(chunks: list[Chunk], n: int) -> list[Chunk]:
    """Up to n passages, taken round-robin across videos so no single video dominates."""
    by_video: dict[str, list[Chunk]] = defaultdict(list)
    for c in sorted(chunks, key=lambda c: (c.video_id, c.start)):
        by_video[c.video_id].append(c)
    queues = [v[::max(1, len(v) // 4)] for v in by_video.values()]  # spread within a video too
    out, i = [], 0
    while len(out) < n and any(i < len(q) for q in queues):
        out += [q[i] for q in queues if i < len(q)][: n - len(out)]
        i += 1
    return out


def _json(reply: str) -> dict | None:
    m = JSON_RE.search(reply)
    try:
        return json.loads(m.group(0)) if m else None
    except ValueError:
        return None


def _clean(items, allowed: set[str]) -> list[dict]:
    out = []
    for it in items or []:
        if not isinstance(it, dict) or not str(it.get("text") or "").strip():
            continue
        ev = sorted({e for e in it.get("evidence") or [] if e in allowed})
        if ev:
            out.append({"text": str(it["text"]).strip()[:300], "evidence": ev})
    return out


def map_batch(batch: list[Chunk], chat_fn: Callable[[list[dict]], str]) -> dict[str, list[dict]]:
    system = ("You study a volleyball coach through passages from their videos. Note what is characteristic "
              "of this coach, not generic volleyball advice:\n"
              "- principles: beliefs about coaching and the game they state or clearly act on;\n"
              "- phrases: cues and expressions in their own words, quoted exactly;\n"
              "- style: how they explain, correct and encourage.\n"
              "Every item cites the passage ids that show it. Reply with JSON only: "
              '{"principles": [{"text": str, "evidence": [id]}], "phrases": [...], "style": [...]}.')
    user = "\n\n".join(f"PASSAGE {c.id}\n{c.text}" for c in batch)
    raw = _json(chat_fn([{"role": "system", "content": system}, {"role": "user", "content": user}])) or {}
    allowed = {c.id for c in batch}
    return {k: _clean(raw.get(k), allowed) for k in KINDS}


def reduce_items(items: dict[str, list[dict]], allowed: set[str],
                 chat_fn: Callable[[list[dict]], str]) -> dict[str, list[dict]]:
    system = ("Merge notes about one volleyball coach. Combine items that say the same thing, keep the coach's "
              "exact words for phrases, and union their evidence ids. Keep at most "
              + ", ".join(f"{v} {k}" for k, v in LIMITS.items())
              + ", preferring items with more evidence. Reply with JSON only, same shape as the input.")
    raw = _json(chat_fn([{"role": "system", "content": system},
                         {"role": "user", "content": json.dumps(items, ensure_ascii=False)}]))
    if raw is None:  # fall back to the unmerged items
        raw = items
    merged = {k: _clean(raw.get(k), allowed) for k in KINDS}
    return {k: sorted(v, key=lambda it: -len(it["evidence"]))[:LIMITS[k]] for k, v in merged.items()}


def build_persona(chunks: list[Chunk], chat_fn: Callable[[list[dict]], str], sample: int = 120,
                  batch_size: int = 10) -> tuple[dict[str, list[dict]], list[Chunk]]:
    picked = spread_sample(chunks, sample)
    collected: dict[str, list[dict]] = {k: [] for k in KINDS}
    for i in range(0, len(picked), batch_size):
        for k, v in map_batch(picked[i:i + batch_size], chat_fn).items():
            collected[k] += v
    return reduce_items(collected, {c.id for c in picked}, chat_fn), picked


def render(profile: dict[str, list[dict]], picked: list[Chunk], meta: dict[str, dict]) -> str:
    by_id = {c.id: c for c in picked}
    videos = len({c.video_id for c in picked})
    lines = ["# Coach persona: draft for review", "",
             f"Drawn from {len(picked)} passages across {videos} videos. Every line cites the passages it came from.",
             "Review it with someone who knows the coach: delete anything they would not say, then copy what is",
             "left into persona.md. Lines marked (1 passage) have the least support.", ""]
    for k, title in KINDS.items():
        lines += [f"## {title}", ""]
        if not profile[k]:
            lines += ["Nothing with enough evidence in this sample.", ""]
            continue
        for it in profile[k]:
            refs = [f"{meta.get(by_id[e].video_id, {}).get('title') or by_id[e].video_id} {fmt_time(by_id[e].start)}"
                    for e in it["evidence"][:3]]
            more = len(it["evidence"]) - 3
            weak = " (1 passage)" if len(it["evidence"]) == 1 else ""
            lines.append(f"- {it['text']}{weak}. Seen in: {'; '.join(refs)}" + (f" and {more} more" if more > 0 else ""))
        lines.append("")
    return "\n".join(lines)
