"""List the customers in an export."""


def unique_customers(rows):
    seen = []
    for r in rows:
        name = r["customer"]
        if name.lower() not in seen:
            seen.append(name)
    return seen
