"""Merge short transcript segments into ~1-minute passages that keep timestamps."""
from __future__ import annotations

from dataclasses import dataclass
from itertools import groupby

from .ingest import Segment

SENTENCE_END = (".", "!", "?", "…")


@dataclass
class Chunk:
    id: str
    video_id: str
    start: float
    end: float
    text: str


def _make(video_id: str, segs: list[Segment]) -> Chunk:
    start = segs[0].start
    return Chunk(f"{video_id}@{int(start)}", video_id, start, segs[-1].end,
                 " ".join(s.text for s in segs))


def chunk_segments(segments: list[Segment], target: float = 60,
                   min_len: float = 20, max_len: float = 90) -> list[Chunk]:
    chunks: list[Chunk] = []
    ordered = sorted(segments, key=lambda s: (s.video_id, s.start))
    for video_id, group in groupby(ordered, key=lambda s: s.video_id):
        segs = list(group)
        if all(s.end == 0 for s in segs):  # untimed text: one chunk per paragraph
            chunks.extend(_make(video_id, [s]) for s in segs)
            continue
        video_chunks: list[Chunk] = []
        buf: list[Segment] = []
        for seg in segs:
            buf.append(seg)
            length = buf[-1].end - buf[0].start
            at_sentence_end = seg.text.rstrip().endswith(SENTENCE_END)
            if (length >= target and at_sentence_end) or length >= max_len:
                video_chunks.append(_make(video_id, buf))
                buf = []
        if buf:
            tail = _make(video_id, buf)
            if video_chunks and tail.end - tail.start < min_len:
                last = video_chunks.pop()
                tail = Chunk(last.id, video_id, last.start, tail.end,
                             f"{last.text} {tail.text}")
            video_chunks.append(tail)
        chunks.extend(video_chunks)
    return chunks
