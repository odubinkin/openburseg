"""Summarize warmed samples and separate instrumented runs. Units are microseconds."""
from collections import defaultdict
import json
import math
import re
from statistics import median
from compare import RENDER, SIM
from run import CACHE, DEV, commit


def rows(rev, target):
    root = CACHE / rev
    data = defaultdict(lambda: defaultdict(list))
    metrics = {}
    for line in (root / "time" / f"{target}-0.log").read_text().splitlines():
        result = re.search(r"(times|intervals) (\w+) (\d+) (\[.*\])", line)
        if result:
            kind, name, run, values = result.groups()
            scale = 1000 if kind == "intervals" else 1
            data[name][int(run)].extend(x * scale for x in json.loads(values))
    for line in (root / "count" / f"{target}-0.log").read_text().splitlines():
        result = re.search(r"(stats|copies|audit profile) (\w+) (.*)", line)
        if result:
            _, name, values = result.groups()
            metrics.setdefault(name, {}).update(dict(re.findall(r"(\w+)=(\d+)\b", values)))
    for name in SIM + RENDER:
        n = 90000 if name == "S3" else 240 if name in SIM else 36
        if set(data[name]) != set(range(1,6)) or any(len(x)!=n for x in data[name].values()):
            raise ValueError(f"Incomplete samples for {name}")
        runs = list(data[name].values())
        windows = [(name, runs)]
        if name == "S3":
            windows.extend((f"S3-{start}", [x[start:start+10000] for x in runs])
                           for start in (0,40000,80000))
        for key, samples in windows:
            values = sorted(x for run in samples for x in run)
            means = [sum(run)/len(run) for run in samples]
            deadline = 1e6/60 if name in RENDER else 16000 if name=="S4fast" else 20000
            counts = metrics[name]
            yield key, (len(values), median(values), min(means), max(means),
                        values[math.ceil(.95*len(values))-1], values[math.ceil(.99*len(values))-1],
                        sum(x>deadline for x in values), median(means)), counts


if __name__ == "__main__":
    import sys
    rev = commit(sys.argv[1]) if len(sys.argv)>1 else DEV
    for target in ["native","web"]:
        print(f"### {target} {rev[:10]}\n")
        print("| Input | N | p50 | Mean range | p95 | p99 | Late | Median mean | Operations |")
        print("|---|---:|---:|---:|---:|---:|---:|---:|---|")
        for name, numbers, counts in rows(rev, target):
            n,p50,lo,hi,p95,p99,late,mean=numbers
            keys = ("lookups atlas_hits terrain peak_bytes uploads" if name in RENDER
                    else "visits clones allocs script terrain empty sight")
            ops = " ".join(counts[k] for k in keys.split()) if "-" not in name else "see S3"
            print(f"| {name} | {n} | {p50:.1f} | {lo:.1f}–{hi:.1f} | {p95:.1f} | {p99:.1f} | {late} | {mean:.2f} | {ops} |")
        print()


def renderer(rev, target):
    timings = defaultdict(list)
    path = CACHE / rev / "time" / f"{target}-0.log"
    for line in path.read_text().splitlines():
        match = re.search(r"audit profile (\w+) run=\d+ (.*)", line)
        if match:
            name, data = match.groups()
            fields = dict(re.findall(r"(\w+)=([0-9.]+)", data))
            timings[name].append([float(fields[k]) for k in
                                  ("prep_ms", "configure_ms", "layers_ms", "filtering_ms", "submit_ms", "hz")])
    for name in RENDER:
        if len(timings[name]) != 5:
            raise ValueError(f"Incomplete renderer runs for {name}")
        yield name, [median(column) for column in zip(*timings[name])]
