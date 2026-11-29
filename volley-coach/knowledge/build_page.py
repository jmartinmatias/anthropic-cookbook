"""Build the knowledge map page from the three JSON files.

    python knowledge/build_page.py                 # writes knowledge/knowledge-map.html (opens locally)
    python knowledge/build_page.py --fragment OUT  # also writes the page body only, for publishing
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path

HERE = Path(__file__).parent
SKELETON = """<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<style>:root{{color-scheme:light;padding-top:env(safe-area-inset-top);padding-bottom:env(safe-area-inset-bottom)}}
body{{margin:0;font-size:14px;font-family:system-ui,sans-serif}}img{{max-width:100%}}[hidden]{{display:none!important}}</style>
</head><body>
{body}
</body></html>
"""


def build() -> str:
    data = {name: json.loads((HERE / f"{name}.json").read_text(encoding="utf-8"))
            for name in ("taxonomy", "ontology", "graphrag")}
    payload = json.dumps(data, ensure_ascii=False).replace("</", "<\\/")
    template = (HERE / "page.template.html").read_text(encoding="utf-8")
    return template.replace("/*__DATA__*/null", payload)


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("--fragment", type=Path)
    args = p.parse_args()
    body = build()
    (HERE / "knowledge-map.html").write_text(SKELETON.format(body=body), encoding="utf-8")
    if args.fragment:
        args.fragment.write_text(body, encoding="utf-8")
    print("wrote", HERE / "knowledge-map.html")


if __name__ == "__main__":
    main()
