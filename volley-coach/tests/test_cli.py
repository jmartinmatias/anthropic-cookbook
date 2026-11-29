"""Runs every command through `python -m coach` against a stand-in model server."""
import json
import re
import subprocess
import sys
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

ROOT = Path(__file__).parent.parent
DRILL = {"name": "Butterfly passing", "summary": "Serve, pass to target, follow your ball.", "players_min": 6,
         "players_max": 12, "minutes": 15, "format": "format.small-group", "trains": ["receive.platform"],
         "equipment": ["equipment.net"], "levels": ["level.beginner"], "ages": [], "cues": ["feet first"], "errors": []}


def reply(body):
    system = body["messages"][0]["content"]
    user = body["messages"][-1]["content"]
    if '"passages"' in system:
        ids = re.findall(r"^PASSAGE (\S+)$", user, re.M)
        return json.dumps({"passages": [{"id": i, "tags": ["receive.platform"], "drills": [DRILL]} for i in ids]})
    if "You tag volleyball" in system:
        return '{"tags": ["receive.platform"]}'
    if "You extract volleyball drills" in system:
        return json.dumps({"drills": [DRILL]})
    if "Read a volleyball coach's request" in system:
        return '{"level": "level.beginner", "age": null, "focus": ["receive"], "have": ["equipment.net"]}'
    if "You study a volleyball coach" in system:
        ids = re.findall(r"^PASSAGE (\S+)$", user, re.M)
        return json.dumps({"principles": [{"text": "Feet before arms", "evidence": ids[:2]}],
                           "phrases": [{"text": "feet first, arms quiet", "evidence": ids[:1] + ["invented@0"]}],
                           "style": [{"text": "no evidence", "evidence": []}]})
    if system.startswith("Summarise what this coach teaches"):
        ids = re.findall(r"^PASSAGE (\S+)$", user, re.M)
        return f"Feet first, then the platform [{ids[0]}]. Invented [x@0]."
    if "Merge notes about one volleyball coach" in system:
        return user
    if "Reply with the word ok" in user:
        return "ok"
    return "Keep the platform still and let the ball rebound [1]."


class Fake(BaseHTTPRequestHandler):
    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        data = json.dumps({"choices": [{"message": {"content": reply(body)}}]}).encode()
        self.send_response(200); self.send_header("Content-Type", "application/json"); self.end_headers()
        self.wfile.write(data)

    def log_message(self, *a):
        pass


def test_every_command(tmp_path):
    srv = HTTPServer(("127.0.0.1", 0), Fake)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    cfg = tmp_path / "config.toml"
    cfg.write_text(f'[paths]\ndata_dir = "{tmp_path}/data"\nindex_dir = "{tmp_path}/data/index"\n'
                   f'video_meta = "examples/videos.csv"\n[search]\nuse_embeddings = false\n'
                   f'[llm]\nbase_url = "http://127.0.0.1:{srv.server_port}/v1"\n')

    def run(*args, ok=True):
        r = subprocess.run([sys.executable, "-m", "coach", "--config", str(cfg), *args],
                           cwd=ROOT, capture_output=True, text=True, timeout=60)
        assert (r.returncode == 0) == ok, (args, r.stdout, r.stderr)
        return r.stdout

    assert "Ready." in run("doctor")
    assert "segments" in run("ingest", "examples/transcripts")
    assert "indexed" in run("index")
    assert "platform" in run("search", "passers swing their arms").lower()
    out = json.loads(run("extract", "--batch", "2"))
    assert out["passages"] > 0 and out["unreadable"] == 0 and out["drills"] == out["passages"]
    assert json.loads(run("tag").split("\n->")[0])["skipped"] == out["passages"]      # resumes
    assert json.loads(run("drills").split("\n->")[0])["skipped"] == out["passages"]
    assert "passages ->" in run("tag-sample", "--n", "3")
    assert json.loads(run("tag-score"))["unmarked"] == 3
    assert "Butterfly passing" in run("find-drills", "--players", "10", "--have", "net")
    plan = run("plan", "--minutes", "60", "--players", "10", "--have", "net", "--focus", "receive")
    assert "# Practice plan: 60 min" in plan and 'coach rate "Butterfly passing"' in plan
    assert "Did you mean: Butterfly passing" in run("rate", "butterfly pass", "4", ok=False)
    assert "4.0 from 1 session" in run("rate", "butterfly passing", "4", "--note", "great reps")
    assert "Your rating: 4.0 from 1 session. Last note: great reps" in \
        run("plan", "--minutes", "60", "--players", "10", "--have", "net", "--focus", "receive")
    assert "Sources:" in run("ask", "What does the libero do in serve receive?")
    err = run("ask", "My passers keep swinging their arms")
    assert "Sources:" in err and "Drills that work on this:" in err and "Butterfly passing" in err
    assert "Your rating" in run("ask", "Plan a 60 minute practice for 10 players")
    assert "drills fit" in run("ask", "passing drills for 8 kids")
    assert '"questions": 3' in run("eval", "eval/questions.example.jsonl")
    assert "persona.draft.md" in run("persona", "--sample", "6", "--batch", "3")
    assert "topics summarised" in run("summarise")
    broad = run("ask", "What is the coach's philosophy on serve receive and passing?")
    assert "What the videos say about serve receive and passing" in broad and "Invented" in broad
    assert "[x@0]" not in broad and "[1] Sample:" in broad
    draft = (tmp_path / "data" / "persona.draft.md").read_text()
    assert "- Feet before arms. Seen in:" in draft and "feet first, arms quiet (1 passage)" in draft
    assert "Nothing with enough evidence" in draft  # the style item had no evidence
    srv.shutdown()
