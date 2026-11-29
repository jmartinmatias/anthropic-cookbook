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
    t.add_argument("--out", type=Path, default=Path("data/transcripts"))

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
    sc.add_argument("csv", type=Path, nargs="?", default=Path("data/tag_check.csv"))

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
    e.add_argument("--out", type=Path, default=Path("data/eval_results.jsonl"))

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
        n = transcribe_dir(args.videos, args.out, cfg["transcribe"]["model"])
        print(f"{n} new transcripts in {args.out}")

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
        args.out.parent.mkdir(parents=True, exist_ok=True)
        with args.out.open("w", encoding="utf-8") as f:
            for r in results:
                f.write(json.dumps(r, ensure_ascii=False) + "\n")
        print(json.dumps(summary, indent=2))


if __name__ == "__main__":
    main()
