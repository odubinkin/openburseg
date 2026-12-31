import hashlib
import unittest

from compare import compare, parse


class Divergence(unittest.TestCase):
    layout = [("S2", n, "rng") for n in range(1, 4)] + [("Idle", 1, "pixels")] * 2

    def stream(self, change=None):
        lines = []
        for i, (work, tick, field) in enumerate(self.layout):
            value = bytearray(4)
            if i == change:
                value[1] ^= 1
            lines.append(f"perf {work} {tick} {field}={hashlib.blake2s(value).hexdigest()}")
        return lines

    def read(self, lines):
        return parse("\n".join(lines), self.layout)

    def test_transient_rng_and_single_pixel(self):
        reference = self.read(self.stream())
        compare(reference, self.read(self.stream()))
        for index in (1, 3):
            with self.assertRaisesRegex(ValueError, f"observation {index+1}"):
                compare(reference, self.read(self.stream(index)))

    def test_missing_repeat_empty_extra_and_reordered(self):
        lines = self.stream()
        for invalid in [[], lines[:-1], lines + lines[-1:], lines[::-1]]:
            with self.assertRaises(ValueError):
                self.read(invalid)
