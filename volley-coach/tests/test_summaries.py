import json
from pathlib import Path

from coach.chunk import Chunk
from coach.summaries import branches, build_summaries, in_branch, pick_topic, render_summary, summarise_branch
from coach.tagger import load_taxonomy

TERMS = load_taxonomy(Path(__file__).parent.parent / "knowledge" / "taxonomy.json")
CHUNKS = [Chunk(f"v{i}@{t}", f"v{i}", t, t + 60, "serve text") for i in range(3) for t in (0, 60)]


def test_branches_and_membership_follow_the_tree():
    b = branches(TERMS)
    assert "serve" in b and "tactics.offence" in b and "serve.float" not in b and "tactics.5-1" not in b
    assert in_branch("tactics.5-1", "tactics.offence", TERMS) and in_branch("serve.float", "serve", TERMS)
    assert not in_branch("receive.platform", "serve", TERMS)


def test_summary_drops_invented_citations():
    reply = "Toss low [v0@0]. Firm hand [v9@0]. Stop the arm [v1@60] [v0@0]."
    s = summarise_branch("serve", "Serve", CHUNKS[:4], lambda m: reply)
    assert s["citations"] == ["v0@0", "v1@60"] and "[v9@0]" not in s["summary"]
    assert summarise_branch("serve", "Serve", CHUNKS[:3], lambda m: "No citations at all.") is None


def test_build_pick_and_render(tmp_path):
    tags = tmp_path / "tags.jsonl"
    tags.write_text("".join(json.dumps({"chunk_id": c.id, "tags": ["serve.float"]}) + "\n" for c in CHUNKS))
    def chat(m):
        ids = [l.split()[1] for l in m[1]["content"].splitlines() if l.startswith("PASSAGE ")]
        return f"Toss low and in front [{ids[0]}]. Stop the arm after contact [{ids[1]}]."
    s = build_summaries(CHUNKS, tags, TERMS, chat)
    assert list(s) == ["serve"] and s["serve"]["passages"] == 6
    assert pick_topic("How does the coach think about serving?", s, TERMS) == "serve"
    assert pick_topic("What is the weather like?", s, TERMS) is None
    text = render_summary(s["serve"], {c.id: c for c in CHUNKS}, {"v0": {"title": "Serving A"}}, lambda u, t: None)
    assert "Toss low and in front [1]. Stop the arm after contact [2]." in text and "[1] Serving A 0:00" in text
