"""Command line: python -m coach <command> ...  (run from the volley-coach folder)."""
from __future__ import annotations

import argparse
import json
from pathlib import Path

from .config import load_config


def _embedder(cfg: dict, enabled: bool = True):
    s = cfg["search"]
    if not (enabled and s["use_embeddings"]):
        return None
    from .index import Embedder
    return Embedder(s["embed_model"], s["query_prefix"], s["passage_prefix"])


def _load_index(cfg: dict):
    from .index import Index
    return Index.load(Path(cfg["paths"]["index_dir"]), _embedder(cfg))


def _context(cfg: dict):
    from .ingest import load_video_meta
    persona = Path(cfg["paths"]["persona"]).read_text(encoding="utf-8")
    return persona, load_video_meta(Path(cfg["paths"]["video_meta"]))


def _print_answer(out: dict) -> None:
    if "check" not in out:  # routed to a plan or drill search: links are in the text
        print(out["answer"])
        return
    print(out["answer"], "\n\nSources:")
    for s in out["sources"]:
        if s["n"] in out["check"]["cited"]:
            print(f"  [{s['n']}] {s['title']} {s['time']}  {s['link'] or ''}")
    if out["check"]["invalid"]:
        print(f"  WARNING: cites sources that do not exist: {out['check']['invalid']}")


def _responder(cfg: dict, data_dir: Path):
    """Answer one chat message: plans and drill searches are routed, the rest is searched."""
    from .answer import ask
    from .llm import chat
    from .router import route
    from .tagger import load_taxonomy
    persona, meta = _context(cfg)
    terms = load_taxonomy(Path(cfg["paths"]["taxonomy"]))
    cache = {}

    def respond(question: str, history: list[dict]) -> dict:
        def answer_fn(q):
            if "index" not in cache:
                cache["index"] = _load_index(cfg)
            return ask(q, cache["index"], cfg, persona, meta, history)
        return route(question, cfg, data_dir, terms, meta, lambda m: chat(m, cfg), answer_fn)
    return respond


def main() -> None:
    p = argparse.ArgumentParser(prog="coach")
    p.add_argument("--config", default="config.toml")
    sub = p.add_subparsers(dest="cmd", required=True)

    dc = sub.add_parser("doctor", help="check the setup and say how to fix problems")
    dc.add_argument("--no-model", action="store_true", help="skip the model server check")

    t = sub.add_parser("transcribe", help="transcribe videos with mlx-whisper")
    t.add_argument("videos", type=Path)
    t.add_argument("--out", type=Path, help="default: transcripts/ in the data folder")

    i = sub.add_parser("ingest", help="read transcripts into segments")
    i.add_argument("transcripts", type=Path)

    x = sub.add_parser("index", help="chunk segments and build the search index")
    x.add_argument("--exclude", type=Path, help="file of video_ids to leave out (held-out test)")
    x.add_argument("--no-embed", action="store_true", help="keyword search only")

    s = sub.add_parser("search", help="show the passages a question retrieves")
    s.add_argument("question")

    a = sub.add_parser("ask", help="ask the coach one question")
    a.add_argument("question")

    sub.add_parser("chat", help="talk to the coach")

    tg = sub.add_parser("tag", help="tag passages with taxonomy ids using the model")
    tg.add_argument("--videos", type=int, help="only the first N videos, e.g. 50 for the trial")
    ts = sub.add_parser("tag-sample", help="write a CSV of tagged passages to check by hand")
    ts.add_argument("--n", type=int, default=200)
    sc = sub.add_parser("tag-score", help="score the hand-checked CSV against the 90%% gate")
    sc.add_argument("csv", type=Path, nargs="?", help="default: tag_check.csv in the data folder")

    ex = sub.add_parser("extract", help="tags and drills in one pass, several passages per call (fastest)")
    ex.add_argument("--videos", type=int, help="only the first N videos")
    ex.add_argument("--batch", type=int, default=4, help="passages per model call")

    dr = sub.add_parser("drills", help="extract the drill library from the passages")
    dr.add_argument("--videos", type=int, help="only the first N videos")
    fd = sub.add_parser("find-drills", help="drills that fit your team")
    fd.add_argument("--players", type=int)
    fd.add_argument("--have", help="equipment you have, e.g. net,cones,targets (balls assumed)")
    fd.add_argument("--level", help="beginner, intermediate, advanced or elite")
    fd.add_argument("--age", help="u10, u12, u14, u16, u18, adult or masters")
    fd.add_argument("--skill", help="taxonomy id or branch, e.g. receive or serve.float")
    fd.add_argument("--limit", type=int, default=15)

    sm = sub.add_parser("summarise", help="one cited summary per skill and tactics topic, for broad questions")
    sm.add_argument("--per-topic", type=int, default=30, help="passages read per topic")

    pe = sub.add_parser("persona", help="draft the coach's persona from the videos, with evidence")
    pe.add_argument("--sample", type=int, default=120, help="passages to read, spread across videos")
    pe.add_argument("--batch", type=int, default=10)

    rt = sub.add_parser("rate", help="rate a drill after practice; plans favour what worked")
    rt.add_argument("drill", help="drill name as shown in the plan")
    rt.add_argument("score", type=int, choices=range(1, 6))
    rt.add_argument("--note", default="")

    pl = sub.add_parser("plan", help="build a practice plan from the drill library")
    pl.add_argument("--minutes", type=int, required=True)
    pl.add_argument("--players", type=int, required=True)
    pl.add_argument("--have", help="equipment you have, e.g. net,cones,targets (balls assumed)")
    pl.add_argument("--level")
    pl.add_argument("--age")
    pl.add_argument("--focus", help="one or two skills, e.g. receive,serve")

    e = sub.add_parser("eval", help="score a question set")
    e.add_argument("questions", type=Path)
    e.add_argument("--answers", action="store_true", help="also generate and check answers")
    e.add_argument("--out", type=Path, help="default: eval_results.jsonl in the data folder")

    args = p.parse_args()
    cfg = load_config(args.config)
    data_dir = Path(cfg["paths"]["data_dir"])
    segments_path = data_dir / "segments.jsonl"

    if args.cmd == "doctor":
        import sys
        from .doctor import report, run_checks
        sys.exit(report(run_checks(cfg, Path(args.config), model=not args.no_model)))

    elif args.cmd == "transcribe":
        from .ingest import transcribe_dir
        out = args.out or data_dir / "transcripts"
        n = transcribe_dir(args.videos, out, cfg["transcribe"]["model"])
        print(f"{n} new transcripts in {out}")

    elif args.cmd == "ingest":
        from .ingest import ingest_dir
        n = ingest_dir(args.transcripts, segments_path)
        print(f"{n} segments -> {segments_path}")

    elif args.cmd == "index":
        from .chunk import chunk_segments
        from .index import Index
        from .ingest import load_segments
        c = cfg["chunk"]
        chunks = chunk_segments(load_segments(segments_path), c["target_seconds"],
                                c["min_seconds"], c["max_seconds"])
        exclude = set(args.exclude.read_text().split()) if args.exclude else None
        index = Index.build(chunks, _embedder(cfg, not args.no_embed), exclude)
        index.save(Path(cfg["paths"]["index_dir"]))
        print(f"indexed {len(index.chunks)} passages"
              + (f" ({len(exclude)} videos held out)" if exclude else ""))

    elif args.cmd == "search":
        from .answer import fmt_time
        for c in _load_index(cfg).search(args.question, k=cfg["search"]["top_k"]):
            print(f"{c.video_id} {fmt_time(c.start)}  {c.text[:160]}")

    elif args.cmd == "ask":
        _print_answer(_responder(cfg, data_dir)(args.question, []))

    elif args.cmd == "chat":
        respond, history = _responder(cfg, data_dir), []
        while True:
            try:
                q = input("\nyou> ").strip()
            except (EOFError, KeyboardInterrupt):
                break
            if not q:
                continue
            out = respond(q, history[-6:])
            _print_answer(out)
            history += [{"role": "user", "content": q},
                        {"role": "assistant", "content": out["answer"]}]

    elif args.cmd == "extract":
        from .chunk import chunk_segments
        from .extract import extract
        from .ingest import load_segments
        from .llm import chat
        from .tagger import load_taxonomy
        c = cfg["chunk"]
        chunks = chunk_segments(load_segments(segments_path), c["target_seconds"],
                                c["min_seconds"], c["max_seconds"])
        stats = extract(chunks, load_taxonomy(Path(cfg["paths"]["taxonomy"])), data_dir,
                        lambda m: chat(m, cfg), args.videos, max(1, args.batch))
        print(json.dumps(stats, indent=2))

    elif args.cmd == "summarise":
        from .chunk import chunk_segments
        from .ingest import load_segments
        from .llm import chat
        from .summaries import build_summaries
        from .tagger import load_taxonomy
        c = cfg["chunk"]
        chunks = chunk_segments(load_segments(segments_path), c["target_seconds"],
                                c["min_seconds"], c["max_seconds"])
        summaries = build_summaries(chunks, data_dir / "tags.jsonl", load_taxonomy(Path(cfg["paths"]["taxonomy"])),
                                    lambda m: chat(m, cfg), args.per_topic)
        out = data_dir / "summaries.json"
        out.write_text(json.dumps(summaries, indent=2, ensure_ascii=False), encoding="utf-8")
        print(f"{len(summaries)} topics summarised -> {out}: {', '.join(s['name'] for s in summaries.values())}")

    elif args.cmd == "persona":
        from .chunk import chunk_segments
        from .ingest import load_segments, load_video_meta
        from .llm import chat
        from .persona import build_persona, render
        c = cfg["chunk"]
        chunks = chunk_segments(load_segments(segments_path), c["target_seconds"],
                                c["min_seconds"], c["max_seconds"])
        profile, picked = build_persona(chunks, lambda m: chat(m, cfg), args.sample, max(1, args.batch))
        out = data_dir / "persona.draft.md"
        out.write_text(render(profile, picked, load_video_meta(Path(cfg["paths"]["video_meta"]))), encoding="utf-8")
        print(f"{sum(len(v) for v in profile.values())} items from {len(picked)} passages -> {out}\n"
              "Review it, then copy what is right into persona.md.")

    elif args.cmd == "rate":
        import sys
        from .drills import load_drills
        from .ratings import add_rating, key, load_ratings, resolve_name
        lib = data_dir / "drills.jsonl"
        names = sorted({d["name"] for d in load_drills(lib)}) if lib.exists() else []
        name, close = resolve_name(args.drill, names)
        if not name:
            print(f'No drill called "{args.drill}" in the library.'
                  + (f" Did you mean: {'; '.join(close)}?" if close else ""))
            sys.exit(1)
        path = data_dir / "ratings.jsonl"
        add_rating(path, name, args.score, args.note)
        r = load_ratings(path)[key(name)]
        print(f"Saved. {name}: {r['avg']} from {r['count']} session(s).")

    elif args.cmd == "drills":
        from .chunk import chunk_segments
        from .drills import extract_drills
        from .ingest import load_segments
        from .llm import chat
        from .tagger import load_taxonomy
        c = cfg["chunk"]
        chunks = chunk_segments(load_segments(segments_path), c["target_seconds"],
                                c["min_seconds"], c["max_seconds"])
        stats = extract_drills(chunks, load_taxonomy(Path(cfg["paths"]["taxonomy"])),
                               data_dir / "drills.jsonl", lambda m: chat(m, cfg), args.videos)
        print(json.dumps(stats, indent=2), "\n->", data_dir / "drills.jsonl")

    elif args.cmd == "plan":
        import datetime
        import sys
        from .drills import find_drills, load_drills
        from .ingest import load_video_meta, video_link
        from .plan import Team, build_plan, check_plan, render
        pre = lambda v, p: None if not v else (v if v.startswith(p) else p + v.lower())  # noqa: E731
        have = None if args.have is None else {pre(x.strip(), "equipment.") for x in args.have.split(",") if x.strip()}
        team = Team(args.minutes, args.players, have, pre(args.level, "level."), pre(args.age, "age."),
                    [f.strip() for f in (args.focus or "").split(",") if f.strip()])
        fitting = find_drills(load_drills(data_dir / "drills.jsonl"), team.players, team.have,
                              team.level, team.age)
        from .ratings import apply_ratings, load_ratings
        blocks = build_plan(apply_ratings(fitting, load_ratings(data_dir / "ratings.jsonl")), team)
        text = render(blocks, team, load_video_meta(Path(cfg["paths"]["video_meta"])), video_link)
        out = data_dir / "plans" / f"plan-{datetime.datetime.now():%Y%m%d-%H%M}.md"
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(text, encoding="utf-8")
        print(text, f"\nsaved -> {out}")
        problems = check_plan(blocks, team)
        if problems:
            print("PLAN DOES NOT FIT:", *problems, sep="\n  ")
            sys.exit(1)

    elif args.cmd == "find-drills":
        from .answer import fmt_time
        from .drills import find_drills, load_drills
        from .ingest import load_video_meta, video_link
        pre = lambda v, p: None if not v else (v if v.startswith(p) else p + v.lower())  # noqa: E731
        have = None if args.have is None else {pre(x.strip(), "equipment.") for x in args.have.split(",") if x.strip()}
        found = find_drills(load_drills(data_dir / "drills.jsonl"), args.players, have,
                            pre(args.level, "level."), pre(args.age, "age."), args.skill)
        meta = load_video_meta(Path(cfg["paths"]["video_meta"]))
        print(f"{len(found)} drills fit")
        for d in found[:args.limit]:
            m = meta.get(d["video_id"], {})
            players = "?" if d["players_min"] is None else f"{d['players_min']}" + (f"-{d['players_max']}" if d["players_max"] else "+")
            print(f"\n{d['name']}  ({players} players, {d['minutes'] or '?'} min)")
            if d["summary"]:
                print(f"  {d['summary']}")
            if d["cues"]:
                print(f"  cues: {'; '.join(d['cues'])}")
            if d["unknown"]:
                print(f"  check: the video does not say {', '.join(d['unknown'])}")
            print(f"  watch: {m.get('title') or d['video_id']} {fmt_time(d['start'])}  {video_link(m.get('url'), d['start']) or ''}")
            if len(d["moments"]) > 1:
                print(f"  also shown at {len(d['moments']) - 1} more moments: "
                      + ", ".join(f"{v} {fmt_time(t)}" for v, t in d["moments"][1:4]))

    elif args.cmd in {"tag", "tag-sample"}:
        from .chunk import chunk_segments
        from .ingest import load_segments
        from .tagger import load_taxonomy, tag_chunks, write_sample
        c = cfg["chunk"]
        chunks = chunk_segments(load_segments(segments_path), c["target_seconds"],
                                c["min_seconds"], c["max_seconds"])
        terms = load_taxonomy(Path(cfg["paths"]["taxonomy"]))
        tags_path = data_dir / "tags.jsonl"
        if args.cmd == "tag":
            from .llm import chat
            stats = tag_chunks(chunks, terms, tags_path, lambda m: chat(m, cfg), args.videos)
            print(json.dumps(stats, indent=2), "\n->", tags_path)
        else:
            out = data_dir / "tag_check.csv"
            n = write_sample(tags_path, chunks, terms, out, args.n)
            print(f"{n} passages -> {out}. Mark all_correct with y or n; list wrong or missing ids.")

    elif args.cmd == "tag-score":
        from .tagger import score_sample
        print(json.dumps(score_sample(args.csv or data_dir / "tag_check.csv"), indent=2))

    elif args.cmd == "eval":
        from .answer import ask
        from .evaluate import load_questions, run
        index = _load_index(cfg)
        answer_fn = None
        if args.answers:
            persona, meta = _context(cfg)
            answer_fn = lambda q: ask(q, index, cfg, persona, meta)  # noqa: E731
        results, summary = run(load_questions(args.questions), index,
                               cfg["search"]["top_k"], answer_fn)
        out = args.out or data_dir / "eval_results.jsonl"
        out.parent.mkdir(parents=True, exist_ok=True)
        with out.open("w", encoding="utf-8") as f:
            for r in results:
                f.write(json.dumps(r, ensure_ascii=False) + "\n")
        print(json.dumps(summary, indent=2))


    else:
        p.error(f"no handler for command {args.cmd}")


if __name__ == "__main__":
    main()
