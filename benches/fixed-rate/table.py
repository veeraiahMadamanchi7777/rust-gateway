"""Turn the raw oha and /proc readings of run.sh into a Markdown table.

usage: table.py <raw-dir> <seconds>
Added latency is the gateway's percentile minus the backend's percentile
at the same rate (both measured by oha with latency correction).
"""
import json
import pathlib
import sys

ORDER = ["direct", "pass", "chain", "keyquota", "keyquota-redis"]
LABEL = {
    "direct": "Backend called directly",
    "pass": "Pass-through",
    "chain": "Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage)",
    "keyquota": "VerifyAPIKey + Quota (memory)",
    "keyquota-redis": "VerifyAPIKey + Quota (Redis, Distributed + Synchronous)",
}


def read(raw, name, rate):
    oha = json.loads((raw / f"{name}-{rate}.json").read_text())
    proc = json.loads((raw / f"{name}-{rate}.proc.json").read_text())
    return oha, proc


def ms(oha, p):
    value = oha["latencyPercentiles"][f"p{p}"]
    return None if value is None else value * 1000


def statuses(oha):
    codes = oha.get("statusCodeDistribution", {})
    other = sum(n for code, n in codes.items() if code != "200")
    return codes.get("200", 0), other


def cpu(proc, seconds):
    return proc["cpu_ticks"] / proc["clk_tck"] / seconds


def fmt(value, digits=2):
    return "-" if value is None else f"{value:.{digits}f}"


def rates(raw):
    found = {p.stem.split("-")[-1] for p in raw.glob("direct-*.json") if ".proc" not in p.name}
    return sorted((r for r in found if r != "max"), key=int)


def gateway_use(name, proc, seconds, memory):
    """CPU in cores and memory in MB of the gateway; dashes for the backend."""
    if name == "direct":
        return "-", "-"
    return fmt(cpu(proc, seconds)), f"{proc[memory] / 1024:.0f}"


def fixed_rate_rows(raw, seconds):
    yield ("| Setup | Rate (req/s) | Achieved | p50 | p90 | p99 | Added p50 | Added p90 "
           "| Added p99 | Non-200 | Gateway CPU (cores) | Gateway RSS (MB) |")
    yield "|---|---|---|---|---|---|---|---|---|---|---|---|"
    for rate in rates(raw):
        base, _ = read(raw, "direct", rate)
        for name in ORDER:
            oha, proc = read(raw, name, rate)
            latency = [ms(oha, q) for q in (50, 90, 99)]
            added = ["-"] * 3
            if name != "direct":
                added = [fmt(v - ms(base, q)) for v, q in zip(latency, (50, 90, 99))]
            _, other = statuses(oha)
            used, rss = gateway_use(name, proc, seconds, "rss_kb")
            cells = [LABEL[name], rate, f"{oha['summary']['requestsPerSec']:.0f}"]
            cells += [fmt(v) for v in latency] + added + [other, used, rss]
            yield "| " + " | ".join(str(c) for c in cells) + " |"


def max_rows(raw, seconds):
    yield "| Setup | Max req/s | p50 | p99 | Non-200 | Gateway CPU (cores) | Gateway peak RSS (MB) |"
    yield "|---|---|---|---|---|---|---|"
    for name in ORDER:
        oha, proc = read(raw, name, "max")
        _, other = statuses(oha)
        used, peak = gateway_use(name, proc, seconds, "hwm_kb")
        cells = [LABEL[name], f"{oha['summary']['requestsPerSec']:.0f}"]
        cells += [fmt(ms(oha, 50)), fmt(ms(oha, 99)), other, used, peak]
        yield "| " + " | ".join(str(c) for c in cells) + " |"


def main():
    raw, seconds = pathlib.Path(sys.argv[1]), float(sys.argv[2])
    print(f"## Fixed rate ({seconds:.0f} s per run, 64 connections, latency in ms)\n")
    print("\n".join(fixed_rate_rows(raw, seconds)))
    print(f"\n## Maximum throughput ({seconds:.0f} s per run, 100 connections)\n")
    print("\n".join(max_rows(raw, seconds)))


main()
