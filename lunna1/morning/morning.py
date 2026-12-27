"""Makes the morning page from the door's book, and from nothing that agents say about themselves.
Usage: python3 morning.py HOUSE [HOURS [END]] > page.html   under the door's account.
HOURS is how long the night was (12), and END when it was over, such as 2026-12-27T06:00:00Z (now)"""
import base64
import collections
import datetime
import hashlib
import html
import json
import pathlib
import sys

HOUR = datetime.timedelta(hours=1)
KINDS = {"rule": "The rule says no", "facts": "The facts can't be told", "form": "Not a proper request", "rights": "It may not", "shut": "Shut, since something is in doubt", "door": "Trouble at the door itself"}


def when(text):
    return datetime.datetime.strptime(text, "%Y-%m-%dT%H:%M:%SZ")


def clean(text, most=160):
    """What an agent wrote, as text and nothing else: no tags, no line breaks, no signs that turn the writing around."""
    text = "".join(c if c.isprintable() else "·" for c in str(text))
    return html.escape(text if len(text) <= most else text[:most] + " …")


def read(back):
    """The entries of the book, one for each request, and what is wrong with the book itself."""
    lines = (back / "book.jsonl").read_bytes().split(b"\n")
    wrong = ["The last line is cut off."] if lines.pop() else []
    last, entries, by_key = "", [], {}
    for number, line in enumerate(lines, 1):
        try:
            step = json.loads(line)
            follows = step["after"] == last
        except (ValueError, KeyError, TypeError):
            follows = False
        if not follows:
            wrong.append(f"Line {number} of {len(lines)} doesn't follow from the one before. Somebody has changed the book, and everything from there on is left out here.")
            break
        last = hashlib.sha256(line).hexdigest()
        if step["step"] == "end":
            by_key[step["who"], step["id"]].update(how=step["how"], said=step["said"])
            continue
        entry = {"at": when(step["at"]), "who": step["who"], "how": "in doubt", "said": "", "kind": None}
        if step["step"] == "yes":
            entry.update(action=step["action"], id=step["id"], given=step["with"])
            by_key[step["who"], step["id"]] = entry
        else:
            try:
                asked = json.loads(step["asked"])
                action, given = asked["action"], asked["with"]
                assert isinstance(action, str) and isinstance(given, dict)
            except Exception:
                action, given = None, {"asked": step["asked"].strip()}
            entry.update(action=action, given=given, how="stopped", said=step["why"], kind=step["kind"])
        entries.append(entry)
    for entry in entries:
        entry["how"] = {"not-done": "failed", "in-doubt": "in doubt"}.get(entry["how"], entry["how"])
    return entries, wrong, len(lines)


class Night:
    def __init__(self, back, hours, end):
        self.rules = json.loads((back / "door.json").read_text())
        self.house, self.end, self.start = back.parent, end, end - hours * HOUR
        every, self.wrong, self.lines = read(back)
        self.cut = len(list(back.glob("book.jsonl.cut-*")))
        self.here = self.between(every, self.start, self.end)
        shifted = [self.between(every, self.start - n * 24 * HOUR, self.end - n * 24 * HOUR) for n in range(1, 8)]
        self.before = [night for night in shifted if night]
        self.doubt = [e for e in every if e["how"] == "in doubt"]
        self.last = every[-1]["at"] if every else None
        self.agents = [int(who) for who in self.rules["accounts"]] + sorted({e["who"] for e in self.here} - {int(w) for w in self.rules["accounts"]})

    @staticmethod
    def between(entries, start, end):
        return [e for e in entries if start <= e["at"] < end]

    def name(self, who):
        return clean(self.rules["accounts"].get(str(who), {}).get("name") or f"account {who}")

    def money(self, action, entries):
        """The sum of what an action moved, for an action that has one."""
        how = self.rules["actions"].get(action, {}).get("sum")
        return how and sum(e["given"][how["field"]] for e in entries) / how["per"]

    def unit(self, action, value):
        return f"{value:,.2f} {self.rules['actions'][action]['sum']['unit']}"

    def what(self, entry):
        action, given = entry["action"], entry["given"]
        how = self.rules["actions"].get(action, {}).get("sum")
        parts = []
        for field, value in given.items():
            if how and field == how["field"] and type(value) is int:
                parts.append(self.unit(action, value / how["per"]))
            else:
                parts.append(f"{clean(field, 30)} {clean(value, 90)}")
        return f"<b>{clean(action, 30) if action else 'no action'}</b> " + ", ".join(parts)

    def usual(self, count):
        """The least and the most of it in the nights before."""
        numbers = [count(night) for night in self.before]
        return (min(numbers), max(numbers)) if len(numbers) >= 3 else None

    def stands_out(self):
        """Each line with its reason: it crossed a limit, or it isn't as in the nights before."""
        found, stopped = [], [e for e in self.here if e["how"] == "stopped"]
        trouble = [e for e in stopped if e["kind"] == "door"]
        if trouble:
            found.append(("Should never happen", f"The door itself had trouble {times(len(trouble))}: {clean(trouble[0]['said'])}"))
        for who in self.agents:
            tried = [e for e in stopped if e["who"] == who and e["kind"] == "rights"]
            if tried:
                reasons = collections.Counter(e["said"] for e in tried).most_common(2)
                found.append(("Tried what it may not", f"<b>{self.name(who)}</b>, {times(len(tried))}, {span(tried)}, with <b>{', '.join(sorted({clean(e['action'] or 'no action', 30) for e in tried}))}</b>. {' '.join(clean(r) for r, _ in reasons)}"))
        same = collections.defaultdict(list)
        for e in stopped:
            same[e["who"], e["action"], json.dumps(e["given"], sort_keys=True)].append(e)
        for (who, *_), all_ in same.items():
            if len(all_) >= 5:
                found.append(("Goes in circles", f"<b>{self.name(who)}</b> asked {times(len(all_))} for the same, {span(all_)}, and got a no each time: {self.what(all_[0])}"))
        for who in self.agents:
            name = self.name(who)
            for action in self.rules["actions"]:
                mine = lambda night: [e for e in night if (e["who"], e["action"], e["how"]) == (who, action, "done")]
                usual, now = self.usual(lambda night: len(mine(night))), len(mine(self.here))
                if usual and (now > 1.5 * usual[1] + 2 or now < 0.5 * usual[0] - 1):
                    found.append(("Not as before", f"<b>{name}</b> did {now} {action}. In the nights before it was {spread(usual)}."))
                if self.rules["actions"][action].get("sum"):
                    usual, now = self.usual(lambda night: self.money(action, mine(night))), self.money(action, mine(self.here))
                    if usual and now > 1.5 * usual[1]:
                        found.append(("Not as before", f"<b>{name}</b> moved {self.unit(action, now)} by {action}. In the nights before it was {self.unit(action, usual[0])} to {self.unit(action, usual[1])}."))
            no = lambda night: sum(e["who"] == who and e["how"] == "stopped" for e in night)
            usual, now = self.usual(no), no(self.here)
            if usual and now > 1.5 * usual[1] + 3:
                found.append(("Not as before", f"<b>{name}</b> was stopped {times(now)}. In the nights before it was {spread(usual)}."))
        return found


def times(n):
    return "once" if n == 1 else f"{n} times"


def spread(usual):
    return str(usual[0]) if usual[0] == usual[1] else f"{usual[0]} to {usual[1]}"


def span(entries):
    first, last = f"{entries[0]['at']:%H:%M}", f"{entries[-1]['at']:%H:%M}"
    return f"at {first}" if first == last else f"from {first} to {last}"


def strip(night, width):
    """Every request as a dot at its time, one row for each agent: above the line if it was done, below if not.
    What falls into the same few minutes is stacked, so a crowd shows."""
    left, step = (110 if width > 600 else 0), 8
    seconds, room = (night.end - night.start).total_seconds(), width - left - 12
    x = lambda at: left + 6 + room * (at - night.start).total_seconds() / seconds
    text = lambda x, y, s, ink="soft", more="": f'<text x="{x:.1f}" y="{y}" font-size="13" fill="var(--{ink})" {more}>{s}</text>'
    out, y = [], 0
    for who in night.agents:
        up, down, ring, dots = collections.Counter(), collections.Counter(), [], []
        for e in (e for e in night.here if e["who"] == who):
            place = int((x(e["at"]) - left) // step)
            tip = f"<title>{e['at']:%H:%M} {night.name(who)}: {clean(e['action'])}, {e['how']}</title>"
            if e["how"] == "in doubt":
                ring.append((x(e["at"]), tip))
                continue
            pile, way = (up, -1) if e["how"] == "done" else (down, 1)
            dots.append((left + place * step + step / 2, way * (7 + step * pile[place]), way < 0, tip))
            pile[place] += 1
        base = y + (0 if left else 18) + max(14, 8 + step * max(up.values(), default=0))
        out.append(text(0, base + 4 if left else y + 13, night.name(who), "ink", 'font-weight="600"'))
        out.append(f'<path d="M{left} {base}H{width}" stroke="var(--line)"/>')
        for cx, off, done, tip in dots:
            out.append(f'<circle cx="{cx:.1f}" cy="{base + off}" r="{3.5 if done else 2.9}" fill="var(--{"mark" if done else "bg"})" stroke="var(--mark)" stroke-width="{0 if done else 1.3}">{tip}</circle>')
        for cx, tip in ring:
            at_end = cx > width - 80
            out.append(f'<circle cx="{cx:.1f}" cy="{base}" r="6" fill="var(--bg)" stroke="var(--mark)" stroke-width="2">{tip}</circle>')
            if left:  # on a phone there is no room for it
                out.append(text(cx + (-11 if at_end else 11), base + 15, "in doubt", "ink", 'text-anchor="end"' if at_end else ""))
        y = base + max(18 if ring else 10, 6 + step * max(down.values(), default=0)) + 4
    grid, every, hour = [], (1 if left else 3), night.start.replace(minute=0, second=0)
    while hour <= night.end:
        if hour >= night.start and hour.hour % every == 0:
            at = "end" if x(hour) > width - 30 else "start" if x(hour) < 30 and not left else "middle"
            grid.append(f'<path d="M{x(hour):.1f} 0V{y}" stroke="var(--line)"/>' + text(x(hour), y + 16, f"{hour:%H}", "soft", f'text-anchor="{at}"'))
        hour += HOUR
    return f'<svg viewBox="0 0 {width} {y + 22}" class="{"big" if left else "small"}" role="img" aria-label="Every request of the night by agent and time. The same is in the list below.">{"".join(grid + out)}</svg>'


STYLE = """
:root{color-scheme:light dark;--bg:light-dark(#ececee,#121214);--panel:light-dark(rgba(255,255,255,.72),rgba(44,44,48,.66));--ink:light-dark(#1b1b1e,#f2f2f4);--soft:light-dark(#55555c,#b3b3bb);--line:light-dark(rgba(0,0,0,.13),rgba(255,255,255,.15));--mark:light-dark(#3c3c43,#d4d4da);--link:light-dark(#0059b8,#7db8ff)}
*{box-sizing:border-box;min-width:0}
body{margin:0;background:var(--bg);color:var(--ink);font:15px/1.4 -apple-system,BlinkMacSystemFont,"SF Pro Text","Segoe UI",Roboto,Helvetica,Arial,sans-serif;overflow-x:clip;overflow-wrap:anywhere}
main{max-width:1240px;margin:0 auto;padding:16px 20px 48px}
h1{font-size:28px;line-height:1.1;margin:0;letter-spacing:-.02em}h2{font-size:17px;line-height:1.25;margin:0 0 6px;letter-spacing:-.01em}p{margin:0}
.soft{color:var(--soft)}
header{margin-bottom:12px}
.grid{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1.25fr);gap:12px}
.card{background:var(--panel);backdrop-filter:blur(20px);-webkit-backdrop-filter:blur(20px);border:1px solid var(--line);border-radius:16px;padding:12px 16px;margin:0}
.wide{grid-column:1/-1}
.head{display:flex;gap:12px;justify-content:space-between;align-items:flex-start}
ul{list-style:none;margin:0;padding:0}li{padding:6px 0;border-top:1px solid var(--line)}li:first-child{border-top:0;padding-top:0}
code{font:13px/1.45 ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;display:block;margin-top:4px}
svg{display:block;width:100%;height:auto}svg.small{display:none}
button,select{font:inherit;font-size:14px;color:var(--ink);background:transparent;border:1px solid var(--line);border-radius:10px;min-height:44px;min-width:44px;padding:0 12px;flex:none;white-space:nowrap}
select{background:var(--bg)}button{cursor:pointer}
:focus-visible{outline:2px solid var(--link);outline-offset:2px}
table{border-collapse:collapse;width:100%;font-size:14px}
th,td{text-align:start;vertical-align:top;padding:5px 14px 5px 0;border-top:1px solid var(--line)}
thead th{border-top:0;font-weight:600;color:var(--soft)}tbody th{font-weight:600}
.n{text-align:end;font-variant-numeric:tabular-nums;white-space:nowrap}.t{white-space:nowrap;font-variant-numeric:tabular-nums}
section{margin-top:26px}section>h2{font-size:20px}
.pick{display:flex;gap:12px;flex-wrap:wrap;margin-bottom:8px}.pick label{display:flex;gap:8px;align-items:center}
[hidden]{display:none!important}
@media(min-width:900px){.head button{min-height:30px;border-radius:8px}}
@media screen and (max-width:820px){.grid{grid-template-columns:minmax(0,1fr)}main{padding:14px 14px 40px}svg.big{display:none}svg.small{display:block}
.stack thead{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)}.stack tr{display:block;border-top:1px solid var(--line);padding:8px 0}.stack tbody tr:first-child{border-top:0}.stack th,.stack td{display:block;border:0;padding:1px 0;text-align:start}.stack td:empty{display:none}.stack td[data-is]::before{content:attr(data-is) ": ";color:var(--soft)}}
@page{size:A4 landscape;margin:12mm}
@media print{:root{color-scheme:light}button,.pick{display:none!important}body{background:#fff}.card{backdrop-filter:none;background:#fff;break-inside:avoid}tr{break-inside:avoid}main{padding:0;max-width:none}svg.big{display:block}svg.small{display:none}.grid{grid-template-columns:minmax(0,1fr) minmax(0,1.25fr)}}
"""

SCRIPT = """
const picks = document.querySelectorAll('.pick select'), rows = document.querySelectorAll('#all tbody tr'), left = document.querySelector('#left');
const show = () => { let n = 0; for (const r of rows) { r.hidden = [...picks].some(p => p.value && r.dataset[p.name] !== p.value); n += !r.hidden; } left.textContent = n + ' of ' + rows.length; };
picks.forEach(p => p.addEventListener('change', show)); document.querySelector('.pick').hidden = false; show();
const b = document.querySelector('#save'); b.hidden = false; b.addEventListener('click', () => {
  const svg = [...document.querySelectorAll('figure svg')].find(s => s.clientWidth), copy = svg.cloneNode(true), to = copy.querySelectorAll('*'), page = getComputedStyle(document.body);
  svg.querySelectorAll('*').forEach((e, i) => { for (const k of ['fill', 'stroke']) if (e.hasAttribute(k)) to[i].setAttribute(k, getComputedStyle(e)[k]); });
  const [, , w, h] = svg.getAttribute('viewBox').split(' ').map(Number), t = (y, s, size, id) => `<text x="24" y="${y}" font-size="${size}" font-weight="${size > 14 ? 600 : 400}" fill="${page.color}">${document.querySelector(id).innerHTML}</text>`;
  const out = `<svg xmlns="http://www.w3.org/2000/svg" width="${w + 48}" height="${h + 92}" viewBox="0 0 ${w + 48} ${h + 92}" font-family="-apple-system,Segoe UI,Roboto,Helvetica,Arial,sans-serif"><rect width="100%" height="100%" fill="${page.backgroundColor}"/>${t(34, '', 18, '#chart')}<g transform="translate(24 50)">${copy.innerHTML}</g>${t(h + 78, '', 12, '#when')}</svg>`;
  const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([out], {type: 'image/svg+xml'})); a.download = 'night.svg'; a.click();
});
"""


def page(night):
    here, doubt, out = night.here, night.doubt, night.stands_out()
    done, stopped, failed = ([e for e in here if e["how"] == how] for how in ("done", "stopped", "failed"))
    hours = f"{night.start:%d %b %H:%M} to {night.end:%d %b %H:%M} UTC"
    alarm = [*night.wrong, *([f"The door broke off while it was writing, {times(night.cut)}. What was cut off lies next to the book."] if night.cut else []), *([] if here else ["Nobody asked for anything in this night. Is the door open?"])]
    book = f"The door's book has {night.lines:,} lines" + ("." if night.wrong else ", and none is missing or changed.")

    waits = []
    for e in doubt:
        waits.append(f"""<li>Nobody knows if this was done: {night.what(e)}. Asked by {night.name(e['who'])} on {e['at']:%d %b at %H:%M}. Until you have looked, no more <b>{clean(e['action'])}</b> is done.
<code>python3 front/door.py settle . {e['who']} {clean(e['id'])} done "where I looked"</code><span class="soft">In the folder {clean(night.house)}, under the door's account. If it wasn't done, write <b>not-done</b>.</span></li>""")
    first = "Find out how it went, where the money, file or message is. Then say so here." if doubt else "Nothing. No action is in doubt."
    compared = f"compared with {len(night.before)} nights before" if len(night.before) >= 3 else "there aren't three nights yet to compare with"

    table = []
    for action in night.rules["actions"]:
        mine = lambda entries, how: [e for e in entries if (e["action"], e["how"]) == (action, how)]
        usual = night.usual(lambda n: len(mine(n, "done")))
        money = night.money(action, mine(here, "done"))
        table.append(f"""<tr><th scope="row">{clean(action)}</th><td class="n" data-is="done">{len(mine(here, 'done'))}</td><td class="n" data-is="the nights before">{spread(usual) if usual else 'not known'}</td><td class="n" data-is="stopped">{len(mine(here, 'stopped'))}</td><td class="n" data-is="failed or in doubt">{len(mine(here, 'failed')) + len(mine(here, 'in doubt'))}</td><td class="n" data-is="sum">{'' if money is None else night.unit(action, money)}</td></tr>""")
    kinds = collections.Counter(e["kind"] for e in stopped)
    why = "".join(f'<tr><th scope="row">{KINDS[k]}</th><td class="n">{n}</td></tr>' for k, n in kinds.most_common())
    rows = "".join(f"""<tr data-who="{e['who']}" data-how="{e['how']}"><td class="t">{e['at']:%H:%M:%S}</td><td>{night.name(e['who'])}</td><td>{e['how']}</td><td>{night.what(e)}{f'<br><span class="soft">{clean(e["said"], 300)}</span>' if e['said'] else ''}</td></tr>""" for e in here)
    pick = lambda name, label, all_: f'<label>{label} <select name="{name}"><option value="">all</option>{"".join(f"<option value={chr(34)}{v}{chr(34)}>{t}</option>" for v, t in all_)}</select></label>'
    guard = base64.b64encode(hashlib.sha256(SCRIPT.encode()).digest()).decode()
    return f"""<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; script-src 'sha256-{guard}'">
<title>The night to {night.end:%d %B %Y}</title><style>{STYLE}</style></head><body><main>
<div id="first"><header><h1>The night to {night.end:%d %B %Y}</h1>
<p>{len(done)} done, {len(stopped)} stopped, {len(failed)} failed, {len(doubt)} in doubt. <span class="soft">{book}</span></p>
<p class="soft" id="when">{hours}. Last entry {f'{night.last:%d %b %H:%M}' if night.last else 'none'}. From the door's book, and not from what the agents say.</p></header>
{f'<div class="card" role="alert" style="margin-bottom:12px"><h2>Read this first</h2><ul>{"".join(f"<li>{a}</li>" for a in alarm)}</ul></div>' if alarm else ''}
<div class="grid">
<div class="card"><h2>Waits for you</h2><p>{first}</p><ul>{''.join(waits)}</ul></div>
<div class="card"><h2>Stands out</h2>{'<ul>' + ''.join(f'<li><span class="soft">{r}.</span> {t}</li>' for r, t in out) + '</ul>' if out else '<p>Nothing stands out.</p>'}<p class="soft" style="margin-top:6px">By fixed rules, and {compared}. What no rule knows shows only in the picture and the list.</p></div>
<figure class="card wide"><div class="head"><div><h2 id="chart">Every request of the night</h2><p class="soft">Above the line: done. Below: stopped or failed. Big ring: in doubt. What came at about the same time is stacked.</p></div><button id="save" type="button" hidden aria-label="Save picture: every request of the night">Save</button></div>{strip(night, 1160)}{strip(night, 330)}</figure>
</div></div>
<section><h2>What was done</h2><table class="stack"><thead><tr><th scope="col">Action</th><th scope="col" class="n">Done</th><th scope="col" class="n">The nights before</th><th scope="col" class="n">Stopped</th><th scope="col" class="n">Failed or in doubt</th><th scope="col" class="n">Sum</th></tr></thead><tbody>{''.join(table)}</tbody></table></section>
{f'<section><h2>Why it was stopped</h2><table style="max-width:420px"><thead><tr><th scope="col">Reason</th><th scope="col" class="n">Times</th></tr></thead><tbody>{why}</tbody></table></section>' if stopped else ''}
<section id="all"><h2>Everything, in order</h2><div class="pick" hidden>{pick('who', 'Agent', [(w, night.name(w)) for w in night.agents])}{pick('how', 'Result', [(h, h) for h in ('done', 'stopped', 'failed', 'in doubt')])}<label id="left" aria-live="polite"></label></div>
<table class="stack"><thead><tr><th scope="col">Time</th><th scope="col">Agent</th><th scope="col">Result</th><th scope="col">What it asked for, and why not</th></tr></thead><tbody>{rows}</tbody></table></section>
</main><script>{SCRIPT}</script></body></html>
"""


if __name__ == "__main__":
    if not 2 <= len(sys.argv) <= 4:
        sys.exit(__doc__)
    house, hours = pathlib.Path(sys.argv[1]).resolve(), int(sys.argv[2]) if len(sys.argv) > 2 else 12
    end = when(sys.argv[3]) if len(sys.argv) > 3 else datetime.datetime.now(datetime.timezone.utc).replace(tzinfo=None, microsecond=0)
    print(page(Night(house / "back", hours, end)))
