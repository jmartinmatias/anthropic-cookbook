"""Makes the morning page from the door's book, and from nothing that agents say about themselves.
Usage: python3 morning.py HOUSE [HOURS [END]] > page.html   under the door's account.
HOURS is how long the night was (12), and END when it was over, such as 2026-12-27T06:00:00Z (now)"""
import ast
import base64
import collections
import datetime
import hashlib
import html
import json
import pathlib
import re
import sys

HOUR = datetime.timedelta(hours=1)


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
        entry = {"line": number, "at": when(step["at"]), "who": step["who"], "how": "in doubt", "said": "", "kind": None}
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
    return entries, wrong


class Night:
    def __init__(self, back, hours, end):
        self.rules = json.loads((back / "door.json").read_text())
        self.house, self.end, self.start = back.parent, end, end - hours * HOUR
        every, self.wrong = read(back)
        self.cut = len(list(back.glob("book.jsonl.cut-*")))
        self.here = self.between(every, self.start, self.end)
        shifted = [self.between(every, self.start - n * 24 * HOUR, self.end - n * 24 * HOUR) for n in range(1, 8)]
        self.before = [night for night in shifted if night]
        self.every, self.doubt = every, [e for e in every if e["how"] == "in doubt"]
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

    def values(self, entry):
        """What was asked for, field by field, as text to read."""
        rules = self.rules["actions"].get(entry["action"], {})
        how, most = rules.get("sum"), 600 if rules.get("read") else 90
        return {field: self.unit(entry["action"], value / how["per"]) if how and field == how["field"] and type(value) is int else clean(value, most) for field, value in entry["given"].items()}

    def what(self, entry):
        """One request in the action's own words, or else field by field."""
        words, values = self.rules["actions"].get(entry["action"], {}).get("words"), self.values(entry)
        try:
            return words[2].format_map(values)
        except (TypeError, KeyError):
            return ", ".join([clean(entry["action"] or "no action", 30), *(f"{clean(field, 30)} {value}" for field, value in values.items())])

    def why(self, entry):
        """Why the answer was no: in the action's own words if it was its rule, or else as the door said it."""
        words = self.rules["actions"].get(entry["action"], {}).get("words") or ()
        if entry["kind"] != "rule" or len(words) < 4:
            return clean(entry["said"], 300)
        try:
            facts = ast.literal_eval(entry["said"].split(" for ", 1)[1])
            return next(text for fact, text in words[3].items() if not fact or facts[fact] != 0)
        except (IndexError, KeyError, ValueError, SyntaxError, TypeError, StopIteration):
            return clean(entry["said"], 300)

    def many(self, action, n):
        words = self.rules["actions"].get(action, {}).get("words")
        return f"{n:,} {words[n != 1]}" if words else f"{n:,} × {clean(action or 'no action', 30)}"

    def plural(self, action):
        return (self.rules["actions"].get(action, {}).get("words") or ("", clean(action, 30)))[1]

    def place(self, entries):
        """Where these are in the book, for whoever looks into it. Nothing that an agent wrote is in here, since it may be handed to another agent."""
        first, lines = entries[0], [str(e["line"]) for e in entries]
        action = first["action"] if first["action"] in self.rules["actions"] else "no known action"
        shown = ", ".join(lines) if len(lines) <= 30 else f"{lines[0]} to {lines[-1]}, {len(lines)} of them"
        return f"{self.name(first['who'])}, {action}, {span(entries)} UTC, line{'s' * (len(lines) > 1)} {shown} of the door's book"

    def usual(self, count):
        """The least and the most of it in the nights before."""
        numbers = [count(night) for night in self.before]
        return (min(numbers), max(numbers)) if len(numbers) >= 3 else None

    def look_at(self):
        """What a person should look at, each with its entries and one plain sentence: first what waits for an answer,
        then what was done and is odd, then what was stopped."""
        found = [dict(say=f"Did this go through? {self.name(e['who'])}: {self.what(e)}.", more=f"Until you have looked, there are no more {self.plural(e['action'])}.", entries=[e], doubt=True) for e in self.doubt]
        for who in self.agents:
            for action in self.rules["actions"]:
                found += self.odd(who, action)
        stopped = [e for e in self.here if e["how"] == "stopped"]
        trouble = [e for e in stopped if e["kind"] == "door"]
        if trouble:
            found.append(dict(say=f"The door itself had trouble {times(len(trouble))}: {clean(trouble[0]['said'])}", more="This should never happen.", entries=trouble))
        same = collections.defaultdict(list)
        for who in self.agents:
            mine = [e for e in stopped if e["who"] == who]
            for action in dict.fromkeys(e["action"] for e in mine if e["kind"] == "rights"):
                tried = [e for e in mine if e["kind"] == "rights" and e["action"] == action]
                found.append(dict(say=f"{self.name(who)} asked for {self.many(action, len(tried))}. It isn't allowed to.", more="The door said no.", entries=tried))
            rest = [e for e in mine if e["kind"] not in ("rights", "door")]
            for e in rest:
                same[who, e["action"], json.dumps(e["given"], sort_keys=True)].append(e)
            usual = self.usual(lambda night: sum(e["who"] == who and e["how"] == "stopped" for e in night))
            if usual and len(rest) > 1.5 * usual[1] + 3 and not any(len(all_) >= 5 for (w, *_), all_ in same.items() if w == who):
                reason, n = collections.Counter(map(self.why, rest)).most_common(1)[0]
                found.append(dict(say=f"{self.name(who)} was stopped {times(len(rest))}. {reason}", more=f"That was the reason {times(n)}. Before, it was stopped {spread(usual)} times a night.", entries=rest))
        for (who, *_), all_ in same.items():
            if len(all_) >= 5:
                found.append(dict(say=f"{self.name(who)} asked {times(len(all_))} for the same: {self.what(all_[0])}.", more="The door said no each time.", entries=all_))
        return found

    def odd(self, who, action):
        """What this agent did with this action and is not as it should be. Each entry is told only once, by the first that knows it."""
        rules, name, found = self.rules["actions"][action], self.name(who), []
        mine = lambda night: [e for e in night if (e["who"], e["action"], e["how"]) == (who, action, "done")]
        now, before = mine(self.here), [mine(night) for night in self.before]
        enough = len(before) >= 3

        def tell(say, more, entries):
            found.append(dict(say=f"{name} {say}", more=more, entries=entries, about=f"{name}, {action}"))
            now[:] = [e for e in now if e not in entries]

        # Something was said to somebody and isn't true.
        if claim := rules.get("claims"):
            same, deeds = claim["same"], [e for e in self.every if e["action"] == claim["needs"] and e["how"] in ("done", "in doubt")]
            empty = [e for e in now if e["given"].get(claim["field"]) == claim["is"] and not any(d["given"].get(same) == e["given"].get(same) for d in deeds)]
            if empty:
                tell(claim["many"].format(n=len(empty)) if len(empty) > 1 else claim["one"], "", empty)
        failed = [e for e in self.here if (e["who"], e["action"], e["how"]) == (who, action, "failed")]
        if failed and (not enough or len(failed) > max(sum((e["who"], e["action"], e["how"]) == (who, action, "failed") for e in night) for night in self.before)):
            found.append(dict(say=f"{name} failed at {self.many(action, len(failed))}: {self.what(failed[0])}{' and others' if len(failed) > 1 else ''}.", more="The door tried, and it was not done.", entries=failed))
        if not enough:
            return found
        # The very same a second time, where that never happened before.
        first, again = {}, []
        for e in self.every:
            if (e["who"], e["action"], e["how"]) == (who, action, "done"):
                key = json.dumps(e["given"], sort_keys=True)
                again += [e] if key in first else []
                first.setdefault(key, e)
        if again and again[0]["at"] >= self.start and (again := [e for e in again if e in now]):
            tell(f"did the same a second time: {self.what(again[0])}{' and others' if len(again) > 1 else ''}.", f"The first time was at {first[json.dumps(again[0]['given'], sort_keys=True)]['at']:%d %b %H:%M}.", again)
        # A crowd: more within ten minutes than ever before.
        most = max(len(crowd(night)) for night in before)
        if len(crowd(now)) > 2 * most + 2:
            all_ = crowd(now)
            tell(f"did {self.many(action, len(all_))} within {minutes(all_)}.", f"Before, it was never more than {most}.", all_)
        # One that is much larger than any before.
        if (how := rules.get("sum")) and any(before):
            top = max(e["given"][how["field"]] for night in before for e in night)
            large = [e for e in now if e["given"][how["field"]] > 1.5 * top]
            if large:
                tell(f"did {self.many(action, len(large))} larger than ever: {self.unit(action, max(e['given'][how['field']] for e in large) / how['per'])}.", f"Before, the largest was {self.unit(action, top / how['per'])}.", large)
        # Much more of one kind, for a field that has only a few kinds.
        for field in now[0]["given"] if now else ():
            kinds = collections.Counter(str(e["given"].get(field)) for night in [now, *before] for e in night)
            if 2 <= len(kinds) <= 8 and len(kinds) * 4 <= kinds.total():
                for kind in kinds:
                    of = lambda night: [e for e in night if str(e["given"].get(field)) == kind]
                    most = max(len(of(night)) for night in before)
                    if len(of(now)) > 1.5 * most + 2:
                        tell(f"did {self.many(action, len(of(now)))} with {clean(field, 30)} “{clean(kind, 40)}”.", f"Before, it was never more than {most}.", of(now))
        # Much more or less in all.
        usual = min(map(len, before)), max(map(len, before))
        if len(now) > 1.5 * usual[1] + 2 or len(now) + sum(len(f["entries"]) for f in found) < 0.5 * usual[0] - 1:
            tell(f"did {self.many(action, len(now))}.", f"Before, it was {spread(usual)}.", list(now))
        elif rules.get("sum") and self.money(action, now) > 1.5 * max(self.money(action, night) for night in before) > 0:
            tell(f"moved {self.unit(action, self.money(action, now))} in all.", f"Before, it was never more than {self.unit(action, max(self.money(action, night) for night in before))}.", list(now))
        return found


def crowd(entries, within=datetime.timedelta(minutes=10)):
    """The largest group of entries that lie this close together."""
    best, first, entries = [], 0, sorted(entries, key=lambda e: e["at"])
    for last in range(len(entries)):
        while entries[last]["at"] - entries[first]["at"] > within:
            first += 1
        if last + 1 - first > len(best):
            best = entries[first:last + 1]
    return best


def minutes(entries):
    n = -(-(entries[-1]["at"] - entries[0]["at"]).total_seconds() // 60)
    return f"{n:.0f} minutes" if n > 1 else "a minute"


def times(n):
    return "once" if n == 1 else f"{n} times"


def spread(usual):
    return str(usual[0]) if usual[0] == usual[1] else f"{usual[0]} to {usual[1]}"


def span(entries):
    first, last = f"{entries[0]['at']:%H:%M}", f"{entries[-1]['at']:%H:%M}"
    return first if first == last else f"{first}–{last}"


def runs(entries, told):
    """The night in fewer lines: what one agent did of the same kind and within ten minutes is one. What is told above stands alone."""
    out, open_ = [], {}
    for e in entries:
        key = e["who"], e["action"], e["how"], e["said"], told.get(e["line"])
        if key in open_ and e["at"] - open_[key][-1]["at"] <= datetime.timedelta(minutes=10):
            open_[key].append(e)
        else:
            open_[key] = [e]
            out.append(open_[key])
    return out

def strip(night, width, told):
    """Every request as a dot at its time, one row for each agent: above the line if it was done, below if not.
    What falls into the same few minutes is stacked, so a crowd shows. What is told above is lit up and has its number."""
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
            of = told.get(e["line"])
            if e["how"] == "in doubt":
                ring.append((x(e["at"]), tip, of))
                continue
            pile, way = (up, -1) if e["how"] == "done" else (down, 1)
            dots.append((left + place * step + step / 2, way * (7 + step * pile[place]), way < 0, tip, of))
            pile[place] += 1
        base = y + (0 if left else 18) + max(14, 8 + step * max(up.values(), default=0))
        out.append(text(0, base + 4 if left else y + 13, night.name(who), "ink", 'font-weight="600"'))
        out.append(f'<path d="M{left} {base}H{width}" stroke="var(--line)"/>')
        far = {}
        light = [(cx, base + off, 9) for cx, off, _, _, of in dots if of] + [(cx, base, 13) for cx, _, _ in ring]
        out.append(f'<g class="light">{"".join(f"""<circle cx="{cx:.1f}" cy="{cy}" r="{r}" fill="var(--glow)"/>""" for cx, cy, r in light)}</g>' if light else "")
        for cx, off, done, tip, of in sorted(dots, key=lambda dot: bool(dot[4])):
            ink = "lamp" if of else "dim"
            if of and abs(off) >= abs(far.get(of, (0, 0))[1]):
                far[of] = cx, off
            out.append(f'<circle cx="{cx:.1f}" cy="{base + off}" r="{(3.5 if done else 2.9) + bool(of) / 2}" fill="var(--{ink if done else "bg"})" stroke="var(--{ink})" stroke-width="{0 if done else 1.8 if of else 1.2}">{tip}</circle>')
        for of, (cx, off) in far.items():
            out.append(text(cx + 8, base + off + 5, of, "ink", 'font-weight="700"'))
        for cx, tip, of in ring:
            at_end = cx > width - 80
            out.append(f'<circle cx="{cx:.1f}" cy="{base}" r="6" fill="var(--bg)" stroke="var(--lamp)" stroke-width="2.4">{tip}</circle>')
            out.append(text(cx + (-10 if at_end else 10), base + 16, of, "ink", f'font-weight="700" text-anchor="{"end" if at_end else "start"}"'))
        y = base + max(18 if ring else 10, 6 + step * max(down.values(), default=0)) + 4
    grid, every, hour = [], (1 if left else 3), night.start.replace(minute=0, second=0)
    while hour <= night.end:
        if hour >= night.start and hour.hour % every == 0:
            at = "end" if x(hour) > width - 30 else "start" if x(hour) < 30 and not left else "middle"
            grid.append(f'<path d="M{x(hour):.1f} 0V{y}" stroke="var(--line)"/>' + text(x(hour), y + 16, f"{hour:%H}", "soft", f'text-anchor="{at}"'))
        hour += HOUR
    return f'<svg viewBox="0 0 {width} {y + 22}" class="{"big" if left else "small"}" role="img" aria-label="Every request of the night by agent and time. The same is in the list below.">{"".join(grid + out)}</svg>'


STYLE = """
:root{color-scheme:light dark;--bg:light-dark(#ececee,#121214);--panel:light-dark(rgba(255,255,255,.72),rgba(44,44,48,.66));--ink:light-dark(#1b1b1e,#f2f2f4);--soft:light-dark(#55555c,#b3b3bb);--line:light-dark(rgba(0,0,0,.13),rgba(255,255,255,.15));--lamp:light-dark(#0b87ab,#56cdea);--glow:light-dark(rgba(20,160,200,.42),rgba(62,190,224,.42));--lit:light-dark(#a9e2f2,#56cdea);--on:light-dark(#003645,#00242f);--dim:light-dark(#83838b,#76767f);--link:light-dark(#0059b8,#7db8ff)}
*{box-sizing:border-box;min-width:0}
body{margin:0;background:var(--bg);color:var(--ink);font:16px/1.4 -apple-system,BlinkMacSystemFont,"SF Pro Text","Segoe UI",Roboto,Helvetica,Arial,sans-serif;overflow-x:clip;overflow-wrap:anywhere}
main{max-width:820px;margin:0 auto;padding:36px 20px 110px}
h1{font-size:32px;line-height:1.1;margin:0 0 4px;letter-spacing:-.02em}h2{font-size:18px;line-height:1.25;margin:26px 0 8px;letter-spacing:-.01em}p{margin:0}
.soft{color:var(--soft);font-size:15px}
ol{list-style:none;margin:20px 0;padding:0;background:var(--panel);backdrop-filter:blur(20px);-webkit-backdrop-filter:blur(20px);border:1px solid var(--line);border-radius:18px}
ol li{display:grid;grid-template-columns:22px minmax(0,1fr) auto;gap:4px 12px;align-items:start;padding:16px 18px;border-top:1px solid var(--line)}ol li:first-child{border-top:0}
ol b{font-size:18px;line-height:1.35;font-weight:600}ol .do{display:flex;gap:8px;flex-wrap:wrap}
button{font:inherit;font-size:15px;color:var(--ink);background:transparent;border:1px solid var(--line);border-radius:12px;min-height:44px;min-width:44px;padding:0 14px;white-space:nowrap;cursor:pointer}
button[aria-pressed=true]{background:var(--ink);color:var(--bg);border-color:var(--ink)}
:focus-visible{outline:2px solid var(--link);outline-offset:2px}
summary{cursor:pointer;min-height:44px;display:flex;align-items:center;font-weight:600}summary::before{content:"+";width:22px}details[open]>summary::before{content:"−"}
svg{display:block;width:100%;height:auto}svg.small{display:none}
table{border-collapse:collapse;width:100%;font-size:15px}
th,td{text-align:start;vertical-align:middle;padding:6px 14px 6px 0;border-top:1px solid var(--line)}
thead th{border-top:0;font-weight:600;color:var(--soft)}tbody th{font-weight:600}
.stack tbody tr:not(.odd)>*{color:var(--soft);font-weight:400}.odd td:not(.f){font-weight:500}.odd .soft{font-weight:400}
.light{filter:blur(4px)}
.quiet{border-color:transparent;color:var(--soft)}.quiet:hover{border-color:var(--line)}
.no{display:inline-block;min-width:22px;padding:0 6px;border-radius:11px;background:var(--lit);color:var(--on);box-shadow:0 0 12px var(--glow);font-size:13px;line-height:22px;font-weight:700;text-align:center;margin-right:4px}
ol li>span:first-child{margin-top:1px}
.t{white-space:nowrap;font-variant-numeric:tabular-nums}td:last-child{padding-right:0}td.f{text-align:end}
#bar{position:fixed;inset:auto 0 0;background:var(--bg);border-top:1px solid var(--line);padding:10px 20px}#bar>div{max-width:780px;margin:0 auto;display:flex;gap:12px;align-items:center;justify-content:space-between;flex-wrap:wrap}
textarea{width:100%;font:13px/1.45 ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;color:var(--ink);background:transparent;border:1px solid var(--line);border-radius:10px;padding:8px}
[hidden]{display:none!important}
@media screen and (max-width:700px){main{padding:22px 14px 120px}h1{font-size:28px}ol li{grid-template-columns:18px minmax(0,1fr);padding:14px}ol .do{grid-column:2}svg.big{display:none}svg.small{display:block}
.stack thead{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)}.stack tr{display:block;border-top:1px solid var(--line);padding:8px 0}.stack tbody tr:first-child{border-top:0}.stack th,.stack td{display:block;border:0;padding:1px 0;text-align:start}.stack td.t,.stack tbody th{display:inline-block;margin-right:10px}.stack td:empty{display:none}.stack td[data-is]::before{content:attr(data-is) ": ";color:var(--soft)}}
@page{size:A4;margin:14mm}
@media print{:root{color-scheme:light}button,#bar{display:none!important}body{background:#fff}ol{backdrop-filter:none;background:#fff}main{padding:0;max-width:none}}
"""

SCRIPT = r"""
const bar = document.querySelector('#bar'), count = document.querySelector('#count'), text = document.querySelector('#text'), all = [...document.querySelectorAll('button[data-say]')];
const show = () => {
  const on = all.filter(b => b.ariaPressed === 'true');
  bar.hidden = !on.length; count.textContent = on.length + ' flagged'; text.hidden = true;
  text.value = document.querySelector('#night').textContent + '\n' + on.map(b => b.dataset.say).join('\n');
};
all.forEach(b => { b.hidden = false; b.addEventListener('click', () => {
  const on = b.ariaPressed !== 'true';
  b.parentElement.querySelectorAll('button').forEach(x => { x.ariaPressed = 'false'; });
  b.ariaPressed = String(on); show();
}); });
document.querySelector('#copy').addEventListener('click', async () => {
  try { await navigator.clipboard.writeText(text.value); count.textContent = 'Copied. Now paste it.'; }
  catch { text.hidden = false; text.focus(); text.select(); count.textContent = 'Copy this:'; }
});
"""


def flag(say, label="Flag", about="", more=""):
    return f'<button type="button"{more} hidden aria-pressed="false" data-say="{say}" aria-label="{label}: {about}">{label}</button>'


def page(night):
    here, found = night.here, night.look_at()
    broken = [*night.wrong, *([f"The door broke off while it was writing, {times(night.cut)}. What was cut off lies next to the book."] if night.cut else []), *([] if here else ["Nobody asked for anything in this night. Is the door open?"])]
    title = f"The night to {night.end.day} {night.end:%B %Y}"
    count = collections.Counter(e["how"] for e in here)
    n, told = len(found) + len(broken), {}
    for i, thing in enumerate(found, len(broken) + 1):
        for e in thing["entries"]:
            told.setdefault(e["line"], i)
    number = lambda which: "".join(f'<span class="no">{i}</span>' for i in which)
    things = [f'<li><span class="no">{i}</span><div><b>{text}</b></div></li>' for i, text in enumerate(broken, 1)]
    for i, thing in enumerate(found, len(broken) + 1):
        entries, about = thing["entries"], re.sub("<.*?>|\"", "", thing["say"])
        where = night.place(entries) if entries else f"{thing['about']}, not once"  # it did less than ever
        day = f"{entries[0]['at']:%d %b} " if entries and entries[0]["at"] < night.start else ""
        at = f"{day}{span(entries)}. " if entries else ""
        if thing.get("doubt"):
            settle = lambda how: f"It {'went through' if how == 'done' else 'did not go through'}: {where}. Under the door&#x27;s account, in {clean(night.house)}: python3 front/door.py settle . {entries[0]['who']} {clean(entries[0]['id'])} {how} &quot;a person looked&quot;"
            do = flag(settle("done"), "It did", about) + flag(settle("not-done"), "It didn’t", about)
        else:
            do = flag(f"Not right: {where}.", "Flag", about)
        things.append(f'<li><span class="no">{i}</span><div><b>{thing["say"]}</b><p class="soft">{at}{thing["more"]}</p></div><div class="do">{do}</div></li>')
    if len(night.before) < 3:
        rest = "There aren't three nights yet to compare with."
    else:
        rest = f"{'The rest is' if found else 'All of it is'} as in the {len(night.before)} nights before."
    table = []
    for who in night.agents:
        for action in night.rules["actions"]:
            mine = lambda entries, how: [e for e in entries if (e["who"], e["action"], e["how"]) == (who, action, how)]
            if not any(e["who"] == who and e["action"] == action for e in here):
                continue
            done, usual = mine(here, "done"), night.usual(lambda entries: len(mine(entries, "done")))
            money = night.money(action, done)
            which = sorted({told[e["line"]] for e in here if (e["who"], e["action"]) == (who, action) and e["line"] in told})
            table.append(f"""<tr{' class="odd"' if which else ''}><td class="t">{number(which)}</td><th scope="row">{night.name(who)}</th><td>{night.many(action, len(done))}{f', {night.unit(action, money)}' if money else ''}</td><td data-is="before">{spread(usual) if usual else 'not known'}</td><td data-is="stopped">{len(mine(here, 'stopped'))}</td></tr>""")
    rows = []
    for run in runs(here, told):
        e = run[0]
        odd = told.get(e["line"])
        same = [value for field, value in night.values(e).items() if all(x["given"].get(field) == e["given"][field] for x in run)]
        what, more = (night.what(e), "") if len(run) == 1 else (night.many(e["action"], len(run)), ": ".join(same))
        if len(run) > 1 and night.rules["actions"].get(e["action"], {}).get("read"):
            more = "<br>".join(map(night.what, run))  # nobody has judged these, so each one is shown
        why = night.why(e) if e["said"] else more
        rows.append(f"""<tr{' class="odd"' if odd else ''}><td class="t">{number([odd] if odd else [])}</td><td class="t">{span(run)}</td><td class="t">{night.name(e['who'])}</td><td class="t">{e['how']}</td><td>{what}{f'<br><span class="soft">{why}</span>' if why else ''}</td><td class="f">{flag(f"Not right: {night.place(run)}.", "Flag", f"{night.name(e['who'])}, {span(run)}", ' class="quiet"')}</td></tr>""")
    guard = base64.b64encode(hashlib.sha256(SCRIPT.encode()).digest()).decode()
    return f"""<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; script-src 'sha256-{guard}'">
<title>{title}</title><style>{STYLE}</style></head><body><main>
<div id="first"><h1>{f"{n} thing{'s' * (n > 1)} to look at" if n else 'Nothing to look at'}</h1><p class="soft" id="night">{title}</p>
{f'<ol>{"".join(things)}</ol>' if n else '<br>'}
<p>{count['done']} done, {count['stopped']} stopped, {count['failed']} failed. {rest}</p>
<p class="soft">From the door's book, {night.start:%d %b %H:%M} to {night.end:%d %b %H:%M} UTC. Last entry {f'{night.last:%d %b %H:%M}' if night.last else 'none'}.{'' if broken and night.wrong else ' No line is missing or changed.'}</p></div>
<details><summary>The whole night</summary>
<figure style="margin:8px 0 0"><p class="soft">Each dot is a request. Above the line: done. Below: stopped or failed. Big ring: nobody knows.{' Lit up and with a number: the things above.' if told else ''}</p>{strip(night, 780, told)}{strip(night, 330, told)}</figure>
<h2>Who did what</h2><table class="stack"><thead><tr><th scope="col">No.</th><th scope="col">Agent</th><th scope="col">Done</th><th scope="col">Before</th><th scope="col">Stopped</th></tr></thead><tbody>{''.join(table)}</tbody></table>
<h2>In order</h2><table class="stack"><thead><tr><th scope="col">No.</th><th scope="col">Time</th><th scope="col">Agent</th><th scope="col">Result</th><th scope="col">What, and why not</th><th scope="col">Flag</th></tr></thead><tbody>{''.join(rows)}</tbody></table>
</details></main>
<div id="bar" role="region" aria-label="What you flagged" hidden><div><b id="count" aria-live="polite"></b><button id="copy" type="button">Copy</button><textarea id="text" rows="4" readonly hidden aria-label="What you flagged, to copy"></textarea></div></div>
<script>{SCRIPT}</script></body></html>
"""


if __name__ == "__main__":
    if not 2 <= len(sys.argv) <= 4:
        sys.exit(__doc__)
    house, hours = pathlib.Path(sys.argv[1]).resolve(), int(sys.argv[2]) if len(sys.argv) > 2 else 12
    end = when(sys.argv[3]) if len(sys.argv) > 3 else datetime.datetime.now(datetime.timezone.utc).replace(tzinfo=None, microsecond=0)
    print(page(Night(house / "back", hours, end)))
