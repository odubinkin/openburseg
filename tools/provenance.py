#!/usr/bin/env python3
"""Review source provenance in CI and compare against separate local game inputs."""

import argparse
import ast
import base64
from collections import defaultdict
from dataclasses import dataclass
from hashlib import sha256
from pathlib import Path
import re
import struct
import subprocess
import sys

from pack_local import resources


ROOT = Path(__file__).resolve().parents[1]
SCOPE = ("src", "tests", "extractor", "tools", "web", "examples")
BINARY_SUFFIXES = {".4bpp", ".bin", ".emc", ".gen", ".pack", ".png", ".rom", ".smd", ".wasm", ".wav"}
WINDOW = 16
INTEGER = (r"-?(?:0[xX][0-9a-fA-F_]+|0[bB][01_]+|0[oO][0-7_]+|[0-9][0-9_]*)"
           r"(?:[iu](?:8|16|32|64|128|size))?")
COMMA_INTEGER = r"(?:\s*,\s*" + INTEGER + ")"
ARRAY = re.compile(r"\[\s*(" + INTEGER + COMMA_INTEGER + r"{3,})\s*,?\s*\]")
ROW_VALUES = r"\s*" + INTEGER + COMMA_INTEGER + r"*\s*,?\s*"
ROW = r"(?:\(" + ROW_VALUES + r"\)|\[" + ROW_VALUES + r"\])"
NESTED_ARRAY = re.compile(r"\[\s*(" + ROW + r"(?:\s*,\s*" + ROW + r"){2,})\s*,?\s*\]")
TOKEN = re.compile(
    r"(?P<comment>//[^\n]*|/\*.*?\*/|^[ \t]*\#(?:[ \t][^\n]*|[^!\[\n][^\n]*))"
    r'|(?P<raw>(?:br|r)(?P<hashes>#{0,16})"(?P<raw_body>.*?)"(?P=hashes))'
    r"""|(?P<quoted>b?(?P<quote>["'`])(?P<body>(?:\\.|(?!(?P=quote))[^\\\r\n])*)(?P=quote))""",
    re.DOTALL | re.MULTILINE,
)
INCLUDE = re.compile(r"\b(?:include|include_bytes|include_str|include_dir)\s*!\s*[({\[]")
EXPLANATION = re.compile(r"(?:\/\/|#)\s*provenance:\s*\S.{7,}", re.IGNORECASE)
HEX_STRING = re.compile(r"(?:[0-9a-fA-F]{2}){32,}")
BASE64_STRING = re.compile(r"[A-Za-z0-9+/]{96,}={0,2}")


@dataclass(frozen=True)
class Literal:
    line: int
    variants: tuple[bytes, ...]
    needs_review: bool


def inventory():
    output = subprocess.check_output(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--deduplicate",
         "--", *SCOPE],
        cwd=ROOT,
    )
    return [ROOT / Path(name.decode()) for name in output.split(b"\0") if name]


def numeric_literal(text, line):
    values = []
    declared_widths = set()
    hexadecimal = 0
    for token in text.split(","):
        raw = token.strip()
        hexadecimal += "0x" in raw.lower()
        suffix = re.search(r"[iu](8|16|32|64|128|size)$", raw)
        if suffix:
            if suffix[1] != "size":
                declared_widths.add(int(suffix[1]) // 8)
            raw = raw[:suffix.start()]
        digits = raw.replace("_", "")
        has_prefix = digits.lstrip("-").lower().startswith(("0x", "0b", "0o"))
        values.append(int(digits, 0 if has_prefix else 10))
    results = {}
    for width in sorted(declared_widths or {1, 2, 4}):
        limit = 1 << (8 * width)
        if all(-limit // 2 <= value < limit for value in values):
            for order in ("big", "little"):
                data = b"".join((value % limit).to_bytes(width, order) for value in values)
                results[data] = None
    return Literal(line, tuple(results), len(values) >= 16 or hexadecimal >= 8)


def string_literal(token, line):
    body = token["body"] if token["quoted"] else token["raw_body"]
    token_text = token.group()
    try:
        decoded = ast.literal_eval(token_text) if token["quoted"] and token["quote"] != "`" else body
    except (SyntaxError, ValueError):
        decoded = body
    data = decoded if isinstance(decoded, bytes) else decoded.encode()
    variants = [data]
    if HEX_STRING.fullmatch(body):
        variants.append(bytes.fromhex(body))
    elif BASE64_STRING.fullmatch(body) and len(body) % 4 == 0:
        variants.append(base64.b64decode(body, validate=True))
    escapes = body.count("\\x")
    nontext = sum((byte < 32 and byte not in b"\t\n\r") or byte > 126 for byte in data)
    needs_review = any(len(encoded) >= 48 for encoded in variants[1:]) or escapes >= 8 or (
        len(data) >= WINDOW and token_text.startswith(("b\"", "b'", "br")) and nontext >= 4
    )
    return Literal(line, tuple(variants), needs_review)


def source_literals(text):
    literals = []

    def skip(token):
        if not token["comment"]:
            line = text.count("\n", 0, token.start()) + 1
            literals.append(string_literal(token, line))
        return re.sub(r"[^\n]", " ", token.group())

    code = TOKEN.sub(skip, text)
    for array in ARRAY.finditer(code):
        line = code.count("\n", 0, array.start()) + 1
        literals.append(numeric_literal(array[1], line))
    for array in NESTED_ARRAY.finditer(code):
        line = code.count("\n", 0, array.start()) + 1
        numbers = re.findall(INTEGER, array[1])
        literals.append(numeric_literal(",".join(numbers), line))
    return code, literals


def read_source(path):
    if path.is_symlink() or path.suffix.lower() in BINARY_SUFFIXES:
        raise ValueError("linked or binary resource in source inventory")
    contents = path.read_bytes()
    if re.search(rb"[\x00-\x08\x0b\x0c\x0e-\x1f\x7f]", contents):
        raise ValueError("binary resource in source inventory")
    try:
        return contents.decode("utf-8")
    except UnicodeDecodeError as error:
        raise ValueError("binary resource in source inventory") from error


def source_issues(path, text):
    code, literals = source_literals(text)
    includes = (
        [code.count("\n", 0, match.start()) + 1 for match in INCLUDE.finditer(code)]
        if path.suffix == ".rs" else []
    )
    explanations = {
        text.count("\n", 0, token.start()) + 1
        for token in TOKEN.finditer(text) if token["comment"] and EXPLANATION.search(token.group())
    }
    unexplained = {
        literal.line for literal in literals if literal.needs_review
        and explanations.isdisjoint(range(literal.line - 2, literal.line + 1))
    }
    return [(line, "file embedding or generated include") for line in includes] + [
        (line, "opaque literal needs a short provenance explanation") for line in sorted(unexplained)
    ]


def public_check():
    problems = 0
    paths = [path for path in inventory() if path.exists() or path.is_symlink()]
    for path in paths:
        relative = path.relative_to(ROOT)
        try:
            issues = source_issues(relative, read_source(path))
        except ValueError as error:
            issues = [(1, str(error))]
        for line, issue in issues:
            print(f"{relative}:{line}: {issue}", file=sys.stderr)
        problems += len(issues)
    if problems:
        return 1
    print(f"Provenance: {len(paths)} source paths checked without game data.")
    return 0


class ReferenceIndex:
    def __init__(self, references):
        self.references = list(references)
        self.complete = defaultdict(list)
        self.windows = {}
        for index, (name, data) in enumerate(self.references):
            self.complete[data].append(name)
            for offset in range(len(data) - WINDOW + 1):
                self.windows.setdefault(data[offset:offset + WINDOW], (index, offset))

    def matches(self, data):
        for name in self.complete.get(data, ()):
            yield (0, len(data), name, 0, "whole input")
        offset = 0
        while offset <= len(data) - WINDOW:
            found = self.windows.get(data[offset:offset + WINDOW])
            if found is not None:
                item, start = found
                name, reference = self.references[item]
                length = WINDOW
                while (offset + length < len(data) and start + length < len(reference)
                       and data[offset + length] == reference[start + length]):
                    length += 1
                # Skip windows covered by the same byte-for-byte match.
                span = data[offset:offset + length]
                if span == reference[start:start + length]:
                    # Repeating fill bytes and repeated words are still counted;
                    # retain their locations separately from other matches.
                    shape = "repeated fill" if any(
                        all(span[i] == span[i % period] for i in range(period, len(span)))
                        for period in (1, 2, 4)
                    ) else "review"
                    yield (offset, length, name, start, shape)
                offset += length - WINDOW
            offset += 1

    def complete_spans(self, data):
        for resource, names in self.complete.items():
            if not resource:
                continue
            position = data.find(resource)
            if position >= 0:
                disposition = "short resource context" if len(resource) < WINDOW else "whole resource"
                for name in names:
                    yield (position, len(resource), name, 0, disposition)


def local_references(rom, assets):
    expected_digest = re.search(r"(?m)^[0-9a-f]{64}$", (ROOT / "README.md").read_text()).group()
    cartridge = rom.read_bytes()
    if len(cartridge) != 1 << 20 or sha256(cartridge).hexdigest() != expected_digest:
        raise ValueError("local ROM failed revision verification")
    entries = resources(assets)
    # The marker describes the extractor format, not a cartridge resource.
    del entries["asset-format.txt"]
    return ReferenceIndex([("local ROM", cartridge), *entries.items()])


def report_matches(index, label, variants, artifact=False):
    hits = set()
    fills = 0
    for data in variants:
        if artifact:
            hits.update((label, *hit) for hit in index.complete_spans(data))
        for offset, length, name, start, disposition in index.matches(data):
            if disposition == "repeated fill":
                fills += 1
                continue
            hits.add((label, offset, length, name, start, disposition))
    for path, offset, length, name, start, disposition in sorted(hits):
        print(f"{path}+{offset}\t{length} bytes\t{name}+{start}\t{disposition}")
    return len(hits), fills


def audit_source(index, artifacts):
    hits, fills, literals = 0, 0, 0
    for path in inventory():
        if not path.exists():
            continue
        _, candidates = source_literals(read_source(path))
        for candidate in candidates:
            variants = (data for data in candidate.variants if len(data) >= 4)
            matched, repeated = report_matches(
                index, f"{path.relative_to(ROOT)}:{candidate.line}", variants
            )
            literals += 1
            hits += matched
            fills += repeated
    for path in artifacts:
        matched, repeated = report_matches(index, str(path), [path.read_bytes()], artifact=True)
        hits += matched
        fills += repeated
    print(f"Local audit: {literals} literals, {len(artifacts)} artifacts, "
          f"{hits} review hits, {fills} repeating-fill windows.")


def audit_fixtures(index, stream):
    hits, fills, checked = 0, 0, 0
    while header := stream.read(8):
        name_length, length = struct.unpack("<II", header)
        label = stream.read(name_length).decode()
        data = stream.read(length)
        if len(data) != length:
            raise ValueError("truncated fixture audit stream")
        matched, repeated = report_matches(index, label, [data])
        hits += matched
        fills += repeated
        checked += 1
    print(f"Local fixture audit: {checked} buffers, {hits} review hits, {fills} repeating-fill windows.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    subcommands = parser.add_subparsers(dest="mode", required=True)
    subcommands.add_parser("public")
    for mode in ("local", "fixtures"):
        command = subcommands.add_parser(mode)
        command.add_argument("--rom", type=Path, required=True)
        command.add_argument("--assets", type=Path, default=ROOT / "assets")
        if mode == "local":
            command.add_argument("--artifact", type=Path, action="append", default=[])
    args = parser.parse_args()
    if args.mode == "public":
        return public_check()
    try:
        index = local_references(args.rom, args.assets)
        if args.mode == "local":
            audit_source(index, args.artifact)
        else:
            audit_fixtures(index, sys.stdin.buffer)
    except (OSError, ValueError, struct.error) as error:
        parser.error(str(error))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
