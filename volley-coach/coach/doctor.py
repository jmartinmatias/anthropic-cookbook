"""Check the setup on both Macs and say how to fix what is missing."""
from __future__ import annotations

import importlib.util
import json
import shutil
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

OK, WARN, FAIL = "ok", "warn", "FAIL"


def _count_lines(path: Path) -> int:
    with path.open(encoding="utf-8") as f:
        return sum(1 for line in f if line.strip())


def check_model(cfg: dict) -> tuple[str, str]:
    url = cfg["llm"]["base_url"].rstrip("/")
    body = json.dumps({"model": cfg["llm"]["model"], "max_tokens": 5, "temperature": 0,
                       "messages": [{"role": "user", "content": "Reply with the word ok."}]}).encode()
    req = urllib.request.Request(f"{url}/chat/completions", data=body,
                                 headers={"Content-Type": "application/json"})
    start = time.time()
    try:
        with urllib.request.urlopen(req, timeout=60) as resp:
            json.load(resp)["choices"][0]["message"]["content"]
    except (urllib.error.URLError, OSError, KeyError, ValueError) as e:
        return FAIL, (f"model server not answering at {url} ({e.__class__.__name__}). On the MacBook Pro run "
                      "mlx_lm.server --host 0.0.0.0 --port 8080 --model <model>, keep it awake with "
                      "caffeinate -dims, and set [llm] base_url in config.toml to its address "
                      "(scutil --get LocalHostName, then <name>.local).")
    return OK, f"model server answered in {time.time() - start:.1f} s at {url}"


def run_checks(cfg: dict, config_path: Path, model: bool = True) -> list[tuple[str, str, str]]:
    r: list[tuple[str, str, str]] = []
    add = lambda name, status, msg: r.append((name, status, msg))  # noqa: E731

    v = sys.version_info
    add("python", OK if v >= (3, 11) else FAIL,
        f"{v.major}.{v.minor}" + ("" if v >= (3, 11) else ": need 3.11 or newer (brew install python@3.12)"))
    add("config", OK if config_path.exists() else WARN,
        str(config_path) if config_path.exists() else "no config.toml, using defaults: cp config.example.toml config.toml")

    tax = Path(cfg["paths"]["taxonomy"])
    if tax.exists():
        from .tagger import load_taxonomy
        add("taxonomy", OK, f"{len(load_taxonomy(tax))} terms in {tax}")
    else:
        add("taxonomy", FAIL, f"{tax} not found: run commands from the volley-coach folder")

    persona = Path(cfg["paths"]["persona"])
    add("persona", OK if persona.exists() else FAIL, str(persona) if persona.exists() else f"{persona} not found")

    if cfg["search"]["use_embeddings"]:
        found = importlib.util.find_spec("sentence_transformers") is not None
        add("embeddings", OK if found else WARN, "sentence-transformers installed" if found else
            "sentence-transformers missing: pip install -r requirements.txt, or set use_embeddings = false")
    add("transcription", OK if shutil.which("ffmpeg") and importlib.util.find_spec("mlx_whisper") else WARN,
        "ffmpeg and mlx-whisper ready" if shutil.which("ffmpeg") and importlib.util.find_spec("mlx_whisper")
        else "only needed to transcribe videos: brew install ffmpeg; pip install mlx-whisper")

    data = Path(cfg["paths"]["data_dir"])
    steps = [("segments", data / "segments.jsonl", "python -m coach ingest <transcripts folder>"),
             ("index", Path(cfg["paths"]["index_dir"]) / "chunks.jsonl", "python -m coach index"),
             ("tags", data / "tags.jsonl", "python -m coach tag --videos 50"),
             ("drills", data / "drills.jsonl", "python -m coach drills --videos 50")]
    for name, path, fix in steps:
        if path.exists():
            add(name, OK, f"{_count_lines(path)} rows in {path}")
        else:
            add(name, WARN, f"none yet: {fix}")

    if model:
        status, msg = check_model(cfg)
        add("model", status, msg)
    return r


def report(results: list[tuple[str, str, str]]) -> int:
    for name, status, msg in results:
        print(f"{status:>4}  {name:<13} {msg}")
    fails = sum(s == FAIL for _, s, _ in results)
    print(f"\n{fails} problem(s) to fix" if fails else "\nReady.")
    return 1 if fails else 0
