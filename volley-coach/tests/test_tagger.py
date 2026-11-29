import csv
import json
from pathlib import Path

from coach.chunk import Chunk
from coach.tagger import (build_messages, load_taxonomy, parse_tags, score_sample, tag_chunks,
                          taxonomy_prompt, write_sample)

TAX = Path(__file__).parent.parent / "knowledge" / "taxonomy.json"


def test_taxonomy_loads_all_terms():
    terms = load_taxonomy(TAX)
    assert len(terms) == 121
    assert terms["receive.platform"]["facet"] == "Skill and technique"
    assert "serve.float (Standing float serve)" in taxonomy_prompt(terms)


def test_parse_tags_filters_and_handles_junk():
    valid = {"receive.platform", "receive.footwork"}
    reply = 'Sure! {"tags": ["receive.platform", "made.up", "receive.platform", "receive.footwork"]}'
    assert parse_tags(reply, valid) == (["receive.platform", "receive.footwork"], ["made.up"])
    assert parse_tags("no json here", valid) == ([], ["<unparseable>"])
    assert parse_tags('{"tags": "receive.platform"}', valid) == ([], ["<unparseable>"])


def test_tag_chunks_is_resumable_and_limits_videos(tmp_path):
    terms = load_taxonomy(TAX)
    chunks = [Chunk("a@0", "a", 0, 60, "keep your platform still"),
              Chunk("b@0", "b", 0, 60, "toss in front of your shoulder")]
    calls = []
    def fake(messages):
        calls.append(messages)
        assert "TAXONOMY" in messages[0]["content"]
        return '{"tags": ["receive.platform", "nope"]}'
    out = tmp_path / "tags.jsonl"
    stats = tag_chunks(chunks, terms, out, fake, max_videos=1)
    assert stats == {"tagged": 1, "skipped": 0, "rejected_ids": 1, "empty": 0}
    stats = tag_chunks(chunks, terms, out, fake)
    assert stats["tagged"] == 1 and stats["skipped"] == 1 and len(calls) == 2
    rows = [json.loads(l) for l in out.read_text().splitlines()]
    assert [r["chunk_id"] for r in rows] == ["a@0", "b@0"]


def test_sample_and_score(tmp_path):
    terms = load_taxonomy(TAX)
    chunks = [Chunk(f"v{i}@0", f"v{i}", 0, 60, f"text {i}") for i in range(5)]
    tags = tmp_path / "tags.jsonl"
    tags.write_text("".join(json.dumps({"chunk_id": c.id, "video_id": c.video_id, "start": 0,
                                        "tags": ["serve.float", "serve.toss"], "rejected": []}) + "\n"
                            for c in chunks))
    out = tmp_path / "check.csv"
    assert write_sample(tags, chunks, terms, out, n=3) == 3
    rows = list(csv.DictReader(out.open()))
    assert rows[0]["tags"] == "serve.float (Standing float serve); serve.toss (Toss and contact point)"
    rows[0]["all_correct (y/n)"] = "y"
    rows[1]["all_correct (y/n)"] = "n"; rows[1]["wrong_tags"] = "serve.toss"; rows[1]["missing_tags"] = "serve.targeting"
    with out.open("w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=rows[0].keys()); w.writeheader(); w.writerows(rows)
    assert score_sample(out) == {"marked": 2, "unmarked": 1, "passages_all_correct": 0.5,
                                 "tag_precision": 0.75, "missing_tags": 1, "gate_90": "fail"}


def test_messages_shape():
    m = build_messages("passage", "Skill: serve (Serve)")
    assert m[0]["role"] == "system" and m[1]["content"].startswith("PASSAGE")
