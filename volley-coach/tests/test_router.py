import json
from pathlib import Path

from coach.router import intent, numbers, route, team_details
from coach.tagger import load_taxonomy

TERMS = load_taxonomy(Path(__file__).parent.parent / "knowledge" / "taxonomy.json")
DETAILS = json.dumps({"level": "level.beginner", "age": "age.u14", "focus": ["receive", "made.up"],
                      "have": ["equipment.net", "equipment.targets", "level.elite"]})
DRILL = {"name": "Butterfly passing", "summary": "Serve, pass, follow.", "players_min": 6, "players_max": 12,
         "minutes": 15, "format": None, "trains": ["receive.platform"], "equipment": ["equipment.net"],
         "levels": ["level.beginner"], "ages": [], "cues": ["feet first"], "errors": []}


def test_intent_english_and_spanish():
    assert intent("Plan a 90 minute practice for 10 players") == "plan"
    assert intent("Hazme un entrenamiento de 90 minutos para 12 jugadoras") == "plan"
    assert intent("practice plan please") == "plan"
    assert intent("Any passing drills for 6 kids?") == "drills"
    assert intent("ejercicios de saque") == "drills"
    assert intent("Why do my passers shank float serves?") == "error"
    assert intent("What does the libero do in serve receive?") == "question"


def test_numbers():
    assert numbers("90 minute practice for 10 players") == {"minutes": 90, "players": 10}
    assert numbers("1.5 hours with 12 girls") == {"minutes": 90, "players": 12}
    assert numbers("sesión de 2 horas, 14 jugadoras") == {"minutes": 120, "players": 14}
    assert numbers("help") == {}


def test_team_details_keeps_only_valid_ids():
    d = team_details("x", TERMS, lambda m: DETAILS)
    assert d == {"level": "level.beginner", "age": "age.u14", "focus": ["receive"],
                 "have": ["equipment.net", "equipment.targets"]}
    assert team_details("x", TERMS, lambda m: "nonsense")["focus"] == []


def test_route(tmp_path):
    (tmp_path / "drills.jsonl").write_text(json.dumps({"chunk_id": "v@0", "video_id": "v", "start": 0,
                                                       "drills": [DRILL]}) + "\n")
    chat = lambda m: DETAILS
    asked = []
    answer = lambda q: asked.append(q) or {"answer": "searched", "sources": [], "check": {}}
    r = route("What is a 5-1 rotation?", {}, tmp_path, TERMS, {}, chat, answer)
    assert r["kind"] == "question" and asked
    r = route("Plan a practice for 10 players", {}, tmp_path, TERMS, {}, chat, answer)
    assert r["answer"] == "To build the plan I need how many minutes of court time."
    r = route("Plan a 60 minute practice for 10 players", {}, tmp_path, TERMS, {}, chat, answer)
    assert "# Practice plan: 60 min, 10 players, beginner, U14" in r["answer"] and "Butterfly passing" in r["answer"]
    assert "does not fit" not in r["answer"]
    r = route("passing drills for 8 kids", {}, tmp_path, TERMS, {}, chat, answer)
    assert r["kind"] == "drills" and "Butterfly passing" in r["answer"]
    r = route("passing drills for 4 kids", {}, tmp_path, TERMS, {}, chat, answer)
    assert r["answer"].startswith("No drill")


def test_error_intent_and_drills(tmp_path):
    from coach.router import drills_for_error
    assert intent("My passers keep swinging their arms") == "error"
    assert intent("Mis jugadoras siempre fallan el saque") == "error"
    assert intent("What is a 5-1 rotation?") == "question"
    swing = {**DRILL, "name": "Quiet arms", "errors": ["swinging the arms at the ball"], "cues": ["arms quiet"]}
    toss = {**DRILL, "name": "Toss ladder", "errors": ["toss too high"], "cues": ["low toss"]}
    rows = [{**d, "video_id": "v", "start": 0, "chunk_id": "v@0", "id": "v@0#0"} for d in (swing, toss)]
    got = drills_for_error("my passers keep swinging their arms", rows)
    assert [d["name"] for d in got][0] == "Quiet arms"
    assert drills_for_error("anything", [{**rows[0], "errors": [], "cues": []}]) == []
    (tmp_path / "drills.jsonl").write_text(json.dumps({"chunk_id": "v@0", "video_id": "v", "start": 0,
                                                       "drills": [swing, toss]}) + "\n")
    answer = lambda q: {"answer": "Keep the platform still [1].", "sources": [], "check": {}}
    r = route("My passers keep swinging their arms", {}, tmp_path, TERMS, {}, lambda m: DETAILS, answer)
    assert r["kind"] == "error" and r["answer"].startswith("Keep the platform still [1].")
    assert "Drills that work on this:" in r["answer"] and "Quiet arms. Cues: arms quiet." in r["answer"]


def test_error_matching_handles_word_endings():
    from coach.router import drills_for_error
    d = {**DRILL, "name": "Platform hold", "errors": ["swing the arm"], "cues": ["pass with a still platform"],
         "video_id": "v", "start": 0, "chunk_id": "v@0", "id": "v@0#0"}
    for q in ("passers swinging arms", "my passes go everywhere", "she swings"):
        assert drills_for_error(q, [d]), q
