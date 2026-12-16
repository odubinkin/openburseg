---
id: "202612160826-8V6P8G"
title: "Replace data-shaped fixtures and audit source provenance"
result_summary: "Replaced data-shaped fixtures and verified source, generated data and application provenance"
status: "DONE"
priority: "high"
owner: "CODER"
revision: 9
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
  state: "ok"
  updated_at: "2026-12-16T09:13:31.014Z"
  updated_by: "CODER"
  note: "Passed the locked source checker, Rust workspace, graphical host and extractor including ignored tests. Public --browser passed from a clean Git snapshot without assets or ROM alongside a native release build and the data-free WASM build. The local source audit compared 5586 literals, the separate generated fixture audit compared 1292 buffers, and the release and test inventory audit compared 19 files. Reviewed the material location groups against independent geometry, authenticated local inputs, source format schemas and exact constants found in dependency archives. Full offline coverage passed on the stable revision with 684 library tests, 81 native host tests, Chromium file retry, live camera input and FM/PCM playback. Five data-free provenance regression tests and git diff --check passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T09:13:31.513Z"
  updated_by: "EVALUATOR"
  note: "The data boundary and semantic fixtures passed public, full and separate provenance checks."
  evaluated_sha: "8defa9c607f1a2cf804abf3bdf5e0c666a50c174"
  blueprint_digest: "7732919ddaa0696c7f0827f1d50dcb75acb5d7154781947ebef67a8a00c8a2ba"
  evidence_refs:
    - ".agentplane/tasks/202612160826-8V6P8G/README.md"
    - ".agentplane/tasks/202612160826-8V6P8G/quality/20261216-091331513-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160826-8V6P8G/quality/20261216-091331513-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160826-8V6P8G/quality/20261216-091331513-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160826-8V6P8G/blueprint/resolved-snapshot.json"
    - "python3 -B tools/provenance.py public"
    - "python3 tools/test_coverage.py full --offline"
  findings:
    - "Authored geometry is validated through the same boundaries as local assets. The clean release and test inventory has no confirmed copied game fragment, with matching geometry, format headers, independently generated fixtures and linked third-party constants reviewed in context."
commit:
  hash: "8defa9c607f1a2cf804abf3bdf5e0c666a50c174"
  message: "🧩 8V6P8G code: validate authored geometry and audit data provenance"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: authored geometry, the provenance checks and the separate local audit passed with clean native and browser builds."
events:
  -
    type: "status"
    at: "2026-12-16T08:42:01.455Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T09:13:31.014Z"
    author: "CODER"
    state: "ok"
    note: "Passed the locked source checker, Rust workspace, graphical host and extractor including ignored tests. Public --browser passed from a clean Git snapshot without assets or ROM alongside a native release build and the data-free WASM build. The local source audit compared 5586 literals, the separate generated fixture audit compared 1292 buffers, and the release and test inventory audit compared 19 files. Reviewed the material location groups against independent geometry, authenticated local inputs, source format schemas and exact constants found in dependency archives. Full offline coverage passed on the stable revision with 684 library tests, 81 native host tests, Chromium file retry, live camera input and FM/PCM playback. Five data-free provenance regression tests and git diff --check passed."
  -
    type: "status"
    at: "2026-12-16T09:13:34.685Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: authored geometry, the provenance checks and the separate local audit passed with clean native and browser builds."
doc_version: 3
doc_updated_at: "2026-12-16T09:13:34.685Z"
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
    ### 2026-12-16T09:13:31.014Z — VERIFY — ok

    By: CODER

    Note: Passed the locked source checker, Rust workspace, graphical host and extractor including ignored tests. Public --browser passed from a clean Git snapshot without assets or ROM alongside a native release build and the data-free WASM build. The local source audit compared 5586 literals, the separate generated fixture audit compared 1292 buffers, and the release and test inventory audit compared 19 files. Reviewed the material location groups against independent geometry, authenticated local inputs, source format schemas and exact constants found in dependency archives. Full offline coverage passed on the stable revision with 684 library tests, 81 native host tests, Chromium file retry, live camera input and FM/PCM playback. Five data-free provenance regression tests and git diff --check passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T09:06:28.686Z, excerpt_hash=sha256:7906ee37d883ff79483d18b3530c5f311889781367bdf3dc8138deecb0aacef2

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160826-8V6P8G/blueprint/resolved-snapshot.json
    - old_digest: 7732919ddaa0696c7f0827f1d50dcb75acb5d7154781947ebef67a8a00c8a2ba
    - current_digest: 7732919ddaa0696c7f0827f1d50dcb75acb5d7154781947ebef67a8a00c8a2ba
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160826-8V6P8G

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160826-8V6P8G
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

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
### 2026-12-16T09:13:31.014Z — VERIFY — ok

By: CODER

Note: Passed the locked source checker, Rust workspace, graphical host and extractor including ignored tests. Public --browser passed from a clean Git snapshot without assets or ROM alongside a native release build and the data-free WASM build. The local source audit compared 5586 literals, the separate generated fixture audit compared 1292 buffers, and the release and test inventory audit compared 19 files. Reviewed the material location groups against independent geometry, authenticated local inputs, source format schemas and exact constants found in dependency archives. Full offline coverage passed on the stable revision with 684 library tests, 81 native host tests, Chromium file retry, live camera input and FM/PCM playback. Five data-free provenance regression tests and git diff --check passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T09:06:28.686Z, excerpt_hash=sha256:7906ee37d883ff79483d18b3530c5f311889781367bdf3dc8138deecb0aacef2

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160826-8V6P8G/blueprint/resolved-snapshot.json
- old_digest: 7732919ddaa0696c7f0827f1d50dcb75acb5d7154781947ebef67a8a00c8a2ba
- current_digest: 7732919ddaa0696c7f0827f1d50dcb75acb5d7154781947ebef67a8a00c8a2ba
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160826-8V6P8G

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160826-8V6P8G
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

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
