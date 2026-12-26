"""Check notes against the cached source text.

    python3 research/harvest/check_notes.py [note.md ...]

Fails a note when a section is missing, a quote is not in the source, a number in
the Results table is not in the source, or a passage is copied instead of written.
"""
import pathlib, re, sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
KEYS = "title authors publisher date url kind theme source read".split()
SECTIONS = ["Abstract", "Problem", "What they did", "Results", "Limits", "Use it", "Quotes", "Related"]
COPY = 16  # words in a row


def norm(t):
    for a, b in {"\u2019": "'", "\u2018": "'", "\u201c": '"', "\u201d": '"', "\u2212": "-", "\u2013": "-", "\u2014": "-", "\u00a0": " ", "\u2011": "-"}.items():
        t = t.replace(a, b)
    return re.sub(r"\s+", " ", re.sub(r"[*`_\\|]", "", t)).lower()


def words(t):
    return re.findall(r"[a-z0-9]+", norm(t))


def check(path):
    text, bad = path.read_text(), []
    m = re.match(r"---\n(.*?)\n---\n", text, re.S)
    if not m:
        return ["no front matter"]
    meta = dict(re.findall(r"^(\w+): *(.*)$", m[1], re.M))
    bad += [f"front matter lacks {k}" for k in KEYS if not meta.get(k)]
    if not re.fullmatch(r"\d{4}-\d\d(-\d\d)?|undated", meta.get("date", "")):
        bad.append(f"date is {meta.get('date')!r}")
    body = text[m.end():]
    parts = dict(re.findall(r"^## ([^\n]+)\n(.*?)(?=^## |\Z)", body, re.M | re.S))
    bad += [f"no section {s}" for s in SECTIONS if not parts.get(s, "").strip()]
    src = ROOT / ".cache" / (meta.get("source", "") + ".txt")
    if not src.exists():
        return bad + [f"no cached source {src.name}: run harvest.py fetch"]
    raw = norm(src.read_text())
    flat = " ".join(words(raw))
    quotes = [q.strip().strip('"\u201c\u201d') for q in re.findall(r"^> *(.+)$", parts.get("Quotes", ""), re.M)]
    if len(quotes) > 3:
        bad.append(f"{len(quotes)} quotes, 3 allowed")
    for q in quotes:
        if len(q.split()) > 25:
            bad.append(f"quote over 25 words: {q[:50]}")
        if " ".join(words(q)) not in flat:
            bad.append(f"quote not in source: {q[:70]}")
    digits = raw.replace(",", "")
    for row in parts.get("Results", "").splitlines():
        if row.startswith("|") and not re.match(r"\|[\s:|-]+$", row):
            for n in re.findall(r"\d+(?:\.\d+)?", norm(row).replace(",", "")):
                if not re.search(rf"(?<![\d.]){re.escape(n)}(?!\d|\.\d)", digits):
                    bad.append(f"number {n} not in source: {row[:70]}")
    own = words(re.sub(r"^>.*$", "", body, flags=re.M))
    i = 0
    while i + COPY <= len(own):
        s = " ".join(own[i:i + COPY])
        if s in flat:
            bad.append(f"copied passage: {s[:90]}")
            i += COPY
        else:
            i += 1
    return bad


if __name__ == "__main__":
    files = [pathlib.Path(a) for a in sys.argv[1:]] or sorted((ROOT / "notes").rglob("*.md"))
    failed = 0
    for f in files:
        bad = check(f)
        failed += bool(bad)
        for b in bad:
            print(f"{f.name}: {b}")
    print(f"{len(files) - failed} of {len(files)} notes pass")
    sys.exit(bool(failed))
