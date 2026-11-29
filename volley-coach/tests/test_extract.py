import json
from pathlib import Path

from coach.chunk import Chunk
from coach.drills import load_drills
from coach.extract import build_messages, extract, parse_batch
from coach.tagger import load_taxonomy

TERMS = load_taxonomy(Path(__file__).parent.parent / "knowledge" / "taxonomy.json")
CHUNKS = [Chunk(f"v{i}@0", f"v{i}", 0, 60, f"passage {i}") for i in range(5)]
DRILL = {"name": "Butterfly", "players_min": 6, "trains": ["receive.platform"], "equipment": ["equipment.net"]}


def reply_for(messages):
    ids = [line.split()[1] for line in messages[1]["content"].splitlines() if line.startswith("PASSAGE ")]
    return json.dumps({"passages": [{"id": i, "tags": ["receive.platform", "bad.id"], "drills": [DRILL]} for i in ids]})


def test_batch_prompt_and_parse():
    msgs = build_messages(CHUNKS[:2], "tax")
    assert "PASSAGE v0@0" in msgs[1]["content"] and "PASSAGE v1@0" in msgs[1]["content"]
    got = parse_batch(reply_for(msgs), CHUNKS[:2], TERMS)
    assert got["v0@0"]["tags"] == ["receive.platform"] and got["v0@0"]["rejected"] == ["bad.id"]
    assert got["v1@0"]["drills"][0]["name"] == "Butterfly"
    assert parse_batch('{"passages": [{"id": "v0@0", "tags": []}]}', CHUNKS[:2], TERMS) is None  # one missing


def test_extract_batches_writes_both_files_and_resumes(tmp_path):
    calls = []
    def chat(m):
        calls.append(m)
        return reply_for(m)
    ticks = iter(range(0, 1000, 10))
    stats = extract(CHUNKS, TERMS, tmp_path, chat, batch_size=2, clock=lambda: next(ticks))
    assert len(calls) == 3 and stats["passages"] == 5 and stats["drills"] == 5
    assert stats["seconds_per_passage"] == 2.0 and stats["remaining_passages"] == 0
    assert len(load_drills(tmp_path / "drills.jsonl")) == 5
    assert len((tmp_path / "tags.jsonl").read_text().splitlines()) == 5
    assert extract(CHUNKS, TERMS, tmp_path, lambda m: 1 / 0, batch_size=2)["skipped"] == 5


def test_bad_batch_is_retried_alone_and_unreadable_left_for_next_run(tmp_path):
    def chat(m):
        ids = [l.split()[1] for l in m[1]["content"].splitlines() if l.startswith("PASSAGE ")]
        if len(ids) > 1 or ids == ["v1@0"]:
            return "sorry, no json"
        return reply_for(m)
    stats = extract(CHUNKS[:2], TERMS, tmp_path, chat, batch_size=2)
    assert stats["retried_alone"] == 2 and stats["unreadable"] == 1 and stats["passages"] == 1
    assert extract(CHUNKS[:2], TERMS, tmp_path, reply_for, batch_size=2)["passages"] == 1  # v1 retried


def test_max_videos(tmp_path):
    stats = extract(CHUNKS, TERMS, tmp_path, reply_for, max_videos=2, batch_size=4)
    assert stats["passages"] == 2 and stats["remaining_passages"] == 3
