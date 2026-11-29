"""Build grounded prompts, call the model and check the citations it returns."""
from __future__ import annotations

import re

from .chunk import Chunk
from .ingest import video_link

RULES = """\
Rules for every answer:
1. Base drills, cues and technique points on the numbered SOURCES. Put the source
   number in brackets after each claim, like [2]. Never cite a number that is not listed.
2. If the sources do not cover the question, say so plainly. You may then add general
   coaching advice, but mark it with "(general advice, not from the videos)".
3. If the player's level, age, number of players or court time matters and is unknown,
   ask for it in one short question at the end.
4. Pain, injury, concussion or medical questions: give no diagnosis; tell them to see a
   qualified professional. For young players, keep jump and training load moderate.
5. Be concrete and short: what to do, the key cue, the common mistake.
"""

CITE_RE = re.compile(r"\[(\d+)\]")
SENTENCE_RE = re.compile(r"(?<=[.!?])\s+")


def fmt_time(seconds: float) -> str:
    s = int(seconds)
    h, m, s = s // 3600, (s % 3600) // 60, s % 60
    return f"{h}:{m:02d}:{s:02d}" if h else f"{m}:{s:02d}"


def source_info(hits: list[Chunk], meta: dict[str, dict]) -> list[dict]:
    out = []
    for n, c in enumerate(hits, 1):
        m = meta.get(c.video_id, {})
        out.append({
            "n": n, "video_id": c.video_id, "title": m.get("title") or c.video_id,
            "start": c.start, "end": c.end,
            "time": f"{fmt_time(c.start)}–{fmt_time(c.end)}",
            "link": video_link(m.get("url"), c.start), "text": c.text,
        })
    return out


def build_messages(question: str, sources: list[dict], persona: str,
                   history: list[dict] | None = None) -> list[dict]:
    block = "\n\n".join(f"[{s['n']}] {s['title']} ({s['time']})\n{s['text']}"
                        for s in sources)
    system = f"{persona.strip()}\n\n{RULES}"
    user = f"SOURCES:\n{block}\n\nQUESTION: {question}"
    return [{"role": "system", "content": system}, *(history or []),
            {"role": "user", "content": user}]


def check_citations(answer: str, n_sources: int) -> dict:
    cited = {int(x) for x in CITE_RE.findall(answer)}
    sentences = [s for s in SENTENCE_RE.split(answer.strip()) if len(s) > 40]
    uncited = [s for s in sentences
               if not CITE_RE.search(s) and "general advice" not in s.lower()
               and not s.rstrip().endswith("?")]
    return {
        "cited": sorted(cited),
        "invalid": sorted(c for c in cited if not 1 <= c <= n_sources),
        "uncited_sentences": len(uncited),
        "sentences": len(sentences),
    }


def ask(question: str, index, cfg: dict, persona: str, meta: dict[str, dict],
        history: list[dict] | None = None) -> dict:
    from .llm import chat

    hits = index.search(question, k=cfg["search"]["top_k"])
    sources = source_info(hits, meta)
    answer = chat(build_messages(question, sources, persona, history), cfg)
    return {"answer": answer, "sources": sources,
            "check": check_citations(answer, len(sources))}
