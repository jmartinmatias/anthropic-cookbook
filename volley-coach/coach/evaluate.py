"""Score search (and optionally answers) against a question set.

Question file: one JSON object per line, for example
{"id": "q1", "question": "How do I fix a passer who swings her arms?",
 "source": "real", "type": "covered",
 "expected": [{"video_id": "passing-basics", "start": 222}]}

- source: "real" (asked by a real user) or "written" (made up to probe a weak spot)
- type:   "covered" (the videos answer it) or "novel" (they don't)
- expected: where the answer is; only needed for covered questions
"""
from __future__ import annotations

import json
from pathlib import Path

TOLERANCE = 30  # seconds of slack around an expected timestamp


def load_questions(path: Path) -> list[dict]:
    with path.open(encoding="utf-8") as f:
        return [json.loads(line) for line in f if line.strip()]


def first_hit_rank(hits, expected: list[dict]) -> int | None:
    for rank, c in enumerate(hits, 1):
        for e in expected:
            if c.video_id == e["video_id"] and \
                    c.start - TOLERANCE <= e.get("start", c.start) <= c.end + TOLERANCE:
                return rank
    return None


def run(questions: list[dict], index, k: int, answer_fn=None) -> tuple[list[dict], dict]:
    results = []
    for q in questions:
        hits = index.search(q["question"], k=k)
        row = {**q, "retrieved": [c.id for c in hits]}
        if q.get("expected"):
            row["hit_rank"] = first_hit_rank(hits, q["expected"])
        if answer_fn:
            out = answer_fn(q["question"])
            row["answer"], row["check"] = out["answer"], out["check"]
        results.append(row)
    return results, summarize(results, k)


def summarize(results: list[dict], k: int) -> dict:
    scored = [r for r in results if "hit_rank" in r]
    hits = [r for r in scored if r["hit_rank"] is not None]
    summary = {
        "questions": len(results),
        "real_share": round(sum(r.get("source") == "real" for r in results)
                            / max(len(results), 1), 2),
        "novel": sum(r.get("type") == "novel" for r in results),
        f"hit@{k}": round(len(hits) / len(scored), 2) if scored else None,
        "mrr": round(sum(1 / r["hit_rank"] for r in hits) / len(scored), 3) if scored else None,
    }
    answered = [r for r in results if "check" in r]
    if answered:
        summary["answers_with_invalid_citations"] = sum(bool(r["check"]["invalid"]) for r in answered)
        total = sum(r["check"]["sentences"] for r in answered)
        summary["uncited_sentence_share"] = round(
            sum(r["check"]["uncited_sentences"] for r in answered) / max(total, 1), 2)
    return summary
