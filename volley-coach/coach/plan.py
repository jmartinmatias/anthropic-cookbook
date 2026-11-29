"""Practice plans built only from drills in the library, checked against the team.

A plan is warm-up, focus blocks, a game-like block and a cool-down. Every drill links to
the video moment that shows it. Where the library has nothing suitable, the block says
so plainly instead of inventing a drill. check_plan enforces the ontology's fit rule.
"""
from __future__ import annotations

from dataclasses import dataclass, field

from .answer import fmt_time
from .ratings import POOR

DEFAULT_MINUTES = 12   # used when a video does not state a drill's length; flagged in the plan
MIN_BLOCK = 6


@dataclass
class Team:
    minutes: int
    players: int
    have: set[str] | None = None
    level: str | None = None
    age: str | None = None
    focus: list[str] = field(default_factory=list)


@dataclass
class Block:
    part: str
    minutes: int
    drill: dict | None
    notes: list[str] = field(default_factory=list)


def _len(d: dict) -> int:
    return d["minutes"] or DEFAULT_MINUTES


def _trains(d: dict, skill: str) -> bool:
    return any(t == skill or t.startswith(skill + ".") for t in d["trains"])


def _rank(d: dict) -> tuple:
    """Poorly rated drills last; then fewest unknowns, best rating (unrated counts as 3),
    most video moments."""
    r = d.get("rating")
    avg = r["avg"] if r else 3.0
    return (avg <= POOR, len(d["unknown"]), -avg, -len(d.get("moments", [1])), d["name"])


def build_plan(fitting: list[dict], team: Team) -> list[Block]:
    """fitting: drills that already passed find_drills for this team."""
    used: set[str] = set()
    blocks: list[Block] = []
    warm = max(8, min(15, round(team.minutes * 0.12)))
    cool = 5
    game = round(team.minutes * 0.25)
    focus_total = team.minutes - warm - cool - game

    def pick(cands: list[dict], budget: int) -> tuple[dict | None, int, list[str]]:
        for d in sorted(cands, key=_rank):
            if d["name"] in used or budget < MIN_BLOCK:
                continue
            notes = []
            mins = _len(d)
            if not d["minutes"]:
                notes.append(f"length not given in the video; {DEFAULT_MINUTES} min assumed")
            if mins > budget:
                notes.append(f"shortened from {mins} min")
                mins = budget
            used.add(d["name"])
            return d, mins, notes
        return None, 0, []

    def general(part: str, minutes: int, text: str) -> None:
        blocks.append(Block(part, minutes, None, [text + " (general advice, not from the videos)"]))

    d, m, notes = pick([x for x in fitting if x["format"] == "format.warm-up"], warm)
    if d:
        if m < warm:
            notes.append(f"extended by {warm - m} min to fill the block")
        blocks.append(Block("Warm-up", warm, d, notes))
    else:
        general("Warm-up", warm, "Dynamic warm-up, then partner passing and setting at short range")

    focus = team.focus or sorted({t.split(".")[0] for x in fitting for t in x["trains"]})[:2]
    shares = [focus_total // max(len(focus), 1)] * len(focus)
    if shares:
        shares[-1] += focus_total - sum(shares)
    for skill, per_skill in zip(focus, shares):
        budget = per_skill
        cands = [x for x in fitting if _trains(x, skill) and x["format"] not in
                 {"format.warm-up", "format.cool-down", "format.game-like"}]
        found = False
        while budget >= MIN_BLOCK:
            d, m, notes = pick(cands, budget)
            if not d:
                break
            blocks.append(Block(f"Focus: {skill}", m, d, notes))
            budget -= m
            found = True
        if not found:
            general(f"Focus: {skill}", per_skill,
                    f"No drill for {skill} in the library fits this team. Relax the player or equipment limits, "
                    "or add a drill for it with a coach")
        elif budget >= 1:
            blocks[-1].minutes += budget
            blocks[-1].notes.append(f"extended by {budget} min to fill the block")

    games = [x for x in fitting if x["format"] in {"format.game-like", "format.wash"}]
    games.sort(key=lambda x: (not any(_trains(x, s) for s in focus), _rank(x)))
    d, m, notes = pick(games, game)
    if d:
        if m < game:
            notes.append(f"extended by {game - m} min to fill the block")
        blocks.append(Block("Game-like", game, d, notes))
    else:
        general("Game-like", game, "6 v 6 or small-sided play that scores the focus skills")

    d, m, notes = pick([x for x in fitting if x["format"] == "format.cool-down"], cool)
    if d:
        blocks.append(Block("Cool-down", cool, d, notes))
    else:
        general("Cool-down", cool, "Easy movement and stretching; ask each player one thing that improved")
    return blocks


def check_plan(blocks: list[Block], team: Team) -> list[str]:
    """The fit rule: time, players, equipment, level, age. Returns the violations."""
    problems = []
    total = sum(b.minutes for b in blocks)
    if total > team.minutes:
        problems.append(f"plan is {total} min, court time is {team.minutes} min")
    for b in blocks:
        d = b.drill
        if not d:
            continue
        if d["players_min"] and d["players_min"] > team.players:
            problems.append(f"{d['name']} needs {d['players_min']} players")
        if team.have is not None and not set(d["equipment"]) <= team.have | {"equipment.balls"}:
            problems.append(f"{d['name']} needs equipment you do not have")
        if team.level and d["levels"] and team.level not in d["levels"]:
            problems.append(f"{d['name']} does not suit {team.level}")
        if team.age and d["ages"] and team.age not in d["ages"]:
            problems.append(f"{d['name']} does not suit {team.age}")
    return problems


def render(blocks: list[Block], team: Team, meta: dict[str, dict], link) -> str:
    who = ", ".join(x for x in [f"{team.players} players", team.level and team.level.split(".")[1],
                                team.age and team.age.split(".")[1].upper()] if x)
    lines = [f"# Practice plan: {team.minutes} min, {who}",
             f"Focus: {', '.join(team.focus) or 'chosen from the library'}", ""]
    clock = 0
    for b in blocks:
        hm = lambda m: f"{m // 60}:{m % 60:02d}"  # noqa: E731
        lines.append(f"## {hm(clock)} to {hm(clock + b.minutes)}  {b.part} ({b.minutes} min)")
        clock += b.minutes
        d = b.drill
        if d:
            m = meta.get(d["video_id"], {})
            lines.append(f"**{d['name']}**. {d['summary']}".rstrip())
            if d["cues"]:
                lines.append(f"- Cues: {'; '.join(d['cues'])}")
            if d["errors"]:
                lines.append(f"- Watch for: {'; '.join(d['errors'])}")
            lines.append(f"- Watch: {m.get('title') or d['video_id']} at {fmt_time(d['start'])} "
                         f"{link(m.get('url'), d['start']) or ''}".rstrip())
            if d["unknown"]:
                lines.append(f"- Check: the video does not say {', '.join(d['unknown'])}")
            if d.get("rating"):
                r = d["rating"]
                lines.append(f"- Your rating: {r['avg']} from {r['count']} session{'s' if r['count'] > 1 else ''}"
                             + (f". Last note: {r['last_note']}" if r["last_note"] else ""))
        lines += [f"- Note: {n}" for n in b.notes]
        lines.append("")
    if team.age in {"age.u10", "age.u12", "age.u14"}:
        lines.append("Jump load: keep total jumps per player under the limit you set for this age group.")
    rated = [b.drill["name"] for b in blocks if b.drill]
    if rated:
        lines += ["", "After practice, rate each drill from 1 to 5 so the next plan learns from it:"]
        lines += [f'python -m coach rate "{n}" 4 --note "what worked or not"' for n in rated]
    return "\n".join(lines).rstrip() + "\n"
