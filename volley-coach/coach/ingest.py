"""Turn transcripts (.vtt, .srt, Whisper .json, .txt) into timestamped segments."""
from __future__ import annotations

import csv
import json
import re
from dataclasses import asdict, dataclass
from pathlib import Path

TAG_RE = re.compile(r"<[^>]+>")
TIME_RE = re.compile(r"([\d:.,]+)\s*-->\s*([\d:.,]+)")
MEDIA_EXT = {".mp4", ".m4a", ".mp3", ".wav", ".webm", ".mkv", ".mov"}


@dataclass
class Segment:
    video_id: str
    start: float
    end: float
    text: str


def parse_ts(s: str) -> float:
    parts = s.strip().replace(",", ".").split(":")
    seconds = float(parts[-1])
    if len(parts) >= 2:
        seconds += int(parts[-2]) * 60
    if len(parts) >= 3:
        seconds += int(parts[-3]) * 3600
    return seconds


def _clean(line: str) -> str:
    return re.sub(r"\s+", " ", TAG_RE.sub("", line)).strip()


def parse_cues(text: str, video_id: str) -> list[Segment]:
    """Parse VTT or SRT cue blocks. Drops lines repeated from the previous cue,
    which YouTube auto-captions do on every cue."""
    segments: list[Segment] = []
    prev_lines: set[str] = set()
    for block in re.split(r"\n\s*\n", text.replace("\r\n", "\n")):
        lines = block.strip().split("\n")
        for i, line in enumerate(lines):
            m = TIME_RE.search(line)
            if not m:
                continue
            cue_lines = [_clean(l) for l in lines[i + 1:]]
            cue_lines = [l for l in cue_lines if l and l not in prev_lines]
            prev_lines = {_clean(l) for l in lines[i + 1:]}
            if cue_lines:
                segments.append(Segment(video_id, parse_ts(m.group(1)),
                                        parse_ts(m.group(2)), " ".join(cue_lines)))
            break
    return segments


def parse_file(path: Path) -> list[Segment]:
    video_id = path.stem
    raw = path.read_text(encoding="utf-8", errors="replace")
    suffix = path.suffix.lower()
    if suffix in {".vtt", ".srt"}:
        return parse_cues(raw, video_id)
    if suffix == ".json":
        data = json.loads(raw)
        return [Segment(video_id, float(s["start"]), float(s["end"]), s["text"].strip())
                for s in data.get("segments", []) if s.get("text", "").strip()]
    if suffix == ".txt":  # no timestamps: one segment per paragraph, all at 0
        return [Segment(video_id, 0.0, 0.0, p.strip())
                for p in raw.split("\n\n") if p.strip()]
    return []


def ingest_dir(transcripts: Path, out_path: Path) -> int:
    count = 0
    out_path.parent.mkdir(parents=True, exist_ok=True)
    with out_path.open("w", encoding="utf-8") as out:
        for path in sorted(transcripts.rglob("*")):
            if path.is_file():
                for seg in parse_file(path):
                    out.write(json.dumps(asdict(seg), ensure_ascii=False) + "\n")
                    count += 1
    return count


def load_segments(path: Path) -> list[Segment]:
    with path.open(encoding="utf-8") as f:
        return [Segment(**json.loads(line)) for line in f if line.strip()]


def load_video_meta(path: Path) -> dict[str, dict]:
    """Optional CSV with columns: video_id,title,url,published."""
    if not path.exists():
        return {}
    with path.open(encoding="utf-8") as f:
        return {row["video_id"]: row for row in csv.DictReader(f)}


def video_link(url: str | None, start: float) -> str | None:
    if not url:
        return None
    if "youtube.com" in url or "youtu.be" in url:
        sep = "&" if "?" in url else "?"
        return f"{url}{sep}t={int(start)}s"
    return f"{url}#t={int(start)}"


def transcribe_dir(videos: Path, out_dir: Path, model: str) -> int:
    """Transcribe media files with mlx-whisper (Apple Silicon only). Resumable:
    files that already have a .json transcript are skipped."""
    import mlx_whisper  # imported here so the rest works without it

    out_dir.mkdir(parents=True, exist_ok=True)
    done = 0
    for path in sorted(videos.rglob("*")):
        if path.suffix.lower() not in MEDIA_EXT:
            continue
        target = out_dir / f"{path.stem}.json"
        if target.exists():
            continue
        result = mlx_whisper.transcribe(str(path), path_or_hf_repo=model)
        segments = [{"start": s["start"], "end": s["end"], "text": s["text"]}
                    for s in result.get("segments", [])]
        target.write_text(json.dumps({"segments": segments}, ensure_ascii=False))
        done += 1
        print(f"transcribed {path.name}")
    return done
