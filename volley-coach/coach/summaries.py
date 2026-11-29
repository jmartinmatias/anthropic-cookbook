"""Topic summaries: one cited summary per taxonomy branch, for broad questions.

Built from passages already tagged with the branch (tags.jsonl), spread across videos.
Citations are passage ids; any the model invents are removed, and a summary with no
valid citation is not kept.
"""
from __future__ import annotations

import json
import re
from pathlib import Path
from typing import Callable

from .chunk import Chunk
from .persona import spread_sample

CITE_RE = re.compile(r"\[([^\[\]\s]+@\d+)\]")
BROAD_RE = re.compile(r"\b(philosophy|approach|overview|in general|everything|big picture|think about|"
                      r"how does (?:the )?coach|filosof[ií]a|en general|enfoque|todo sobre|c[oó]mo piensa)\b", re.I)


def branches(terms: dict[str, dict]) -> dict[str, str]:
    """{branch id: name}: the top terms of the skill and tactics facets."""
    return {t: v["name"] for t, v in terms.items()
            if v.get("parent") is None and v["facet"] in {"Skill and technique", "Systems and tactics"}}


def in_branch(tag: str, branch: str, terms: dict[str, dict]) -> bool:
    while tag:
        if tag == branch:
            return True
        tag = terms.get(tag, {}).get("parent")
    return False


def summarise_branch(branch: str, name: str, passages: list[Chunk],
                     chat_fn: Callable[[list[dict]], str]) -> dict | None:
    system = (f"Summarise what this coach teaches about {name} in volleyball, using only the passages given. "
              "Write 5 to 10 sentences in plain words: the main ideas, the cues they use, the mistakes they warn "
              "about, and how ideas build on each other. End every sentence with the passage ids that support it "
              "in brackets, like [a@120]. Do not add anything the passages do not say.")
    user = "\n\n".join(f"PASSAGE {c.id}\n{c.text}" for c in passages)
    text = chat_fn([{"role": "system", "content": system}, {"role": "user", "content": user}]).strip()
    allowed = {c.id for c in passages}
    text = CITE_RE.sub(lambda m: m.group(0) if m.group(1) in allowed else "", text)
    cited = sorted(set(CITE_RE.findall(text)))
    if not cited:
        return None
    return {"name": name, "summary": re.sub(r"\s+([.,;])", r"\1", re.sub(r" {2,}", " ", text)),
            "citations": cited, "passages": len(passages)}


def build_summaries(chunks: list[Chunk], tags_path: Path, terms: dict[str, dict],
                    chat_fn: Callable[[list[dict]], str], per_topic: int = 30,
                    min_passages: int = 3) -> dict[str, dict]:
    by_id = {c.id: c for c in chunks}
    with tags_path.open(encoding="utf-8") as f:
        tagged = [json.loads(line) for line in f if line.strip()]
    out = {}
    for branch, name in branches(terms).items():
        hits = [by_id[r["chunk_id"]] for r in tagged
                if r["chunk_id"] in by_id and any(in_branch(t, branch, terms) for t in r["tags"])]
        if len(hits) < min_passages:
            continue
        s = summarise_branch(branch, name, spread_sample(hits, per_topic), chat_fn)
        if s:
            out[branch] = s
    return out


def pick_topic(question: str, summaries: dict[str, dict], terms: dict[str, dict]) -> str | None:
    """The summarised branch whose name, aliases or child terms best match the question."""
    words = set(re.findall(r"\w+", question.lower()))
    best, best_score = None, 0
    for branch in summaries:
        vocab = set(re.findall(r"\w+", terms[branch]["name"].lower()))
        for t, v in terms.items():
            if in_branch(t, branch, terms):
                vocab |= set(re.findall(r"\w+", v["name"].lower()))
        vocab |= set(branch.replace("tactics.", "").split("."))
        vocab -= {"and", "the", "to", "of", "a", "by", "in"}
        score = 2 * len(words & vocab) + sum(1 for w in words - vocab for v in vocab
                                             if len(w) >= 4 and len(v) >= 4 and w[:4] == v[:4])
        if score > best_score:
            best, best_score = branch, score
    return best


def render_summary(s: dict, chunks_by_id: dict[str, Chunk], meta: dict, link) -> str:
    from .answer import fmt_time
    order: list[str] = []
    def num(m):
        if m.group(1) not in order:
            order.append(m.group(1))
        return f"[{order.index(m.group(1)) + 1}]"
    text = CITE_RE.sub(num, s["summary"])
    lines = [f"What the videos say about {s['name'].lower()} (summary of {s['passages']} passages):", "", text, "",
             "Sources:"]
    for i, cid in enumerate(order, 1):
        c = chunks_by_id.get(cid)
        if c:
            m = meta.get(c.video_id, {})
            lines.append(f"  [{i}] {m.get('title') or c.video_id} {fmt_time(c.start)}  {link(m.get('url'), c.start) or ''}".rstrip())
    return "\n".join(lines)
