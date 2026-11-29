"""Minimal client for an OpenAI-compatible chat endpoint (e.g. mlx_lm.server)."""
from __future__ import annotations

import json
import re
import urllib.request

THINK_RE = re.compile(r"<think>.*?</think>", re.S)


def chat(messages: list[dict], cfg: dict) -> str:
    llm = cfg["llm"]
    body = json.dumps({
        "model": llm["model"],
        "messages": messages,
        "temperature": llm["temperature"],
        "max_tokens": llm["max_tokens"],
    }).encode()
    req = urllib.request.Request(f"{llm['base_url'].rstrip('/')}/chat/completions",
                                 data=body, headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=llm["timeout"]) as resp:
        data = json.load(resp)
    text = data["choices"][0]["message"]["content"]
    return THINK_RE.sub("", text).strip()  # drop reasoning blocks some models emit
