---
id: "202612160826-8V6P8G"
title: "Replace data-shaped fixtures and audit source provenance"
status: "DOING"
priority: "high"
owner: "CODER"
revision: 6
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
  - "refactoring-02"
verify:
  - "Run the local source, generated fixture and artifact provenance comparison with verified inputs, review the locations and lengths only, and record the disposition of every material match."
  - "cargo run --locked -p openburseg-source-check"
  - "cargo test --locked --workspace"
  - "cargo test --locked -p openburseg --features graphical --bin openburseg"
  - "cargo test --locked -p openburseg-extractor -- --include-ignored"
  - "python3 tools/test_coverage.py full --offline"
  - "python3 tools/test_coverage.py public --offline"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T08:35:38.088Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "pending"
  updated_at: null
  updated_by: null
  note: null
  attempts: 0
commit: null
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
events:
  -
    type: "status"
    at: "2026-12-16T08:42:01.455Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T09:06:28.686Z"
doc_updated_by: "CODER"
description: "Implement the fixture and provenance requirements in P0 of docs/specs/refactoring-02.md. Derive fixed geometry from grid semantics, validate authored configurable inputs, add data-independent source checks and a transient local comparison audit with synthetic regression cases."
sections:
  Summary: |-
    Replace data-shaped fixtures and audit source provenance

    Implement the fixture and provenance requirements in P0 of docs/specs/refactoring-02.md. Derive fixed geometry from grid semantics, validate authored configurable inputs, add data-independent source checks and a transient local comparison audit with synthetic regression cases.
  Scope: |-
    - In scope: Implement the fixture and provenance requirements in P0 of docs/specs/refactoring-02.md. Derive fixed geometry from grid semantics, validate authored configurable inputs, add data-independent source checks and a transient local comparison audit with synthetic regression cases.
    - Out of scope: unrelated refactors not required for "Replace data-shaped fixtures and audit source provenance".
  Plan: "Derive geometry invariants from axis signs, rotations, and grid dimensions, and exercise configurable authored fields through the same validators as pack loading. Document precisely scoped fixture assertion changes. Add the public provenance check and its regression cases, then run the local literal, fixture-buffer and artifact comparisons without recording inputs. Repeat the clean-build gate with both P0 changes."
  Verify Steps: |-
    1. Prove the data-independent checks recognize forbidden file embeddings, generated includes, binary files and unexplained opaque blocks. Include an invented fragment hidden inside a longer authored buffer in the comparison tests.
    2. Run cargo run --locked -p openburseg-source-check, cargo test --locked --workspace, and cargo test --locked -p openburseg --features graphical --bin openburseg. Preserve unrelated assertions and explain fixture-only directional or routing changes.
    3. Run python3 tools/test_coverage.py public --offline --browser from a clean verification checkout without assets or ROM. Inspect the inventory of the release package and native test executables.
    4. Run cargo test --locked -p openburseg-extractor -- --include-ignored and python3 tools/test_coverage.py full --offline. Audit source literals, generated fixture buffers, and released and test artifacts against verified local resources and ROM using exact and windowed comparisons. Record locations, lengths and dispositions, with no raw data, captures or indices. Resolve every material match before delivery.
    5. Run git diff --check and review the staged path inventory.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    Fixture impact review covered bearing, direction and route outcomes; cardinal spice and wall mask bits; packed shroud traversal; yard callback origins; generated periodic assets; and the sonic selector test. Existing gameplay assertions passed with the new ordinary geometry. The authored sonic fixture now uses spaced tile IDs and its terminal selector assertion follows that input. Adversarial route mutations remain in their named tests.

    The local manifest verified 1614 resources and the ROM revision verified. Scanned 5586 source literals in both numeric byte orders with 122 matched locations. Text matches followed extractor-authored file schemas, fixed labels and input filenames. The four-byte startup RGBA assertion corresponds to an authored color and coincidentally matches three animation resources. Widened numeric representations of unrelated test values and grid offsets accounted for the other short hits.

    The separate fixture run checked 1292 generated buffers. The exact checks and raw window review identified grid-derived compass steps, grid-derived yard candidates and encoding of rotation sense; formatted schema headers and small fixed domain values; and repeating generated tile, map, portrait and padding patterns. Reauthored threshold, spice ordering and periodic-layout data, and independently authored statistics, animation tile and sonic ranges removed longer numeric coincidences. The authored acceptance and malformed periodic tests passed with their respective inputs; the accepted index was read from the local pack.

    The artifact review compared 19 files including both release targets and eight native coverage executables. The 20-byte whole-resource coincidence with campaign territory interior modes consisted entirely of zero padding. The 185-, 62-, and 51-byte numeric spans in both release builds were byte-identical to constants in the macroquad archive. The 47-byte spans came from ttf-parser and the 25-byte spans coincided with dependency constants. Other identified artifact matches were format headers, compiled scalar and small-width constants, or alignment patterns. All local inputs and indexes stayed outside Git and the test reported only locations, lengths and dispositions.

    The first instrumented full attempt finished the native tests but coverage accounting read a campaign test file whose line numbers had moved during the run. The repeated verification ran against a stable source tree.
id_source: "generated"
---
## Summary

Replace data-shaped fixtures and audit source provenance

Implement the fixture and provenance requirements in P0 of docs/specs/refactoring-02.md. Derive fixed geometry from grid semantics, validate authored configurable inputs, add data-independent source checks and a transient local comparison audit with synthetic regression cases.

## Scope

- In scope: Implement the fixture and provenance requirements in P0 of docs/specs/refactoring-02.md. Derive fixed geometry from grid semantics, validate authored configurable inputs, add data-independent source checks and a transient local comparison audit with synthetic regression cases.
- Out of scope: unrelated refactors not required for "Replace data-shaped fixtures and audit source provenance".

## Plan

Derive geometry invariants from axis signs, rotations, and grid dimensions, and exercise configurable authored fields through the same validators as pack loading. Document precisely scoped fixture assertion changes. Add the public provenance check and its regression cases, then run the local literal, fixture-buffer and artifact comparisons without recording inputs. Repeat the clean-build gate with both P0 changes.

## Verify Steps

1. Prove the data-independent checks recognize forbidden file embeddings, generated includes, binary files and unexplained opaque blocks. Include an invented fragment hidden inside a longer authored buffer in the comparison tests.
2. Run cargo run --locked -p openburseg-source-check, cargo test --locked --workspace, and cargo test --locked -p openburseg --features graphical --bin openburseg. Preserve unrelated assertions and explain fixture-only directional or routing changes.
3. Run python3 tools/test_coverage.py public --offline --browser from a clean verification checkout without assets or ROM. Inspect the inventory of the release package and native test executables.
4. Run cargo test --locked -p openburseg-extractor -- --include-ignored and python3 tools/test_coverage.py full --offline. Audit source literals, generated fixture buffers, and released and test artifacts against verified local resources and ROM using exact and windowed comparisons. Record locations, lengths and dispositions, with no raw data, captures or indices. Resolve every material match before delivery.
5. Run git diff --check and review the staged path inventory.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Fixture impact review covered bearing, direction and route outcomes; cardinal spice and wall mask bits; packed shroud traversal; yard callback origins; generated periodic assets; and the sonic selector test. Existing gameplay assertions passed with the new ordinary geometry. The authored sonic fixture now uses spaced tile IDs and its terminal selector assertion follows that input. Adversarial route mutations remain in their named tests.

The local manifest verified 1614 resources and the ROM revision verified. Scanned 5586 source literals in both numeric byte orders with 122 matched locations. Text matches followed extractor-authored file schemas, fixed labels and input filenames. The four-byte startup RGBA assertion corresponds to an authored color and coincidentally matches three animation resources. Widened numeric representations of unrelated test values and grid offsets accounted for the other short hits.

The separate fixture run checked 1292 generated buffers. The exact checks and raw window review identified grid-derived compass steps, grid-derived yard candidates and encoding of rotation sense; formatted schema headers and small fixed domain values; and repeating generated tile, map, portrait and padding patterns. Reauthored threshold, spice ordering and periodic-layout data, and independently authored statistics, animation tile and sonic ranges removed longer numeric coincidences. The authored acceptance and malformed periodic tests passed with their respective inputs; the accepted index was read from the local pack.

The artifact review compared 19 files including both release targets and eight native coverage executables. The 20-byte whole-resource coincidence with campaign territory interior modes consisted entirely of zero padding. The 185-, 62-, and 51-byte numeric spans in both release builds were byte-identical to constants in the macroquad archive. The 47-byte spans came from ttf-parser and the 25-byte spans coincided with dependency constants. Other identified artifact matches were format headers, compiled scalar and small-width constants, or alignment patterns. All local inputs and indexes stayed outside Git and the test reported only locations, lengths and dispositions.

The first instrumented full attempt finished the native tests but coverage accounting read a campaign test file whose line numbers had moved during the run. The repeated verification ran against a stable source tree.
