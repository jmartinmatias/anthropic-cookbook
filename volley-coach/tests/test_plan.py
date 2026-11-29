from coach.plan import Block, Team, build_plan, check_plan, render


def drill(name, trains, minutes=10, fmt=None, pmin=4, equipment=(), levels=(), ages=(), unknown=()):
    return {"name": name, "summary": f"{name} summary", "players_min": pmin, "players_max": None,
            "minutes": minutes, "format": fmt, "trains": list(trains), "equipment": list(equipment),
            "levels": list(levels), "ages": list(ages), "cues": ["cue"], "errors": [],
            "video_id": "v", "start": 30.0, "unknown": list(unknown), "moments": [("v", 30.0)]}


LIB = [drill("Dynamic warm-up", [], 10, "format.warm-up"),
       drill("Butterfly", ["receive.platform"], 15),
       drill("Seam drill", ["receive.seams"], None),
       drill("Float serving to zones", ["serve.float"], 20),
       drill("Queen of the court", ["attack.shots", "receive.platform"], 20, "format.game-like"),
       drill("Stretch", [], 5, "format.cool-down")]


def test_plan_fills_the_time_and_fits():
    team = Team(90, 10, None, None, None, ["receive", "serve"])
    blocks = build_plan(LIB, team)
    assert sum(b.minutes for b in blocks) == 90
    assert [b.part for b in blocks][0] == "Warm-up" and blocks[-1].part == "Cool-down"
    names = [b.drill["name"] for b in blocks if b.drill]
    assert len(names) == len(set(names))                     # no drill twice
    assert "Queen of the court" in names
    assert check_plan(blocks, team) == []
    seam = next(b for b in blocks if b.drill and b.drill["name"] == "Seam drill")
    assert any("assumed" in n for n in seam.notes)


def test_missing_drills_are_said_plainly():
    team = Team(60, 6, None, None, None, ["block"])
    blocks = build_plan(LIB, team)
    focus = [b for b in blocks if b.part == "Focus: block"]
    assert focus and focus[0].drill is None and "not from the videos" in focus[0].notes[0]
    assert sum(b.minutes for b in blocks) == 60


def test_check_plan_catches_violations():
    team = Team(30, 4, {"equipment.net"}, "level.beginner", "age.u12")
    bad = drill("Box jumps", ["attack.approach"], 40, pmin=8, equipment=["equipment.box"],
                levels=["level.elite"], ages=["age.adult"])
    problems = check_plan([Block("Focus", 40, bad)], team)
    assert len(problems) == 5


def test_render_has_times_links_and_jump_note():
    team = Team(90, 10, None, "level.beginner", "age.u14", ["receive"])
    text = render(build_plan(LIB, team), team, {"v": {"title": "Passing", "url": "https://youtu.be/x"}},
                  lambda u, s: f"{u}?t={int(s)}s")
    assert "## 0:00 to 0:11  Warm-up" in text and "https://youtu.be/x?t=30s" in text
    assert "Jump load" in text and text.count("## ") >= 4
