"""One pass that tags passages and extracts drills, several passages per model call.

The taxonomy prompt is the largest part of every request. Sending it once for a batch of
passages, and doing tags and drills in the same call, cuts the model time per passage.
Output files are the same as `tag` and `drills`, so tag-sample, find-drills and plan work
unchanged. A batch whose reply cannot be read is retried one passage at a time; a passage that still
cannot be read is left out, so the next run tries it again.
"""
from __future__ import annotations

import json
import re
import time
from pathlib import Path
from typing import Callable

from .chunk import Chunk
from .drills import parse_drills
from .tagger import MAX_TAGS, parse_tags, taxonomy_prompt

JSON_RE = re.compile(r"\{.*\}", re.S)


def build_messages(batch: list[Chunk], tax_text: str) -> list[dict]:
    system = (
        "You read volleyball coaching passages. For each passage return:\n"
        f"- tags: up to {MAX_TAGS} taxonomy ids for what the passage teaches or shows, most specific first;\n"
        "- drills: exercises the passage shows or explains well enough to run, with fields "
        "name, summary, players_min, players_max, minutes, format, trains, equipment, levels, ages, cues, errors. "
        "Use taxonomy ids for format, trains, equipment, levels and ages. Use null or [] when the passage "
        "does not say; never guess numbers.\n"
        'Reply with JSON only: {"passages": [{"id": str, "tags": [id], "drills": [...]}]}, one entry per passage, '
        "with the passage ids given.\n\n"
        f"TAXONOMY\n{tax_text}"
    )
    user = "\n\n".join(f"PASSAGE {c.id}\n{c.text}" for c in batch)
    return [{"role": "system", "content": system}, {"role": "user", "content": user}]


def parse_batch(reply: str, batch: list[Chunk], terms: dict[str, dict]) -> dict[str, dict] | None:
    """Return {chunk id: {"tags", "rejected", "drills"}} or None if the reply is unusable."""
    m = JSON_RE.search(reply)
    try:
        items = json.loads(m.group(0))["passages"] if m else None
    except (ValueError, KeyError, TypeError):
        items = None
    if not isinstance(items, list):
        return None
    wanted, out = {c.id for c in batch}, {}
    valid = set(terms)
    for it in items:
        if not isinstance(it, dict) or it.get("id") not in wanted:
            continue
        tags, rejected = parse_tags(json.dumps({"tags": it.get("tags", [])}), valid)
        drills = parse_drills(json.dumps({"drills": it.get("drills", [])}), terms) or []
        out[it["id"]] = {"tags": tags, "rejected": rejected, "drills": drills}
    return out if set(out) == wanted else None


def _done(path: Path) -> set[str]:
    if not path.exists():
        return set()
    with path.open(encoding="utf-8") as f:
        return {json.loads(line)["chunk_id"] for line in f if line.strip()}


def extract(chunks: list[Chunk], terms: dict[str, dict], data_dir: Path,
            chat_fn: Callable[[list[dict]], str], max_videos: int | None = None,
            batch_size: int = 4, clock: Callable[[], float] = time.monotonic) -> dict:
    tags_path, drills_path = data_dir / "tags.jsonl", data_dir / "drills.jsonl"
    all_chunks = chunks
    if max_videos:
        keep = set(sorted({c.video_id for c in chunks})[:max_videos])
        chunks = [c for c in chunks if c.video_id in keep]
    done = _done(tags_path) & _done(drills_path)
    todo = [c for c in chunks if c.id not in done]
    tax_text = taxonomy_prompt(terms)
    stats = {"passages": 0, "skipped": len(chunks) - len(todo), "calls": 0, "retried_alone": 0,
             "unreadable": 0, "drills": 0, "rejected_ids": 0}
    data_dir.mkdir(parents=True, exist_ok=True)
    start = clock()
    with tags_path.open("a", encoding="utf-8") as tf, drills_path.open("a", encoding="utf-8") as df:
        def write(c: Chunk, r: dict) -> None:
            base = {"chunk_id": c.id, "video_id": c.video_id, "start": c.start}
            tf.write(json.dumps({**base, "tags": r["tags"], "rejected": r["rejected"]}, ensure_ascii=False) + "\n")
            df.write(json.dumps({**base, "drills": r["drills"]}, ensure_ascii=False) + "\n")
            stats["passages"] += 1
            stats["drills"] += len(r["drills"])
            stats["rejected_ids"] += len(r["rejected"])

        for i in range(0, len(todo), batch_size):
            batch = todo[i:i + batch_size]
            stats["calls"] += 1
            result = parse_batch(chat_fn(build_messages(batch, tax_text)), batch, terms)
            if result is None and len(batch) > 1:
                result = {}
                for c in batch:
                    stats["calls"] += 1
                    stats["retried_alone"] += 1
                    one = parse_batch(chat_fn(build_messages([c], tax_text)), [c], terms)
                    result[c.id] = one[c.id] if one else None
            elif result is None:
                result = {batch[0].id: None}
            for c in batch:
                r = result.get(c.id)
                if r is None:  # not written, so the next run tries it again
                    stats["unreadable"] += 1
                    continue
                write(c, r)
            tf.flush()
            df.flush()
    seconds = clock() - start
    stats["seconds"] = round(seconds, 1)
    if stats["passages"]:
        per = seconds / stats["passages"]
        remaining = len(all_chunks) - len(_done(tags_path) & _done(drills_path))
        stats["seconds_per_passage"] = round(per, 2)
        stats["remaining_passages"] = remaining
        stats["projected_hours_for_remaining"] = round(per * remaining / 3600, 1)
    return stats
