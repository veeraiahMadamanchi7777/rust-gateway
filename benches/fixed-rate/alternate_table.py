"""Summarise alternate.sh: per setup, each build's runs (req/s), median,
mean and spread, and B against A. Usage: alternate_table.py <dir> [A label] [B label]"""
import json
import statistics
import sys
from pathlib import Path

out = Path(sys.argv[1])
names = {"A": sys.argv[2] if len(sys.argv) > 2 else "A", "B": sys.argv[3] if len(sys.argv) > 3 else "B"}
runs = {}
for path in sorted(out.glob("*.json")):
    build, round_, setup = path.stem.split("-", 2)
    text = path.read_text()
    if not text.strip():
        continue  # a run still being written
    rate = json.loads(text)["summary"]["requestsPerSec"]
    runs.setdefault(setup, {}).setdefault(build, []).append((int(round_), rate))

print(f"| Setup | Build | Runs (req/s, by round) | Median | Mean | Stdev | B / A (median) |")
print("|---|---|---|---|---|---|---|")
for setup in ("pass", "keyquota", "keyquota-redis"):
    medians = {}
    for build in ("A", "B"):
        values = [rate for _, rate in sorted(runs.get(setup, {}).get(build, []))]
        if not values:
            continue
        medians[build] = statistics.median(values)
        listed = ", ".join(str(round(v)) for v in values)
        ratio = ""
        if build == "B" and "A" in medians:
            ratio = f"{medians['B'] / medians['A']:.3f}"
        stdev = statistics.stdev(values) if len(values) > 1 else 0
        print(f"| {setup} | {names[build]} | {listed} | {medians[build]:.0f} | "
              f"{statistics.mean(values):.0f} | {stdev:.0f} | {ratio} |")
