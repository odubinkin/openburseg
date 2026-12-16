import base64
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from provenance import ROOT, ReferenceIndex, read_source, source_issues, source_literals


class ProvenanceTests(unittest.TestCase):
    def test_flags_embedded_files_and_generated_includes(self):
        source = "\n".join([
            'let ordinary = "include_bytes!(a comment example)";',
            '// include_str!("a comment");',
            'let hidden = std::include_bytes!("private.bin");',
            'include!(concat!(env!("OUT_DIR"), "/generated.rs"));',
        ])
        issues = source_issues(Path("example.rs"), source)
        self.assertEqual([line for line, _ in issues], [3, 4])

    def test_requires_an_explanation_for_an_opaque_literal(self):
        content = ", ".join(f"0x{(i * 31 + 9) % 256:02x}" for i in range(20))
        source = f"let invented = [{content}];"
        self.assertEqual([line for line, _ in source_issues(Path("example.js"), source)], [1])
        explained = "// provenance: Constructed values for the synthetic range test.\n" + source
        self.assertEqual(source_issues(Path("example.js"), explained), [])
        fake = 'let note = "// provenance: This is string content.";\n' + source
        self.assertEqual([line for line, _ in source_issues(Path("example.js"), fake)], [2])
        encoded = base64.b64encode(bytes(range(84))).decode()
        self.assertTrue(source_issues(Path("example.js"), f'const invented = "{encoded}";'))
        rows = ", ".join(f"({i}, {i * 5}, {i * 7})" for i in range(6))
        self.assertTrue(source_issues(Path("example.rs"), f"let nested = [{rows}];"))

    def test_flags_binary_content_even_with_a_text_suffix(self):
        scratch = ROOT / "target"
        scratch.mkdir(exist_ok=True)
        with TemporaryDirectory(dir=scratch) as directory:
            path = Path(directory) / "example.txt"
            path.write_bytes(bytes(range(32)))
            with self.assertRaisesRegex(ValueError, "binary resource"):
                read_source(path)

    def test_finds_a_fragment_inside_a_larger_buffer_and_a_short_resource(self):
        fragment = bytes((31 * i + 73) % 256 for i in range(19))
        index = ReferenceIndex([("invented", b"origin" + fragment + b"end"),
                                ("short", b"pair")])
        self.assertIn((4, len(fragment), "invented", 6, "review"),
                      list(index.matches(b"head" + fragment + b"tail")))
        self.assertIn((0, 4, "short", 0, "whole input"), list(index.matches(b"pair")))
        self.assertIn((5, 4, "short", 0, "short resource context"),
                      list(index.complete_spans(b"head pair tail")))

    def test_serializes_typed_numeric_arrays_in_both_byte_orders(self):
        _, literals = source_literals("let numbers = [0x3344_u16, 146, -7, 0x2510];")
        self.assertEqual(
            literals[0].variants,
            (
                # provenance: Two expected encodings of the four invented words above.
                b"\x33\x44\x00\x92\xff\xf9\x25\x10",
                b"\x44\x33\x92\x00\xf9\xff\x10\x25",
            ),
        )


if __name__ == "__main__":
    unittest.main()
