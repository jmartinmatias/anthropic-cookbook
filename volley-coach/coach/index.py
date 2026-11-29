"""Hybrid search: BM25 keywords + optional embeddings, fused by reciprocal rank."""
from __future__ import annotations

import json
import math
import re
from collections import Counter, defaultdict
from dataclasses import asdict
from pathlib import Path

from .chunk import Chunk

TOKEN_RE = re.compile(r"\w+")


def tokenize(text: str) -> list[str]:
    return TOKEN_RE.findall(text.lower())


class BM25:
    def __init__(self, docs: list[list[str]], k1: float = 1.5, b: float = 0.75):
        self.k1, self.b = k1, b
        self.lengths = [len(d) for d in docs]
        self.avgdl = (sum(self.lengths) / len(docs)) if docs else 0.0
        self.postings: dict[str, list[tuple[int, int]]] = defaultdict(list)
        for i, doc in enumerate(docs):
            for term, tf in Counter(doc).items():
                self.postings[term].append((i, tf))
        n = len(docs)
        self.idf = {t: math.log(1 + (n - len(p) + 0.5) / (len(p) + 0.5))
                    for t, p in self.postings.items()}

    def top(self, query: str, k: int) -> list[tuple[int, float]]:
        scores: dict[int, float] = defaultdict(float)
        for term in set(tokenize(query)):
            idf = self.idf.get(term)
            if idf is None:
                continue
            for i, tf in self.postings[term]:
                norm = self.k1 * (1 - self.b + self.b * self.lengths[i] / self.avgdl)
                scores[i] += idf * tf * (self.k1 + 1) / (tf + norm)
        return sorted(scores.items(), key=lambda x: -x[1])[:k]


class Embedder:
    def __init__(self, model: str, query_prefix: str = "", passage_prefix: str = ""):
        from sentence_transformers import SentenceTransformer  # optional dependency

        self.model = SentenceTransformer(model)
        self.name, self.qp, self.pp = model, query_prefix, passage_prefix

    def passages(self, texts: list[str]):
        return self.model.encode([self.pp + t for t in texts], batch_size=32,
                                 normalize_embeddings=True, show_progress_bar=True)

    def query(self, text: str):
        return self.model.encode([self.qp + text], normalize_embeddings=True)[0]


def rrf(rankings: list[list[int]], k: int = 60) -> list[tuple[int, float]]:
    scores: dict[int, float] = defaultdict(float)
    for ranking in rankings:
        for rank, doc in enumerate(ranking):
            scores[doc] += 1 / (k + rank + 1)
    return sorted(scores.items(), key=lambda x: -x[1])


class Index:
    def __init__(self, chunks: list[Chunk], embeddings=None, embedder: Embedder | None = None):
        self.chunks = chunks
        self.embeddings = embeddings
        self.embedder = embedder
        self.bm25 = BM25([tokenize(c.text) for c in chunks])

    @classmethod
    def build(cls, chunks: list[Chunk], embedder: Embedder | None = None,
              exclude_videos: set[str] | None = None) -> "Index":
        if exclude_videos:
            chunks = [c for c in chunks if c.video_id not in exclude_videos]
        embeddings = embedder.passages([c.text for c in chunks]) if embedder else None
        return cls(chunks, embeddings, embedder)

    def save(self, directory: Path) -> None:
        directory.mkdir(parents=True, exist_ok=True)
        with (directory / "chunks.jsonl").open("w", encoding="utf-8") as f:
            for c in self.chunks:
                f.write(json.dumps(asdict(c), ensure_ascii=False) + "\n")
        meta = {"embed_model": self.embedder.name if self.embedder else None}
        if self.embeddings is not None:
            import numpy as np
            np.save(directory / "embeddings.npy", self.embeddings)
        (directory / "meta.json").write_text(json.dumps(meta))

    @classmethod
    def load(cls, directory: Path, embedder: Embedder | None = None) -> "Index":
        with (directory / "chunks.jsonl").open(encoding="utf-8") as f:
            chunks = [Chunk(**json.loads(line)) for line in f if line.strip()]
        embeddings = None
        if embedder and (directory / "embeddings.npy").exists():
            import numpy as np
            embeddings = np.load(directory / "embeddings.npy")
        return cls(chunks, embeddings, embedder if embeddings is not None else None)

    def search(self, query: str, k: int = 6, pool: int = 50) -> list[Chunk]:
        rankings = [[i for i, _ in self.bm25.top(query, pool)]]
        if self.embedder is not None and self.embeddings is not None:
            sims = self.embeddings @ self.embedder.query(query)
            rankings.append(list(sims.argsort()[::-1][:pool]))
        return [self.chunks[i] for i, _ in rrf(rankings)[:k]]
