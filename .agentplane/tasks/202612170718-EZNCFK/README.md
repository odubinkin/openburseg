---
id: "202612170718-EZNCFK"
title: "Qualify and review the battlefield refactoring"
result_summary: "Qualified the battlefield output and recovery on Apple M1 and Chromium WASM, with controlled recovery and headless browser limits recorded."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on:
  - "202612170718-BN1SEF"
  - "202612170718-YWX1S1"
tags:
  - "code"
verify:
  - "cargo build --locked --offline --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown"
  - "cargo run --locked --offline --release --features graphical,test-support --example render_audit"
  - "cargo test --locked --offline --features graphical,test-support --example render_audit"
  - "cargo test --locked --offline -p openburseg --lib presentation::live::"
  - "cargo test --locked --offline -p openburseg --lib scheduler::replay_tests"
  - "git diff --check"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T07:18:42.765Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T09:38:06.036Z"
  updated_by: "CODER"
  note: "Verified: native and browser parity, display matrix, retained recovery and source data boundary."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T09:38:11.623Z"
  updated_by: "EVALUATOR"
  note: "Qualified native and browser rendering with the declared pairing and window matrix."
  evaluated_sha: "a5762afb258984be7f990e91077ff0a761bb59a0"
  blueprint_digest: "571bb2f97b333f4014e0b8a559e5b949b402e07bf735521859c7854d63b17d83"
  evidence_refs:
    - ".agentplane/tasks/202612170718-EZNCFK/README.md"
    - ".agentplane/tasks/202612170718-EZNCFK/quality/20261217-093811623-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612170718-EZNCFK/quality/20261217-093811623-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612170718-EZNCFK/quality/20261217-093811623-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612170718-EZNCFK/blueprint/resolved-snapshot.json"
    - "docs/render-audit.md"
  findings:
    - "The reviewed ownership-marker and local snapshot regressions now pass, and the authored evidence excludes local asset data."
commit:
  hash: "a5762afb258984be7f990e91077ff0a761bb59a0"
  message: "✨ EZNCFK code: qualify and review the battlefield render paths"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: completed the native and Chromium audits, inspected the refactor, fixed the review regressions, and passed the source provenance boundary."
events:
  -
    type: "status"
    at: "2026-12-17T08:46:54.396Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-17T09:38:06.036Z"
    author: "CODER"
    state: "ok"
    note: "Verified: native and browser parity, display matrix, retained recovery and source data boundary."
  -
    type: "status"
    at: "2026-12-17T09:38:16.817Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: completed the native and Chromium audits, inspected the refactor, fixed the review regressions, and passed the source provenance boundary."
doc_version: 3
doc_updated_at: "2026-12-17T09:38:16.818Z"
doc_updated_by: "CODER"
description: "Refactoring 04 block 08. Run desktop and WASM qualifications, semantic replay and provenance, document aggregate evidence and limitations, and fix significant review findings."
sections:
  Summary: "Refactoring 04 block 08. Run desktop and WASM qualifications, semantic replay and provenance, document aggregate evidence and limitations, and fix significant review findings."
  Scope: "release audit tools, qualification report, source provenance, and implementation or test files implicated by unresolved scoped review findings. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit."
  Plan: "Run WASM in the intercepted browser launcher, record actual backend and separation from desktop. Exercise window sizes, DPI, zoom, UI scale, fallback, effect and fault conditions. Report exact revisions, scope, counts and remaining configuration limitations. Review staged content before any commit."
  Verify Steps: |-
    Run WASM in the intercepted browser launcher, record actual backend and separation from desktop. Exercise window sizes, DPI, zoom, UI scale, fallback, effect and fault conditions. Report exact revisions, scope, counts and remaining configuration limitations. Review staged content before any commit.

    - `cargo test --locked --offline -p openburseg --lib scheduler::replay_tests`
    - `cargo test --locked --offline -p openburseg --lib presentation::live::`
    - `cargo test --locked --offline --features graphical,test-support --example render_audit`
    - `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
    - `cargo build --locked --offline --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown`
    - `python3 -B tools/provenance.py public`
    - `git diff --check`
  Verification: |-
    Passed the full offline workspace suite with graphical and test-support features (787 passed), all eight replay cases, the live presentation suite, the graphical audit example, and both source provenance checks. Native Apple M1 and Chromium WASM on ANGLE SwiftShader each completed the authored audit, including 240 paired observations overall, 42 device projection configurations, 816 campaign battlefield observations and 126 full rebuild comparisons per platform. The local pack passed 120 paired observations with the in-memory save round trip. Evidence and measured limits are recorded in docs/render-audit.md.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T09:38:06.036Z — VERIFY — ok

    By: CODER

    Note: Verified: native and browser parity, display matrix, retained recovery and source data boundary.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T09:38:05.675Z, excerpt_hash=sha256:2babd79445bf496485b30ccfdc1863c89d3744377c806ebe95c867192a283287

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170718-EZNCFK/blueprint/resolved-snapshot.json
    - old_digest: 571bb2f97b333f4014e0b8a559e5b949b402e07bf735521859c7854d63b17d83
    - current_digest: 571bb2f97b333f4014e0b8a559e5b949b402e07bf735521859c7854d63b17d83
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170718-EZNCFK

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612170718-EZNCFK
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files."
  Findings: "Review reproduced a missing radar tile when an ownership marker surrounded the last valid source cell and rejected local snapshots when the audit overrode mission ending flags. The tile probe now checks all four marker tiles, and gameplay configuration stays intact. A fractional nearest-sample boundary observed on SwiftShader is covered only within reported subpixel precision. Native device recovery was tested through controlled target release, and the browser was tested on SwiftShader."
id_source: "generated"
---
## Summary

Refactoring 04 block 08. Run desktop and WASM qualifications, semantic replay and provenance, document aggregate evidence and limitations, and fix significant review findings.

## Scope

release audit tools, qualification report, source provenance, and implementation or test files implicated by unresolved scoped review findings. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit.

## Plan

Run WASM in the intercepted browser launcher, record actual backend and separation from desktop. Exercise window sizes, DPI, zoom, UI scale, fallback, effect and fault conditions. Report exact revisions, scope, counts and remaining configuration limitations. Review staged content before any commit.

## Verify Steps

Run WASM in the intercepted browser launcher, record actual backend and separation from desktop. Exercise window sizes, DPI, zoom, UI scale, fallback, effect and fault conditions. Report exact revisions, scope, counts and remaining configuration limitations. Review staged content before any commit.

- `cargo test --locked --offline -p openburseg --lib scheduler::replay_tests`
- `cargo test --locked --offline -p openburseg --lib presentation::live::`
- `cargo test --locked --offline --features graphical,test-support --example render_audit`
- `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
- `cargo build --locked --offline --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown`
- `python3 -B tools/provenance.py public`
- `git diff --check`

## Verification

Passed the full offline workspace suite with graphical and test-support features (787 passed), all eight replay cases, the live presentation suite, the graphical audit example, and both source provenance checks. Native Apple M1 and Chromium WASM on ANGLE SwiftShader each completed the authored audit, including 240 paired observations overall, 42 device projection configurations, 816 campaign battlefield observations and 126 full rebuild comparisons per platform. The local pack passed 120 paired observations with the in-memory save round trip. Evidence and measured limits are recorded in docs/render-audit.md.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T09:38:06.036Z — VERIFY — ok

By: CODER

Note: Verified: native and browser parity, display matrix, retained recovery and source data boundary.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T09:38:05.675Z, excerpt_hash=sha256:2babd79445bf496485b30ccfdc1863c89d3744377c806ebe95c867192a283287

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170718-EZNCFK/blueprint/resolved-snapshot.json
- old_digest: 571bb2f97b333f4014e0b8a559e5b949b402e07bf735521859c7854d63b17d83
- current_digest: 571bb2f97b333f4014e0b8a559e5b949b402e07bf735521859c7854d63b17d83
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170718-EZNCFK

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612170718-EZNCFK
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files.

## Findings

Review reproduced a missing radar tile when an ownership marker surrounded the last valid source cell and rejected local snapshots when the audit overrode mission ending flags. The tile probe now checks all four marker tiles, and gameplay configuration stays intact. A fractional nearest-sample boundary observed on SwiftShader is covered only within reported subpixel precision. Native device recovery was tested through controlled target release, and the browser was tested on SwiftShader.
