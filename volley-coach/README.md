# Volley Coach: pilot

A virtual volleyball coach that answers from your video library and links every answer
to the exact moment in the video.

```
Mac mini (code, data, search)                 MacBook Pro M1 Max (model)
videos ─► transcribe ─► ingest ─► index        mlx_lm.server  (open 14B model, 4-bit)
                         question ─► search ─► prompt ──────────►  answer
                         answer + video links ◄──────────────────┘
```

## 1. MacBook Pro: start the model server

```bash
python3 -m venv ~/mlx && source ~/mlx/bin/activate
pip install mlx-lm
mlx_lm.server --model mlx-community/Qwen3-14B-4bit --host 0.0.0.0 --port 8080
```

Any MLX chat model works; check its license before a public launch. Find the Pro's
address with `scutil --get LocalHostName` (then use `<name>.local`) and keep it awake with
`caffeinate -dims` in another terminal.

## 2. Mac mini: set up the code

Needs Python 3.11 or newer (`brew install python@3.12`).

```bash
cd volley-coach
python3.12 -m venv .venv && source .venv/bin/activate
pip install -r requirements.txt
cp config.example.toml config.toml   # set [llm] base_url to the Pro's address
pytest -q                            # 11 tests, should all pass
```

## Check the setup, then try the demo

```bash
python -m coach doctor      # checks Python, files, data and the model server; says how to fix each problem
./examples/demo.sh          # runs the whole flow on 3 sample transcripts (not AOVC), in demo-data/
```

## 3. Load the videos

```bash
# a) Transcripts you already have (.vtt, .srt, Whisper .json or .txt), one file per video,
#    named <video_id>.<ext>:
python -m coach ingest path/to/transcripts

# b) Or transcribe the videos themselves (brew install ffmpeg first). Resumable:
python -m coach transcribe path/to/videos --out data/transcripts
python -m coach ingest data/transcripts

python -m coach index            # add --no-embed for keyword-only search
```

Optional `data/videos.csv` with columns `video_id,title,url,published` adds titles and
clickable timestamp links to the answers.

## 4. Use it

```bash
python -m coach search "passers swing their arms"   # check what it finds
python -m coach ask "How do I fix a passer who swings her arms?"
python -m coach chat
```

The coach's personality is `persona.md`. Edit it freely.

In `ask` and `chat` you can also just say what you need, in English or Spanish:
"Plan a 90 minute practice for 10 under-14 beginners, focus on passing" builds a plan,
"passing drills for 8 kids" searches the drill library, and anything else is answered
from the videos. If a plan request has no minutes or player count, the coach asks for it.
Questions about a problem ("my passers keep swinging their arms", "mis jugadoras siempre
fallan el saque") get the cited answer from the videos plus the drills whose listed errors
and cues match the problem.

## 5. Measure it (do this before changing anything)

Write questions in `eval/questions.jsonl` (format in `eval/questions.example.jsonl`):
- At least 70% should be **real** questions from players and coaches (`"source": "real"`).
- Mark each one `covered` (the videos answer it, with where) or `novel` (they don't).

```bash
# Hold out the newest 10% of videos so the test can't be passed by finding a repeat:
python -m coach index --exclude eval/holdout_videos.txt
python -m coach eval eval/questions.jsonl --answers
```

It reports:
- `hit@6`: for covered questions, how often search finds the right video moment.
- `answers_with_invalid_citations`: how many answers cite a source that doesn't exist.
- `uncited_sentence_share`: the share of answer sentences that cite no source.

Rebuild the full index afterwards with `python -m coach index`.

Pilot targets:
- `hit@6` ≥ 0.9
- zero invalid citations
- an experienced coach rates the answers "I'd say that"

## Fastest: tags and drills in one pass

```bash
python -m coach extract --videos 50 --batch 4
```

Does what `tag` and `drills` do in one model call per 4 passages, writing the same files.
It prints seconds per passage and the projected hours for everything left, so the 50-video
trial tells you how long all videos will take. Passages the model answers badly are retried
alone; any still unreadable are left for the next run.

## 6. Tag passages with the taxonomy (the knowledge map's next step)

```bash
python -m coach tag --videos 50      # MacBook Pro model tags the first 50 videos; resumable
python -m coach tag-sample --n 200   # writes data/tag_check.csv
# open the CSV, mark all_correct y or n, list wrong_tags and missing_tags as ids
python -m coach tag-score            # passages all correct; the gate is 90%
```

Tags only use ids from `knowledge/taxonomy.json`; anything else the model invents is
dropped and counted. If the gate fails, fix the taxonomy or the prompt in `coach/tagger.py`
before tagging all videos.

## 7. Drill library: find drills that fit your team

```bash
python -m coach drills --videos 50   # MacBook Pro model extracts drills; resumable
python -m coach find-drills --players 10 --have net,cones,targets --level beginner --age u14 --skill receive
```

Each drill keeps the video moment that shows it. Ids outside the taxonomy are dropped,
numbers the video does not state stay empty (shown as "check"), and the same drill found in
several places is listed once with all its moments. This library is what practice plans
will be built from.

## 8. Practice plans

```bash
python -m coach plan --minutes 90 --players 10 --have net,cones,targets --level beginner --age u14 --focus receive,serve
```

Builds warm-up, focus blocks, a game-like block and a cool-down from the drill library only,
fills the court time exactly, and links each drill to its video moment. Where the library has
no suitable drill, the block says so and is marked "general advice, not from the videos".
The plan is checked against the team (time, players, equipment, level, age) and the command
fails if it does not fit. Plans are saved in `data/plans/`.

## 9. Rate drills after practice

```bash
python -m coach rate "Butterfly passing" 4 --note "good reps, too long for U12"
```

Each plan ends with these commands for its drills. Ratings stay on your Mac
(`data/ratings.jsonl`); the next plans put well-rated drills first, drills averaging 2 or
less last, and show your rating and last note next to each drill.

## Topic summaries for broad questions

```bash
python -m coach summarise
```

After `extract`, writes one cited summary per skill and tactics topic (serve, setting, 5-1
and so on) from the passages tagged with it, spread across videos. Citations the model
invents are removed, and a topic with no valid citation is skipped. Broad questions in
`ask` and `chat` ("What is the coach's philosophy on serving?", "¿Cuál es su enfoque en
defensa?") then get the matching summary with numbered video sources.

## 10. Draft the coach's persona from the videos

```bash
python -m coach persona --sample 120
```

Reads 120 passages spread across the videos and drafts the coach's principles, the phrases
and cues they repeat, and how they teach. Every line cites the passages it came from;
lines the model cannot back with a real passage are dropped. The draft goes to
`data/persona.draft.md`: review it with someone who knows the coach, then copy what is right
into `persona.md`. If the coach is a real person, get their consent before the coach speaks
as them.

## Before going public ("user: anyone")

- **Rights:** you need permission from the owner of the AOVC videos to build a public product on
  them.
- **Safety:** the persona already sends injury and pain questions to professionals. For
  youth players, add review by a qualified coach before launch.
- **Hosting:** a MacBook serves a handful of people at once. For public traffic, plan
  hosting after the pilot.

## Next steps in the pilot

1. Week 1: real question set, held-out split. If any videos are interviews, check that
   each quote is credited to the right speaker.
2. Week 2: tag each passage (skill, level, players, equipment) to build a drill library.
3. Week 3: practice-plan generator built from the drill library.
4. Week 4: fine-tune the search embeddings on volleyball terms, on the MacBook Pro.
