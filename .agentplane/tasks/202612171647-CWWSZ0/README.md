---
id: "202612171647-CWWSZ0"
title: "Protect gamepad orders from residual stick movement"
result_summary: "Protected gamepad and mouse orders from accidental reselection."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 12
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T16:47:57.701Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T16:51:04.917Z"
  updated_by: "CODER"
  note: "60 host tests passed including mouse and gamepad order drift, deliberate selection and cancellation. Both platform checks and source checks passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T16:51:05.673Z"
  updated_by: "EVALUATOR"
  note: "Selected units retain focus and the original order target through incidental movement."
  evaluated_sha: "68011c3531da5d9c109ec8bab7f45252475e8dda"
  blueprint_digest: "3266efaebcb901b5c30f85b9f68cc0f0c8920c0d3a3a8978305ec8c169e5d4f2"
  evidence_refs:
    - ".agentplane/tasks/202612171647-CWWSZ0/README.md"
    - ".agentplane/tasks/202612171647-CWWSZ0/quality/20261217-165105673-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612171647-CWWSZ0/quality/20261217-165105673-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612171647-CWWSZ0/quality/20261217-165105673-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612171647-CWWSZ0/blueprint/resolved-snapshot.json"
    - "src/bin/host/tests/pointer.rs"
    - "src/bin/host/mouse.rs"
  findings:
    - "Preview and release use shared gesture thresholds. Tests cover target changes, continued movement and cancellation."
commit:
  hash: "68011c3531da5d9c109ec8bab7f45252475e8dda"
  message: "🎮 CWWSZ0 code: preserve squad orders during stick and mouse drift"
comments:
  -
    author: "CODER"
    body: "Start: Distinguish residual stick motion from intentional gamepad selection and verify orders."
  -
    author: "CODER"
    body: "Verified: Selected units keep orders during incidental mouse and stick movement and deliberate drag selection remains available."
events:
  -
    type: "status"
    at: "2026-12-17T16:47:58.306Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Distinguish residual stick motion from intentional gamepad selection and verify orders."
  -
    type: "verify"
    at: "2026-12-17T16:51:04.917Z"
    author: "CODER"
    state: "ok"
    note: "60 host tests passed including mouse and gamepad order drift, deliberate selection and cancellation. Both platform checks and source checks passed."
  -
    type: "status"
    at: "2026-12-17T16:51:09.849Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Selected units keep orders during incidental mouse and stick movement and deliberate drag selection remains available."
doc_version: 3
doc_updated_at: "2026-12-17T16:51:09.850Z"
doc_updated_by: "CODER"
description: "Preserve the A press target for selected units during the first 150 ms of stick motion. Require continued movement for a selection box and preserve cancellation."
sections:
  Summary: "Prevent accidental group reselection when giving an order while releasing the stick."
  Scope: "Modern gamepad and mouse orders, selection preview and host tests. The user also requested protection against small mouse drags during the same input fix."
  Plan: "Protect orders for 150 ms on A during stick travel. Keep the original target and require movement after the grace period to draw a rectangle. Verify selection and cancellation."
  Verify Steps: |-
    - cargo test --locked -p openburseg --features graphical --bin openburseg
    - cargo check --locked -p openburseg --features graphical --bin openburseg
    - cargo check --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
    - cargo run --locked --target-dir target/source-check -p openburseg-source-check
    - git diff --check
  Verification: |-
    All checks passed. Host tests exercise a squad crossing a tile boundary during A and mouse presses, release after drift stops, deliberate box selection and B cancellation.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T16:51:04.917Z — VERIFY — ok

    By: CODER

    Note: 60 host tests passed including mouse and gamepad order drift, deliberate selection and cancellation. Both platform checks and source checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T16:51:04.520Z, excerpt_hash=sha256:5fb3560de0fbaf2e7286e7d9cd2f21a73de513cdd02e33d1441f7903752efcee

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171647-CWWSZ0/blueprint/resolved-snapshot.json
    - old_digest: 3266efaebcb901b5c30f85b9f68cc0f0c8920c0d3a3a8978305ec8c169e5d4f2
    - current_digest: 3266efaebcb901b5c30f85b9f68cc0f0c8920c0d3a3a8978305ec8c169e5d4f2
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171647-CWWSZ0

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612171647-CWWSZ0
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the gesture fix commit."
  Findings: |-
    The user extended the scope to mouse clicks. Selected units use an eight-point window threshold for mouse orders and a 150 ms grace period when pressing A during gamepad motion. The first preview test exposed an invisible zero-height selection. Zero-area drags now preserve the order for selected units and diagonal movement tests verify visible selection. Physical input feel was not tested.

    | Command | Result | Evidence | Scope |
    | --- | --- | --- | --- |
    | cargo test --locked -p openburseg --features graphical --bin openburseg | pass | 60 passed, 63 ignored by default | Orders, drift, preview and selection regression |
    | cargo check --locked -p openburseg --features graphical --bin openburseg | pass | Finished dev profile | macOS |
    | cargo check --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown | pass | Finished dev profile | WebAssembly |
    | cargo run --locked --target-dir target/source-check -p openburseg-source-check | pass | 291 production files | Source and documentation |
    | git diff --check | pass | No whitespace errors | Implementation |
id_source: "generated"
---
## Summary

Prevent accidental group reselection when giving an order while releasing the stick.

## Scope

Modern gamepad and mouse orders, selection preview and host tests. The user also requested protection against small mouse drags during the same input fix.

## Plan

Protect orders for 150 ms on A during stick travel. Keep the original target and require movement after the grace period to draw a rectangle. Verify selection and cancellation.

## Verify Steps

- cargo test --locked -p openburseg --features graphical --bin openburseg
- cargo check --locked -p openburseg --features graphical --bin openburseg
- cargo check --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
- cargo run --locked --target-dir target/source-check -p openburseg-source-check
- git diff --check

## Verification

All checks passed. Host tests exercise a squad crossing a tile boundary during A and mouse presses, release after drift stops, deliberate box selection and B cancellation.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T16:51:04.917Z — VERIFY — ok

By: CODER

Note: 60 host tests passed including mouse and gamepad order drift, deliberate selection and cancellation. Both platform checks and source checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T16:51:04.520Z, excerpt_hash=sha256:5fb3560de0fbaf2e7286e7d9cd2f21a73de513cdd02e33d1441f7903752efcee

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171647-CWWSZ0/blueprint/resolved-snapshot.json
- old_digest: 3266efaebcb901b5c30f85b9f68cc0f0c8920c0d3a3a8978305ec8c169e5d4f2
- current_digest: 3266efaebcb901b5c30f85b9f68cc0f0c8920c0d3a3a8978305ec8c169e5d4f2
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171647-CWWSZ0

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612171647-CWWSZ0
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the gesture fix commit.

## Findings

The user extended the scope to mouse clicks. Selected units use an eight-point window threshold for mouse orders and a 150 ms grace period when pressing A during gamepad motion. The first preview test exposed an invisible zero-height selection. Zero-area drags now preserve the order for selected units and diagonal movement tests verify visible selection. Physical input feel was not tested.

| Command | Result | Evidence | Scope |
| --- | --- | --- | --- |
| cargo test --locked -p openburseg --features graphical --bin openburseg | pass | 60 passed, 63 ignored by default | Orders, drift, preview and selection regression |
| cargo check --locked -p openburseg --features graphical --bin openburseg | pass | Finished dev profile | macOS |
| cargo check --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown | pass | Finished dev profile | WebAssembly |
| cargo run --locked --target-dir target/source-check -p openburseg-source-check | pass | 291 production files | Source and documentation |
| git diff --check | pass | No whitespace errors | Implementation |
