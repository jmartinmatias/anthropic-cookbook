"""Read payment exports and total them by month."""
import csv


def parse_amount(text):
    text = text.strip().replace(",", "")
    text = text.replace("(", "").replace(")", "")
    return float(text)


def load(path):
    rows = []
    with open(path, newline="") as f:
        for r in csv.DictReader(f):
            rows.append({"date": r["date"], "customer": r["customer"], "amount": parse_amount(r["amount"])})
    return rows


def monthly_totals(rows):
    months = []
    for r in rows:
        m = r["date"][:7]
        if m not in months:
            months.append(m)
    totals = {}
    for m in sorted(months):
        total = 0.0
        for r in rows:
            if r["date"][:7] == m:
                total = total + r["amount"]
        totals[m] = total
    return totals


def format_report(totals):
    lines = ["month   | total"]
    for m, t in totals.items():
        lines.append(f"{m} | {t:,.2f}")
    return "\n".join(lines) + "\n"
