import json

from coach.chunk import Chunk
from coach.persona import build_persona, map_batch, reduce_items, render, spread_sample

CHUNKS = [Chunk(f"{v}@{t}", v, t, t + 60, f"{v} text {t}") for v in "abc" for t in range(0, 600, 60)]


def test_spread_sample_covers_every_video():
    picked = spread_sample(CHUNKS, 6)
    assert len(picked) == 6 and {c.video_id for c in picked} == {"a", "b", "c"}


def test_map_drops_items_without_real_evidence():
    batch = CHUNKS[:2]
    reply = json.dumps({"principles": [{"text": "Feet first", "evidence": ["a@0", "zzz@0"]},
                                       {"text": "Invented", "evidence": ["zzz@0"]}, {"text": "", "evidence": ["a@0"]}],
                        "phrases": "not a list"})
    got = map_batch(batch, lambda m: reply)
    assert got["principles"] == [{"text": "Feet first", "evidence": ["a@0"]}]
    assert got["phrases"] == [] and got["style"] == []


def test_reduce_limits_sorts_and_falls_back():
    items = {"principles": [{"text": f"p{i}", "evidence": ["a@0"] * 1 + (["b@0"] if i == 11 else [])} for i in range(12)],
             "phrases": [], "style": []}
    out = reduce_items(items, {"a@0", "b@0"}, lambda m: "unreadable")
    assert len(out["principles"]) == 10 and out["principles"][0]["text"] == "p11"


def test_build_and_render():
    def chat(m):
        if "Merge notes" in m[0]["content"]:
            return m[1]["content"]
        ids = [l.split()[1] for l in m[1]["content"].splitlines() if l.startswith("PASSAGE ")]
        return json.dumps({"principles": [{"text": "Fundamentals first", "evidence": ids}], "phrases": [], "style": []})
    profile, picked = build_persona(CHUNKS, chat, sample=9, batch_size=3)
    text = render(profile, picked, {"a": {"title": "Video A"}})
    assert "Drawn from 9 passages across 3 videos" in text and "Video A 0:00" in text and "and" in text
