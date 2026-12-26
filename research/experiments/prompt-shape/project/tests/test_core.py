from ledger.core import format_report, monthly_totals, parse_amount


def test_plain_amount():
    assert parse_amount("1,234.50") == 1234.50


def test_totals_by_month():
    rows = [{"date": "2026-01-03", "customer": "a", "amount": parse_amount("10.00")},
            {"date": "2026-02-01", "customer": "b", "amount": parse_amount("5.25")},
            {"date": "2026-01-09", "customer": "a", "amount": parse_amount("2.50")}]
    assert monthly_totals(rows) == {"2026-01": 12.50, "2026-02": 5.25}


def test_report_layout():
    assert format_report({"2026-01": 1234.5}) == "month   | total\n2026-01 | 1,234.50\n"
