import json
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

from coach.config import load_config
from coach.doctor import FAIL, OK, check_model, report, run_checks

ROOT = Path(__file__).parent.parent


class Fake(BaseHTTPRequestHandler):
    def do_POST(self):
        self.rfile.read(int(self.headers["Content-Length"]))
        data = json.dumps({"choices": [{"message": {"content": "ok"}}]}).encode()
        self.send_response(200); self.send_header("Content-Type", "application/json"); self.end_headers()
        self.wfile.write(data)

    def log_message(self, *a):
        pass


def test_model_check_ok_and_fail():
    srv = HTTPServer(("127.0.0.1", 0), Fake)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    cfg = load_config(None)
    cfg["llm"]["base_url"] = f"http://127.0.0.1:{srv.server_port}/v1"
    assert check_model(cfg)[0] == OK
    srv.shutdown()
    cfg["llm"]["base_url"] = "http://127.0.0.1:9/v1"
    status, msg = check_model(cfg)
    assert status == FAIL and "mlx_lm.server" in msg


def test_checks_without_model(tmp_path, monkeypatch, capsys):
    monkeypatch.chdir(ROOT)
    cfg = load_config(None)
    cfg["paths"]["data_dir"] = str(tmp_path)
    cfg["paths"]["index_dir"] = str(tmp_path / "index")
    results = {name: status for name, status, _ in run_checks(cfg, tmp_path / "none.toml", model=False)}
    assert results["taxonomy"] == OK and results["persona"] == OK and results["segments"] == "warn"
    assert report(list((n, s, "") for n, s in results.items())) == 0


def test_sample_transcripts_parse():
    from coach.ingest import parse_file
    for p in (ROOT / "examples" / "transcripts").glob("*.vtt"):
        segs = parse_file(p)
        assert len(segs) >= 3 and "not from the AOVC videos" in segs[0].text
