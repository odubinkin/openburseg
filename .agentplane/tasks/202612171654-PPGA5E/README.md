---
id: "202612171654-PPGA5E"
title: "Show the battlefield cursor until mouse box selection begins"
result_summary: "Restored the battlefield mouse cursor outside active selection boxes."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 11
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T16:55:14.766Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T16:59:50.641Z"
  updated_by: "CODER"
  note: "148 tests passed across both suites, native and wasm builds passed, source and whitespace checks passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T16:59:52.125Z"
  updated_by: "EVALUATOR"
  note: "Normal cursor and mouse drag changes verified across rendering modes."
  evaluated_sha: "8a494a39a1095fa22460eaea9c8c6fe3e5b9379c"
  blueprint_digest: "8037f400ef8723c7bb2f035680972bd1ca0f8363ed215a879e5d0a9a35765b3f"
  evidence_refs:
    - ".agentplane/tasks/202612171654-PPGA5E/README.md"
    - ".agentplane/tasks/202612171654-PPGA5E/quality/20261217-165952125-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612171654-PPGA5E/quality/20261217-165952125-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612171654-PPGA5E/quality/20261217-165952125-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612171654-PPGA5E/blueprint/resolved-snapshot.json"
    - "src/bin/host/tests/pointer.rs"
    - "src/bin/host/renderer/mod.rs"
  findings:
    - "Tests cover threshold, drag, cancellation and release without waiting for a simulation tick."
commit:
  hash: "8a494a39a1095fa22460eaea9c8c6fe3e5b9379c"
  message: "🎮 PPGA5E code: show the mouse arrow only during battlefield box selection"
comments:
  -
    author: "CODER"
    body: "Start: Restore battlefield cursor and synchronize arrow visibility with mouse rectangle selection."
  -
    author: "CODER"
    body: "Verified: Mouse frame and selection arrow transitions passed host and presentation checks and both builds."
events:
  -
    type: "status"
    at: "2026-12-17T16:55:15.375Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Restore battlefield cursor and synchronize arrow visibility with mouse rectangle selection."
  -
    type: "verify"
    at: "2026-12-17T16:59:50.641Z"
    author: "CODER"
    state: "ok"
    note: "148 tests passed across both suites, native and wasm builds passed, source and whitespace checks passed."
  -
    type: "status"
    at: "2026-12-17T16:59:56.681Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Mouse frame and selection arrow transitions passed host and presentation checks and both builds."
doc_version: 3
doc_updated_at: "2026-12-17T16:59:56.682Z"
doc_updated_by: "CODER"
description: "Restore the game cursor for Modern mouse input in Classic and Extended, show the arrow during a real box drag and restore the cursor on release or cancellation."
sections:
  Summary: "Show the ordinary game cursor over the battlefield until a mouse selection rectangle is active."
  Scope: "Mouse gesture state, battlefield cursor presentation, Classic and Extended rendering and tests. Preserve other cursor modes."
  Plan: "Restore normal mouse frame cursor, switch to arrow only during a selection box, test immediate return on release or cancel and build desktop and browser targets."
  Verify Steps: |-
    - cargo test --locked -p openburseg --features graphical --bin openburseg
    - cargo test --locked -p openburseg --lib presentation::live
    - cargo build --locked -p openburseg --features graphical --bin openburseg
    - cargo build --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
    - cargo run --locked --target-dir target/source-check -p openburseg-source-check
    - git diff --check
  Verification: |-
    All six checks passed. Simulated mouse frames cover click jitter, active selection, release and cancellation for Classic and Extended cursor logic.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T16:59:50.641Z — VERIFY — ok

    By: CODER

    Note: 148 tests passed across both suites, native and wasm builds passed, source and whitespace checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T16:59:49.930Z, excerpt_hash=sha256:2058fb1f011db6800a843d1738a19c7414b3f4a83603ea53138ee768efc77b6d

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171654-PPGA5E/blueprint/resolved-snapshot.json
    - old_digest: 8037f400ef8723c7bb2f035680972bd1ca0f8363ed215a879e5d0a9a35765b3f
    - current_digest: 8037f400ef8723c7bb2f035680972bd1ca0f8363ed215a879e5d0a9a35765b3f
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171654-PPGA5E

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612171654-PPGA5E
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the mouse cursor implementation commit."
  Findings: |-
    Qualified the pointer helper after a test module name collision. No manual graphical session.

    | Command | Result | Evidence | Scope |
    | --- | --- | --- | --- |
    | cargo test --locked -p openburseg --features graphical --bin openburseg | pass | 61 passed, 63 ignored | Host gestures |
    | cargo test --locked -p openburseg --lib presentation::live | pass | 87 passed, 1 ignored | Published cursor |
    | cargo build --locked -p openburseg --features graphical --bin openburseg | pass | Finished dev profile | macOS |
    | cargo build --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown | pass | Finished dev profile | WebAssembly |
    | cargo run --locked --target-dir target/source-check -p openburseg-source-check | pass | 291 production files | Source and documentation |
    | git diff --check | pass | No whitespace errors | Implementation |
id_source: "generated"
---
## Summary

Show the ordinary game cursor over the battlefield until a mouse selection rectangle is active.

## Scope

Mouse gesture state, battlefield cursor presentation, Classic and Extended rendering and tests. Preserve other cursor modes.

## Plan

Restore normal mouse frame cursor, switch to arrow only during a selection box, test immediate return on release or cancel and build desktop and browser targets.

## Verify Steps

- cargo test --locked -p openburseg --features graphical --bin openburseg
- cargo test --locked -p openburseg --lib presentation::live
- cargo build --locked -p openburseg --features graphical --bin openburseg
- cargo build --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
- cargo run --locked --target-dir target/source-check -p openburseg-source-check
- git diff --check

## Verification

All six checks passed. Simulated mouse frames cover click jitter, active selection, release and cancellation for Classic and Extended cursor logic.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T16:59:50.641Z — VERIFY — ok

By: CODER

Note: 148 tests passed across both suites, native and wasm builds passed, source and whitespace checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T16:59:49.930Z, excerpt_hash=sha256:2058fb1f011db6800a843d1738a19c7414b3f4a83603ea53138ee768efc77b6d

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171654-PPGA5E/blueprint/resolved-snapshot.json
- old_digest: 8037f400ef8723c7bb2f035680972bd1ca0f8363ed215a879e5d0a9a35765b3f
- current_digest: 8037f400ef8723c7bb2f035680972bd1ca0f8363ed215a879e5d0a9a35765b3f
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171654-PPGA5E

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612171654-PPGA5E
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the mouse cursor implementation commit.

## Findings

Qualified the pointer helper after a test module name collision. No manual graphical session.

| Command | Result | Evidence | Scope |
| --- | --- | --- | --- |
| cargo test --locked -p openburseg --features graphical --bin openburseg | pass | 61 passed, 63 ignored | Host gestures |
| cargo test --locked -p openburseg --lib presentation::live | pass | 87 passed, 1 ignored | Published cursor |
| cargo build --locked -p openburseg --features graphical --bin openburseg | pass | Finished dev profile | macOS |
| cargo build --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown | pass | Finished dev profile | WebAssembly |
| cargo run --locked --target-dir target/source-check -p openburseg-source-check | pass | 291 production files | Source and documentation |
| git diff --check | pass | No whitespace errors | Implementation |
