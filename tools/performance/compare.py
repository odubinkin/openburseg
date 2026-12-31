"""Strict ordered comparison for performance input stream version 1."""
import re
from itertools import zip_longest

RENDER = "Idle Scroll Combat Hud Radar Fade Fit Resize Classic Hidden Partial Open".split()
SIM = "S1idle S1mid S1cap S2 S3 S4normal S4fast".split()


def expected():
    for name in SIM:
        for tick in range(1, 1 + (90000 if name == "S3" else 240)):
            yield name, tick, ("seats" if name.startswith("S4") else "rng state events")
    for tick in range(1, 121):
        yield "campaign", tick, "tick state events classic extended"
    for name in RENDER:
        for frame in range(1, 37):
            for _ in range(2):
                yield name, frame, "pixels"


def parse(log, layout=None):
    lines = (line.split("perf ", 1)[1] for line in log.splitlines() if "perf " in line)
    records = []
    for spec, line in zip_longest(expected() if layout is None else layout, lines):
        if not spec or not line:
            raise ValueError(f"Missing or extra observation at {spec}: {line}")
        name, index, keys = spec
        work, number, *fields = line.split()
        if (work, number) != (name, str(index)) or len(fields) != len(keys.split()):
            raise ValueError(f"Expected {spec}, got {line}")
        for key, field in zip(keys.split(), fields):
            pattern = r"[0-9]+" if key == "tick" else r"[0-9a-f]{64}"
            if not re.fullmatch(key + "=" + pattern, field):
                raise ValueError(f"Invalid {key} at {work} {number}")
        records.append(line)
    return records


def compare(reference, candidate):
    if not reference or not candidate:
        raise ValueError("Empty trace")
    for i, (a, b) in enumerate(zip_longest(reference, candidate), 1):
        if a != b:
            raise ValueError(f"First difference at observation {i}: {a} vs {b}")


def edge_layout():
    for step in range(1, 4):
        yield "retry", step, "state events rng"
    for name in ("Hidden", "Partial", "Open"):
        for frame in range(1, 37):
            for _ in range(2):
                yield name, frame, "pixels"
