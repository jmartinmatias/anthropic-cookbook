import json
from pathlib import Path

from coach.chunk import Chunk
from coach.drills import extract_drills, find_drills, load_drills, parse_drills, validate
from coach.tagger import load_taxonomy

TERMS = load_taxonomy(Path(__file__).parent.parent / "knowledge" / "taxonomy.json")
GOOD = {"name": "Butterfly passing", "summary": "Serve, pass to target, follow your ball.",
        "players_min": 6, "players_max": 12, "minutes": 15, "format": "format.small-group",
        "trains": ["receive.platform", "serve.float", "equipment.net"],
        "equipment": ["equipment.net", "equipment.targets", "receive.platform"],
        "levels": ["level.beginner", "level.intermediate"], "ages": ["age.u14"],
        "cues": ["angle the platform"], "errors": ["swinging arms"]}


def test_validate_keeps_ids_in_the_right_facet():
    d = validate(GOOD, TERMS)
    assert d["trains"] == ["receive.platform", "serve.float"]
    assert d["equipment"] == ["equipment.net", "equipment.targets"]
    assert validate({"name": " "}, TERMS) is None
    odd = validate({"name": "x", "players_min": 9, "players_max": 4, "minutes": 999, "format": "level.elite"}, TERMS)
    assert (odd["players_min"], odd["players_max"], odd["minutes"], odd["format"]) == (4, 9, None, None)


def test_parse_drills():
    assert parse_drills("junk", TERMS) is None
    assert parse_drills('{"drills": []}', TERMS) == []
    assert parse_drills(json.dumps({"drills": [GOOD, {"name": ""}, "x"]}), TERMS)[0]["name"] == "Butterfly passing"


def test_extract_and_find(tmp_path):
    chunks = [Chunk("a@0", "a", 0, 60, "butterfly drill"), Chunk("b@30", "b", 30, 90, "talk only")]
    replies = iter([json.dumps({"drills": [GOOD]}), '{"drills": []}'])
    out = tmp_path / "drills.jsonl"
    assert extract_drills(chunks, TERMS, out, lambda m: next(replies)) == \
        {"passages": 2, "skipped": 0, "drills": 1, "unparseable": 0}
    assert extract_drills(chunks, TERMS, out, lambda m: 1 / 0)["skipped"] == 2  # resumes, no calls
    drills = load_drills(out)
    assert drills[0]["id"] == "a@0#0" and drills[0]["start"] == 0
    have = {"equipment.net", "equipment.targets"}
    assert len(find_drills(drills, players=10, have=have, level="level.beginner", age="age.u14", skill="receive")) == 1
    assert find_drills(drills, players=4) == []                       # needs 6
    assert find_drills(drills, have={"equipment.net"}) == []           # no targets
    assert find_drills(drills, level="level.elite") == []
    assert find_drills(drills, skill="attack") == []
    unknown = find_drills([{**drills[0], "players_min": None, "ages": []}], players=10, age="age.u12")
    assert unknown[0]["unknown"] == ["players", "age"]


def test_same_drill_in_several_places_is_merged():
    base = validate(GOOD, TERMS)
    rows = [{**base, "id": f"{v}@{t}#0", "chunk_id": f"{v}@{t}", "video_id": v, "start": t}
            for v, t in (("b", 60), ("a", 120), ("a", 0))]
    rows.append({**rows[0], "name": "Wall passing", "video_id": "c"})
    found = find_drills(rows)
    assert [d["name"] for d in found] == ["Butterfly passing", "Wall passing"]
    assert found[0]["moments"] == [("a", 0), ("a", 120), ("b", 60)]
