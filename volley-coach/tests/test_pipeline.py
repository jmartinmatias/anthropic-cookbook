from pathlib import Path

from coach.answer import build_messages, check_citations, fmt_time, source_info
from coach.chunk import chunk_segments
from coach.evaluate import run
from coach.index import BM25, Index, rrf, tokenize
from coach.ingest import Segment, ingest_dir, load_segments, parse_cues, parse_ts, video_link

VTT = """WEBVTT

00:00:01.000 --> 00:00:04.000
Today we work on <c>passing</c>.

00:00:04.000 --> 00:00:08.000
Today we work on passing.
Keep your platform still and angle it to the target.

00:00:08.000 --> 00:01:15.000
Don't swing your arms, move your feet to the ball.
"""

SRT = """1
00:00:00,500 --> 00:00:05,000
Toss the ball in front of your hitting shoulder.

2
00:01:05,000 --> 00:01:10,000
Contact with an open hand for a float serve.
"""


def test_parse_ts():
    assert parse_ts("01:02.5") == 62.5
    assert parse_ts("1:00:01,250") == 3601.25


def test_vtt_strips_tags_and_rolling_duplicates():
    segs = parse_cues(VTT, "passing-basics")
    assert [s.text for s in segs] == [
        "Today we work on passing.",
        "Keep your platform still and angle it to the target.",
        "Don't swing your arms, move your feet to the ball.",
    ]
    assert segs[1].start == 4.0


def test_ingest_and_chunk(tmp_path: Path):
    (tmp_path / "t").mkdir()
    (tmp_path / "t" / "passing-basics.vtt").write_text(VTT)
    (tmp_path / "t" / "serving-intro.srt").write_text(SRT)
    out = tmp_path / "segments.jsonl"
    assert ingest_dir(tmp_path / "t", out) == 5
    chunks = chunk_segments(load_segments(out), target=60, min_len=20, max_len=90)
    by_video = {c.video_id for c in chunks}
    assert by_video == {"passing-basics", "serving-intro"}
    assert all(c.text for c in chunks)


def test_chunk_merges_short_tail():
    segs = [Segment("v", 0, 61, "First long part."), Segment("v", 61, 65, "Short tail.")]
    chunks = chunk_segments(segs, target=60, min_len=20, max_len=90)
    assert len(chunks) == 1 and chunks[0].end == 65


def test_bm25_and_index_search():
    segs = parse_cues(VTT, "passing-basics") + parse_cues(SRT, "serving-intro")
    index = Index.build(chunk_segments(segs, target=5, min_len=1, max_len=10))
    top = index.search("how do I toss for a float serve", k=1)[0]
    assert top.video_id == "serving-intro"
    top = index.search("passer swings arms", k=1)[0]
    assert top.video_id == "passing-basics"
    assert BM25([tokenize("a b"), tokenize("c")]).top("zzz", 5) == []


def test_index_exclude_and_roundtrip(tmp_path: Path):
    segs = parse_cues(VTT, "passing-basics") + parse_cues(SRT, "serving-intro")
    chunks = chunk_segments(segs)
    index = Index.build(chunks, exclude_videos={"serving-intro"})
    assert {c.video_id for c in index.chunks} == {"passing-basics"}
    index.save(tmp_path / "idx")
    assert len(Index.load(tmp_path / "idx").chunks) == len(index.chunks)


def test_rrf_prefers_docs_ranked_well_in_both():
    assert rrf([[1, 2, 3], [2, 1, 3]])[0][0] in {1, 2}
    assert rrf([[1, 2], [2, 3]])[0][0] == 2


def test_citation_check():
    answer = ("Keep your platform still and angle it to the target [1]. "
              "Move your feet before the ball arrives so the arms never swing [2]. "
              "Rotate the shoulders toward the setter early in the rally always [7]. "
              "Many coaches also like wall passing for this kind of problem at home. "
              "How old are your players?")
    check = check_citations(answer, n_sources=2)
    assert check["cited"] == [1, 2, 7]
    assert check["invalid"] == [7]
    assert check["uncited_sentences"] == 1  # the wall-passing line


def test_sources_and_prompt():
    chunks = chunk_segments(parse_cues(VTT, "passing-basics"))
    meta = {"passing-basics": {"title": "Passing basics",
                               "url": "https://www.youtube.com/watch?v=abc"}}
    sources = source_info(chunks, meta)
    assert sources[0]["link"] == "https://www.youtube.com/watch?v=abc&t=1s"
    msgs = build_messages("How do I pass?", sources, "You are Coach.")
    assert msgs[0]["role"] == "system" and "[1] Passing basics" in msgs[-1]["content"]


def test_video_link_and_time():
    assert video_link("https://youtu.be/x", 75) == "https://youtu.be/x?t=75s"
    assert video_link("https://example.com/v.mp4", 75) == "https://example.com/v.mp4#t=75"
    assert video_link(None, 1) is None
    assert fmt_time(3725) == "1:02:05" and fmt_time(75) == "1:15"


def test_eval_summary():
    segs = parse_cues(VTT, "passing-basics") + parse_cues(SRT, "serving-intro")
    index = Index.build(chunk_segments(segs, target=5, min_len=1, max_len=10))
    questions = [
        {"id": "a", "question": "float serve toss", "source": "real", "type": "covered",
         "expected": [{"video_id": "serving-intro", "start": 0}]},
        {"id": "b", "question": "5-1 rotation with 7 players", "source": "written",
         "type": "novel"},
    ]
    results, summary = run(questions, index, k=3)
    assert results[0]["hit_rank"] == 1
    assert summary["hit@3"] == 1.0 and summary["real_share"] == 0.5 and summary["novel"] == 1
