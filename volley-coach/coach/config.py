"""Load config.toml and fill in defaults."""
from __future__ import annotations

import copy
import tomllib
from pathlib import Path

DEFAULTS = {
    "paths": {
        "data_dir": "data",
        "index_dir": "data/index",
        "persona": "persona.md",
        "video_meta": "data/videos.csv",
        "taxonomy": "knowledge/taxonomy.json",
    },
    "llm": {
        # mlx_lm.server running on the MacBook Pro (see README).
        "base_url": "http://macbook-pro.local:8080/v1",
        "model": "mlx-community/Qwen3-14B-4bit",
        "temperature": 0.3,
        "max_tokens": 900,
        "timeout": 300,
    },
    "search": {
        "top_k": 6,
        "use_embeddings": True,
        "embed_model": "intfloat/multilingual-e5-base",
        "query_prefix": "query: ",
        "passage_prefix": "passage: ",
    },
    "chunk": {"target_seconds": 60, "min_seconds": 20, "max_seconds": 90},
    "transcribe": {"model": "mlx-community/whisper-large-v3-turbo"},
}


def _merge(base: dict, override: dict) -> dict:
    out = copy.deepcopy(base)
    for key, value in override.items():
        if isinstance(value, dict) and isinstance(out.get(key), dict):
            out[key] = _merge(out[key], value)
        else:
            out[key] = value
    return out


def load_config(path: str | Path | None = "config.toml") -> dict:
    if path and Path(path).exists():
        with open(path, "rb") as f:
            return _merge(DEFAULTS, tomllib.load(f))
    return copy.deepcopy(DEFAULTS)
