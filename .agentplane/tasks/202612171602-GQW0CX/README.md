---
id: "202612171602-GQW0CX"
title: "Smooth return to the main construction yard on H or Y"
result_summary: "Added smooth return to base and updated both Controls references."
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
  updated_at: "2026-12-17T16:02:31.668Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T16:05:43.489Z"
  updated_by: "CODER"
  note: "Passed 52 host, 23 pause and 2 web tests plus macOS and WASM compile checks, source quality and whitespace checks."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T16:05:44.264Z"
  updated_by: "EVALUATOR"
  note: "Both inputs return smoothly to the main yard with the same clamped target and leave selection intact."
  evaluated_sha: "e4d156a6342f1fa38d4eadcf9d3907fdd3d8f00d"
  blueprint_digest: "7ddcc298a81a6cf786fdeb88d15b83fdf41a8c9b031992d28a95678a23ecfb7b"
  evidence_refs:
    - ".agentplane/tasks/202612171602-GQW0CX/README.md"
    - ".agentplane/tasks/202612171602-GQW0CX/quality/20261217-160544264-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612171602-GQW0CX/quality/20261217-160544264-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612171602-GQW0CX/quality/20261217-160544264-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612171602-GQW0CX/blueprint/resolved-snapshot.json"
    - "src/bin/host/tests/camera_pass.rs"
    - "web/gamepad.test.cjs"
    - "src/presentation/pause.rs"
  findings:
    - "Tests cover interrupts and held input, no owned yard, target, easing and selection. Both reference pages include the action."
commit:
  hash: "e4d156a6342f1fa38d4eadcf9d3907fdd3d8f00d"
  message: "🎮 GQW0CX code: smoothly return the camera to base on H or Y"
comments:
  -
    author: "CODER"
    body: "Start: Add H and Y camera movement with independent tests and glossary entries."
  -
    author: "CODER"
    body: "Verified: Smooth return to base works for H and Y, including manual interruption and no-yard handling."
events:
  -
    type: "status"
    at: "2026-12-17T16:02:32.269Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Add H and Y camera movement with independent tests and glossary entries."
  -
    type: "verify"
    at: "2026-12-17T16:05:43.489Z"
    author: "CODER"
    state: "ok"
    note: "Passed 52 host, 23 pause and 2 web tests plus macOS and WASM compile checks, source quality and whitespace checks."
  -
    type: "status"
    at: "2026-12-17T16:05:48.585Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Smooth return to base works for H and Y, including manual interruption and no-yard handling."
doc_version: 3
doc_updated_at: "2026-12-17T16:05:48.586Z"
doc_updated_by: "CODER"
description: "Pan the camera rapidly and smoothly to the player construction yard from gameplay, preserve selection, and list H and Y in Controls."
sections:
  Summary: "Return to base on H or gamepad Y with a short smooth pan."
  Scope: "Gameplay camera, native and browser input, control glossaries, documentation and tests."
  Plan: "Implement a quick smooth gameplay pan on H and Y, preserve selection, update both Controls pages, and verify native and browser behavior."
  Verify Steps: |-
    - cargo test --locked -p openburseg --features graphical --bin openburseg
    - cargo test --locked -p openburseg --lib pause::
    - cargo check --locked -p openburseg --features graphical --bin openburseg
    - cargo check --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
    - node --test web/gamepad.test.cjs
    - cargo run --locked --target-dir target/source-check -p openburseg-source-check
    - git diff --check
  Verification: |-
    All checks passed. H and Y follow the same 16-tick path, ease at both ends, preserve selection and yield to manual input. With no owned yard the shortcut does nothing.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T16:05:43.489Z — VERIFY — ok

    By: CODER

    Note: Passed 52 host, 23 pause and 2 web tests plus macOS and WASM compile checks, source quality and whitespace checks.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T16:05:42.969Z, excerpt_hash=sha256:f30cc58223888a21357c6b2b184e74c23fa5a1408c7709655733a27f1ff5ee2e

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171602-GQW0CX/blueprint/resolved-snapshot.json
    - old_digest: 7ddcc298a81a6cf786fdeb88d15b83fdf41a8c9b031992d28a95678a23ecfb7b
    - current_digest: 7ddcc298a81a6cf786fdeb88d15b83fdf41a8c9b031992d28a95678a23ecfb7b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171602-GQW0CX

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612171602-GQW0CX
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the return to base implementation commit."
  Findings: |-
    The initial source check flagged missing documentation on TICKS. Added a duration comment and reran successfully. The main yard is the first live placed yard in allocation order. Tests used simulated controls.

    | Command | Result | Evidence | Scope |
    | --- | --- | --- | --- |
    | cargo test --locked -p openburseg --features graphical --bin openburseg | pass | 52 passed, 63 ignored by default | H and Y, interruption, selection, missing yard |
    | cargo test --locked -p openburseg --lib pause:: | pass | 23 passed | Reference pages |
    | cargo check --locked -p openburseg --features graphical --bin openburseg | pass | Finished dev profile | macOS |
    | cargo check --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown | pass | Finished dev profile | Web |
    | node --test web/gamepad.test.cjs | pass | 2 passed | Standard Y mapping |
    | cargo run --locked --target-dir target/source-check -p openburseg-source-check | pass | 291 production files | Source and documentation |
    | git diff --check | pass | No errors | Whitespace |
id_source: "generated"
---
## Summary

Return to base on H or gamepad Y with a short smooth pan.

## Scope

Gameplay camera, native and browser input, control glossaries, documentation and tests.

## Plan

Implement a quick smooth gameplay pan on H and Y, preserve selection, update both Controls pages, and verify native and browser behavior.

## Verify Steps

- cargo test --locked -p openburseg --features graphical --bin openburseg
- cargo test --locked -p openburseg --lib pause::
- cargo check --locked -p openburseg --features graphical --bin openburseg
- cargo check --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
- node --test web/gamepad.test.cjs
- cargo run --locked --target-dir target/source-check -p openburseg-source-check
- git diff --check

## Verification

All checks passed. H and Y follow the same 16-tick path, ease at both ends, preserve selection and yield to manual input. With no owned yard the shortcut does nothing.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T16:05:43.489Z — VERIFY — ok

By: CODER

Note: Passed 52 host, 23 pause and 2 web tests plus macOS and WASM compile checks, source quality and whitespace checks.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T16:05:42.969Z, excerpt_hash=sha256:f30cc58223888a21357c6b2b184e74c23fa5a1408c7709655733a27f1ff5ee2e

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171602-GQW0CX/blueprint/resolved-snapshot.json
- old_digest: 7ddcc298a81a6cf786fdeb88d15b83fdf41a8c9b031992d28a95678a23ecfb7b
- current_digest: 7ddcc298a81a6cf786fdeb88d15b83fdf41a8c9b031992d28a95678a23ecfb7b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171602-GQW0CX

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612171602-GQW0CX
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the return to base implementation commit.

## Findings

The initial source check flagged missing documentation on TICKS. Added a duration comment and reran successfully. The main yard is the first live placed yard in allocation order. Tests used simulated controls.

| Command | Result | Evidence | Scope |
| --- | --- | --- | --- |
| cargo test --locked -p openburseg --features graphical --bin openburseg | pass | 52 passed, 63 ignored by default | H and Y, interruption, selection, missing yard |
| cargo test --locked -p openburseg --lib pause:: | pass | 23 passed | Reference pages |
| cargo check --locked -p openburseg --features graphical --bin openburseg | pass | Finished dev profile | macOS |
| cargo check --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown | pass | Finished dev profile | Web |
| node --test web/gamepad.test.cjs | pass | 2 passed | Standard Y mapping |
| cargo run --locked --target-dir target/source-check -p openburseg-source-check | pass | 291 production files | Source and documentation |
| git diff --check | pass | No errors | Whitespace |
