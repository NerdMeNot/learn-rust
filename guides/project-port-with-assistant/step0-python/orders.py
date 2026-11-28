"""Summarise a CSV of orders: one line per customer, biggest spender first."""
import csv
import sys
from collections import defaultdict

REQUIRED = ["customer", "item", "quantity", "unit_price"]
NAME_WIDTH = 14


def read_rows(path):
    """Return (line number, row) pairs. An empty file has no rows."""
    with open(path, newline="", encoding="utf-8") as f:
        reader = csv.DictReader(f)
        if reader.fieldnames is None:
            return []
        missing = [c for c in REQUIRED if c not in reader.fieldnames]
        if missing:
            raise ValueError("missing column(s): " + ", ".join(missing))
        return [(reader.line_num, row) for row in reader]


def summarise(rows):
    summary = defaultdict(lambda: {"orders": 0, "items": 0, "total": 0.0})
    skipped = 0
    for line, row in rows:
        if (row.get("status") or "").strip().lower() == "cancelled":
            continue
        try:
            quantity = int(row["quantity"])
            price = float(row["unit_price"])
        except (TypeError, ValueError):
            print(f"warning: line {line}: skipped", file=sys.stderr)
            skipped += 1
            continue
        customer = row["customer"].strip()
        summary[customer]["orders"] += 1
        summary[customer]["items"] += quantity
        summary[customer]["total"] += quantity * price
    return summary, skipped


def print_report(summary, skipped):
    if not summary:
        print("no orders")
        return
    print(f"{'customer':<{NAME_WIDTH}} {'orders':>6} {'items':>6} {'total':>10}")
    ranked = sorted(summary.items(), key=lambda kv: -kv[1]["total"])
    for name, s in ranked:
        print(f"{name[:NAME_WIDTH]:<{NAME_WIDTH}} {s['orders']:>6} {s['items']:>6} {s['total']:>10.2f}")
    grand = sum(s["total"] for s in summary.values())
    orders = sum(s["orders"] for s in summary.values())
    print(f"{orders} orders, {grand:.2f} in total")
    if skipped:
        print(f"{skipped} row(s) skipped")


def main(argv):
    if len(argv) != 2:
        print("usage: orders.py FILE", file=sys.stderr)
        return 2
    path = argv[1]
    try:
        rows = read_rows(path)
    except OSError as e:
        print(f"error: cannot read {path}: {e.strerror}", file=sys.stderr)
        return 1
    except ValueError as e:
        print(f"error: {path}: {e}", file=sys.stderr)
        return 1
    summary, skipped = summarise(rows)
    print_report(summary, skipped)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
