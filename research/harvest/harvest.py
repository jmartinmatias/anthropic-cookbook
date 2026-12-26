"""Harvest publications into the research library.

    python3 research/harvest/harvest.py new            list what is not in the library yet, into INBOX.md
    python3 research/harvest/harvest.py fetch URL      save the readable text of one page in .cache/
    python3 research/harvest/harvest.py fetch NAME     save all pages of one entry in bundles.json
    python3 research/harvest/harvest.py fetch --notes  save the text behind every note again
    python3 research/harvest/harvest.py index          rebuild the tables in README.md

Standard library and curl only. Cached text stays out of the repository.
"""
import concurrent.futures as cf
import datetime as dt
import email.utils
import hashlib
import html
import io
import json
import pathlib
import re
import subprocess
import sys
import tarfile
import urllib.parse
from html.parser import HTMLParser

ROOT = pathlib.Path(__file__).resolve().parents[1]
CONF = json.loads((ROOT / "harvest/sources.json").read_text())
BUNDLES = json.loads((ROOT / "harvest/bundles.json").read_text())  # notes that cover several pages of documentation
THEMES = {"persistent-agents": "Persistent agents", "harness": "Harness and SDK", "local-ai": "Local AI"}


def get(url):
    r = subprocess.run(["curl", "-sSL", "-m", "40", "-A", "Mozilla/5.0 (compatible; reader)", "-w", "\n%{http_code}", url], capture_output=True)
    body, _, code = r.stdout.rpartition(b"\n")
    return int(code or 0), body.decode("utf-8", "replace")


class Text(HTMLParser):
    SKIP = {"script", "style", "noscript", "svg", "nav", "footer", "form"}
    BLOCK = {"p", "div", "li", "h1", "h2", "h3", "h4", "tr", "pre", "section", "article", "br", "blockquote", "table", "figcaption"}

    def __init__(self):
        super().__init__()
        self.out, self.depth, self.links = [], 0, []

    def handle_starttag(self, tag, attrs):
        self.depth += tag in self.SKIP
        if tag in self.BLOCK:
            self.out.append("\n")
        self.out.append({"h1": "# ", "h2": "## ", "h3": "### ", "h4": "#### ", "li": "- ", "td": " | ", "th": " | "}.get(tag, ""))
        if tag == "a":
            self.links.append(dict(attrs).get("href") or "")

    def handle_endtag(self, tag):
        if tag in self.SKIP and self.depth:
            self.depth -= 1
        if tag in self.BLOCK:
            self.out.append("\n")

    def handle_data(self, data):
        if not self.depth:
            self.out.append(data)


def readable(page):
    p = Text()
    p.feed(page)
    t = re.sub(r"[ \t]+", " ", "".join(p.out))
    return re.sub(r"\n\s*\n+", "\n\n", t).strip(), p.links


def slug_of(url):
    m = re.search(r"arxiv\.org/(?:abs|html|pdf)/(\d{4}\.\d{5})", url)
    return m[1] if m else re.sub(r"[^a-zA-Z0-9.-]+", "-", urllib.parse.urlparse(url).path.rstrip("/").split("/")[-1])


def key(url):
    """Same publication, same key, whichever address it is served at."""
    return slug_of(url).lower()


def notes():
    for f in sorted((ROOT / "notes").rglob("*.md")):
        m = re.match(r"---\n(.*?)\n---\n", f.read_text(), re.S)
        if m:
            meta = {k: v.strip().strip('"') for k, v in re.findall(r"^(\w+): *(.*)$", m[1], re.M)}
            line = re.search(r"\*\*In one line:\*\* *(.+)", f.read_text())
            yield f, meta, line[1].strip() if line else ""


def from_pypi(name, version, files):
    """Pages of documentation shipped inside a source package: {file: text}. Checked against PyPI's own hash."""
    _, meta = get(f"https://pypi.org/pypi/{name}/{version}/json")
    src = next(u for u in json.loads(meta)["urls"] if u["packagetype"] == "sdist")
    raw = subprocess.run(["curl", "-sSL", "-m", "120", src["url"]], capture_output=True).stdout
    if hashlib.sha256(raw).hexdigest() != src["digests"]["sha256"]:
        raise RuntimeError(f"{name} {version}: hash does not match")
    with tarfile.open(fileobj=io.BytesIO(raw)) as tar:
        members = {m.name.split("/", 1)[-1]: m for m in tar.getmembers() if m.isfile()}
        return {f: tar.extractfile(members[f]).read().decode("utf-8", "replace") for f in files}


def bundle(name):
    spec = BUNDLES[name]
    if isinstance(spec, dict):
        docs = from_pypi(spec["pypi"], spec["version"], spec["files"])
        pages = [(f"{spec['pypi']} {spec['version']}: {f}", 200, text) for f, text in docs.items()]
    else:
        pages = [(u, *get(u)) for u in spec]
    bad = [f"{code} {u}" for u, code, _ in pages if code != 200]
    if bad:
        return f"FAILED {name}: " + ", ".join(bad)
    out = ROOT / ".cache" / f"{name}.txt"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n\n".join(f"URL: {u}\nHTTP: {code}\n\n{text}" for u, code, text in pages) + "\n")
    return f"{len(out.read_text().split())} words {out.relative_to(ROOT)}, {len(pages)} pages"


def fetch(url, folder=None, slug=None):
    if (name := url if url in BUNDLES else f"{folder}/{slug}") in BUNDLES:
        return bundle(name)
    if "huggingface.co" in url:
        return f"skipped {url}: model cards are read through the Hugging Face connector"
    src = re.sub(r"arxiv\.org/(abs|pdf)/", "arxiv.org/html/", url)
    code, page = get(src)
    folder = folder or next((s["folder"] for s in CONF["sources"] if s.get("url") and urllib.parse.urlparse(s["url"]).netloc == urllib.parse.urlparse(url).netloc), "ax" if "arxiv.org" in url else "web")
    text, _ = readable(page)
    if code != 200 or len(text.split()) < 200:
        return f"FAILED {code} {len(text.split())} words {url}"
    out = ROOT / ".cache" / folder / f"{slug or slug_of(url)}.txt"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(f"URL: {url}\nHTTP: {code}\n\n{text}\n")
    return f"{len(text.split())} words {out.relative_to(ROOT)}"


def theme_of(title, folder):
    t = title.lower()
    if folder == "loc":
        return "local-ai"
    for theme, keys in CONF["keywords"].items():
        if any(k in t for k in keys):
            return theme
    return None


def scan(s):
    """Items as (date, title, url, theme) for one source; raises when the source cannot be read."""
    found = []
    if s["kind"] == "arxiv":
        q = urllib.parse.quote(s["query"])
        code, page = get(f"https://arxiv.org/search/?query={q}&searchtype=all&abstracts=show&order=-announced_date_first&size=50")
        for block in page.split('<li class="arxiv-result">')[1:]:
            i = re.search(r"arxiv\.org/abs/(\d{4}\.\d{5})", block)
            t = re.search(r'<p class="title[^>]*>(.*?)</p>', block, re.S)
            d = re.search(r"Submitted</span>\s*([^;<]+);", block)
            if i and t:
                title = re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", "", t[1]))).strip()
                when = dt.datetime.strptime(d[1].strip(), "%d %B, %Y").date().isoformat() if d else "20" + i[1][:2] + "-" + i[1][2:4]
                found.append((when, title, f"https://arxiv.org/abs/{i[1]}", theme_of(title, s["folder"])))
    elif s["kind"] == "rss":
        code, page = get(s["url"])
        since = (dt.date.today() - dt.timedelta(days=s.get("days", 120))).isoformat()
        for item in re.findall(r"<item>(.*?)</item>", page, re.S):
            pick = lambda tag: html.unescape(re.sub(r"<!\[CDATA\[(.*?)\]\]>", r"\1", (re.search(rf"<{tag}[^>]*>(.*?)</{tag}>", item, re.S) or [0, ""])[1])).strip()
            when = email.utils.parsedate_to_datetime(pick("pubDate")).date().isoformat() if pick("pubDate") else ""
            if when >= since or not when:  # some feeds, such as Google's, carry no dates
                found.append((when, pick("title"), pick("link"), theme_of(pick("title"), s["folder"])))
    else:
        code, page = get(s["url"])
        for link in dict.fromkeys(readable(page)[1]):
            path = link.replace(s["base"], "")
            if re.match(s["match"], path):
                title = path.split("/")[-1].replace("-", " ")
                found.append(("", title, s["base"] + path, theme_of(title, s["folder"])))
    if code != 200 or not found:
        raise RuntimeError(f"HTTP {code}, {len(found)} items")
    return found


def new():
    have = {key(m["url"]) for _, m, _ in notes() if m.get("url")} | {pathlib.Path(m["source"]).name.lower() for _, m, _ in notes() if m.get("source")}
    skip = {key(l.split()[0]) for l in (ROOT / "harvest/skip.txt").read_text().splitlines() if l.strip() and not l.startswith("#")}
    items, failed, other = {}, [], 0
    with cf.ThreadPoolExecutor(4) as pool:
        jobs = {pool.submit(scan, s): s for s in CONF["sources"]}
        for job in cf.as_completed(jobs):
            s = jobs[job]
            try:
                for when, title, url, theme in job.result():
                    k = key(url)
                    if k in have or k in skip or k in items:
                        continue
                    if theme:
                        items[k] = (when, title, url, theme, s["name"].split(":")[0].split(",")[0])
                    else:
                        other += 1
            except Exception as e:
                failed.append(f"{s['name']}: {e}")
    lines = ["# Inbox", "", f"Found on {dt.date.today()}, not in the library yet. Newest first; entries without a date come from pages that list none.",
             "To drop one for good, add its address to `harvest/skip.txt`.", ""]
    for theme, name in THEMES.items():
        rows = sorted((v for v in items.values() if v[3] == theme), key=lambda v: v[0], reverse=True)
        lines += [f"## {name} ({len(rows)})", ""] + [f"- {w + ' ' if w else ''}[{t}]({u}) ({src})" for w, t, u, _, src in rows] + [""]
    if failed:
        lines += ["## Sources that could not be read", ""] + [f"- {f}" for f in failed] + [""]
    (ROOT / "INBOX.md").write_text("\n".join(lines))
    print(f"{len(items)} new, {other} off-topic, {len(failed)} sources failed")
    for f in failed:
        print(" ", f)


def index():
    readme = ROOT / "README.md"
    rows = list(notes())
    out = []
    for theme, name in THEMES.items():
        mine = sorted((r for r in rows if r[1].get("theme") == theme), key=lambda r: (r[1]["date"] != "undated", r[1]["date"]), reverse=True)
        out += [f"### {name} ({len(mine)})", "", "| Date | Publication | From | In one line |", "|---|---|---|---|"]
        out += [f"| {m['date']} | [{m['title'].replace('|', '/')}]({f.relative_to(ROOT)}) | {m['publisher']} | {line.replace('|', '/')} |" for f, m, line in mine] + [""]
    text = readme.read_text()
    readme.write_text(re.sub(r"(<!-- index -->\n).*?(<!-- /index -->)", lambda m: m[1] + "\n".join(out) + m[2], text, flags=re.S))
    print(f"{len(rows)} notes indexed")


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["new"]:
        new()
    elif a[:1] == ["index"]:
        index()
    elif a[:2] == ["fetch", "--notes"]:
        todo = [(m["url"], *m["source"].split("/", 1)) for _, m, _ in notes()]
        with cf.ThreadPoolExecutor(4) as pool:
            for r in pool.map(lambda t: fetch(*t), todo):
                print(r)
    elif a[:1] == ["fetch"] and len(a) == 2:
        print(fetch(a[1]))
    else:
        sys.exit(__doc__)
