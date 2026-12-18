---
id: "202612181354-7PH9X3"
title: "Fix pointer handoff and friendly group recall for 0.3.5"
result_summary: "OpenBurseg 0.3.5 centers mission input, gates menu hover on motion, enlarges the arrow, supports gamepad box feedback and friendly-only recall. Updated render audit and passed local public CI."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 16
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-18T13:54:38.330Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-18T14:12:23.553Z"
  updated_by: "CODER"
  note: "OpenBurseg 0.3.5 centers mission input, gates menu hover on motion, enlarges the arrow, supports gamepad box feedback and friendly-only recall. Updated render audit and passed local public CI."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-18T14:12:07.594Z"
  updated_by: "EVALUATOR"
  note: "Input handoff, selection and zoom audit validated in local public CI."
  evaluated_sha: "23e0f454d197e4c989d6db66e31d0e753cf04cc3"
  blueprint_digest: "98f5f5498c1f976c6c3b920191500ab68bd77c869e397e2104440d025d16b2b4"
  evidence_refs:
    - ".agentplane/tasks/202612181354-7PH9X3/README.md"
    - ".agentplane/tasks/202612181354-7PH9X3/quality/20261218-141207594-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612181354-7PH9X3/quality/20261218-141207594-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612181354-7PH9X3/quality/20261218-141207594-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612181354-7PH9X3/blueprint/resolved-snapshot.json"
    - "target/coverage/public/summary.txt"
    - "cargo test --offline --locked -p openburseg --all-features --example render_audit"
  findings:
    - "Controller selection uses the displayed box corner. Enemy inspection cannot replace friendly recall. Menu state resets on dialog transitions."
commit:
  hash: "23e0f454d197e4c989d6db66e31d0e753cf04cc3"
  message: "🐛 7PH9X3 code: fix cursor handoff, friendly recall and render audit for 0.3.5"
comments:
  -
    author: "CODER"
    body: "Start: implement approved host input and group recall changes with local patch bump."
  -
    author: "CODER"
    body: "Blocked: public CI cannot compile the existing render_audit zoom example. Waiting for approval to adapt four calls outside the approved input changes."
  -
    author: "CODER"
    body: "Start: resume after explicit approval to repair render audit wheel calls and rerun local CI."
  -
    author: "CODER"
    body: "Verified: OpenBurseg 0.3.5 centers mission input, gates menu hover on motion, enlarges the arrow, supports gamepad box feedback and friendly-only recall. Updated render audit and passed local public CI.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-18T13:54:44.341Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: implement approved host input and group recall changes with local patch bump."
  -
    type: "status"
    at: "2026-12-18T14:05:45.386Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: public CI cannot compile the existing render_audit zoom example. Waiting for approval to adapt four calls outside the approved input changes."
  -
    type: "status"
    at: "2026-12-18T14:09:12.895Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: resume after explicit approval to repair render audit wheel calls and rerun local CI."
  -
    type: "verify"
    at: "2026-12-18T14:12:01.039Z"
    author: "CODER"
    state: "ok"
    note: "Public CI passed locally with offline WASM metadata filtering, 86.9527% native coverage and browser smoke tests. Seven render audit tests, three JS gamepad tests, source checks, Rustdoc, version parity and git diff --check passed."
  -
    type: "verify"
    at: "2026-12-18T14:12:13.697Z"
    author: "CODER"
    state: "ok"
    note: "OpenBurseg 0.3.5 centers mission input, gates menu hover on motion, enlarges the arrow, supports gamepad box feedback and friendly-only recall. Updated render audit and passed local public CI."
  -
    type: "verify"
    at: "2026-12-18T14:12:23.553Z"
    author: "CODER"
    state: "ok"
    note: "OpenBurseg 0.3.5 centers mission input, gates menu hover on motion, enlarges the arrow, supports gamepad box feedback and friendly-only recall. Updated render audit and passed local public CI."
  -
    type: "status"
    at: "2026-12-18T14:12:23.699Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: OpenBurseg 0.3.5 centers mission input, gates menu hover on motion, enlarges the arrow, supports gamepad box feedback and friendly-only recall. Updated render audit and passed local public CI.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-18T14:12:23.700Z"
doc_updated_by: "CODER"
description: "Hide menu pointer until motion and on gamepad input, enlarge arrow and show during gamepad selection, center initial cursor, restrict recall to friendly units and bump local patch."
sections:
  Summary: "Improve mouse and gamepad transitions and friendly recall in 0.3.5."
  Scope: "Host pointer input and rendering, stationary menu focus, native and browser gamepad masks, friendly selection memory, tests and Cargo metadata. User approved adapting four render_audit zoom calls and repeating local CI. No publication."
  Plan: "Implement pointer visibility, larger selection arrow and centered start, friendly-only recall, offline regression tests and local version 0.3.5."
  Verify Steps: "Run cargo test --offline -p openburseg --features graphical --lib --bin openburseg for cursor and selection regressions. Check Cargo version parity and git diff --check."
  Verification: |-
    Pending execution.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-18T14:12:01.039Z — VERIFY — ok

    By: CODER

    Note: Public CI passed locally with offline WASM metadata filtering, 86.9527% native coverage and browser smoke tests. Seven render audit tests, three JS gamepad tests, source checks, Rustdoc, version parity and git diff --check passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T14:12:00.595Z, excerpt_hash=sha256:4c037f334bd30fc0c9536c1f69d6ea66eb53fe51c12e9e4f7a6878ef9b0bc1c0

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612181354-7PH9X3/blueprint/resolved-snapshot.json
    - old_digest: 98f5f5498c1f976c6c3b920191500ab68bd77c869e397e2104440d025d16b2b4
    - current_digest: 98f5f5498c1f976c6c3b920191500ab68bd77c869e397e2104440d025d16b2b4
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612181354-7PH9X3

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612181354-7PH9X3
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-18T14:12:13.697Z — VERIFY — ok

    By: CODER

    Note: OpenBurseg 0.3.5 centers mission input, gates menu hover on motion, enlarges the arrow, supports gamepad box feedback and friendly-only recall. Updated render audit and passed local public CI.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T14:12:01.117Z, excerpt_hash=sha256:4c037f334bd30fc0c9536c1f69d6ea66eb53fe51c12e9e4f7a6878ef9b0bc1c0

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612181354-7PH9X3/blueprint/resolved-snapshot.json
    - old_digest: 98f5f5498c1f976c6c3b920191500ab68bd77c869e397e2104440d025d16b2b4
    - current_digest: 98f5f5498c1f976c6c3b920191500ab68bd77c869e397e2104440d025d16b2b4
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612181354-7PH9X3

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612181354-7PH9X3 --result verified-202612181354-7PH9X3 --commit 23e0f454d197e4c989d6db66e31d0e753cf04cc3
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-18T14:12:23.553Z — VERIFY — ok

    By: CODER

    Note: OpenBurseg 0.3.5 centers mission input, gates menu hover on motion, enlarges the arrow, supports gamepad box feedback and friendly-only recall. Updated render audit and passed local public CI.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T14:12:13.786Z, excerpt_hash=sha256:4c037f334bd30fc0c9536c1f69d6ea66eb53fe51c12e9e4f7a6878ef9b0bc1c0

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612181354-7PH9X3/blueprint/resolved-snapshot.json
    - old_digest: 98f5f5498c1f976c6c3b920191500ab68bd77c869e397e2104440d025d16b2b4
    - current_digest: 98f5f5498c1f976c6c3b920191500ab68bd77c869e397e2104440d025d16b2b4
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612181354-7PH9X3

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612181354-7PH9X3 --result verified-202612181354-7PH9X3 --commit 163b8edc7fbbb02962ecd8609041097b04499d94
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the implementation commit to restore 0.3.4 and prior controls."
  Findings: |-
    Command: cargo test --offline -p openburseg --features graphical --lib --bin openburseg
    Result: pass
    Evidence: 722 library and 65 host tests passed, 94 ignored by default.
    Scope: cursor, controller, menu focus and friendly recall.
    Command: cargo check --offline -p openburseg --features graphical --bin openburseg
    Result: pass
    Evidence: graphical client compiled.
    Scope: native renderer and controller bindings.
    Command: node --test web/gamepad.test.cjs
    Result: pass
    Evidence: 3 tests passed.
    Scope: browser gamepad bindings.
    Command: git diff --check
    Result: pass
    Evidence: no whitespace errors. Cargo.toml and Cargo.lock match 0.3.5.
    Scope: changed paths and version.
    Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
    Result: pass
    Evidence: 1080 project paths validated after documenting parameters and returns.
    Scope: CI source quality.
    Command: CARGO_TARGET_DIR=target/7PH9X3-docs RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items
    Result: pass
    Evidence: workspace documentation generated in an isolated build directory after concurrent cache eviction. The interrupted cache was preserved in target/7PH9X3-interrupted-cache.
    Scope: CI documentation.
    Command: CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --offline --browser
    Result: fail
    Evidence: examples/render_audit/zoom.rs uses three floating point deltas and omits the new awaiting_anchor argument. Separate run_browser("public") passed with cargo metadata --filter-platform wasm32-unknown-unknown because cfg_aliases 0.2.2 was missing offline.
    Scope: public CI and browser coverage. No remote runs or publication.

    Resolution: Updated three wheel samples to ZoomDelta::Wheel and supplied false for awaiting_anchor because this trial does not anchor zoom to mouse motion.
    Command: cargo test --offline --locked -p openburseg --all-features --example render_audit
    Result: pass
    Evidence: 7 tests passed.
    Scope: zoom, camera, and rendering audit.
    Command: CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --offline --browser
    Result: pass
    Evidence: 804 Rust test passes including the macOS audio check, 86.9527% native line coverage, two clean browser packages and Chromium smoke checks. Local temporary Cargo wrapper filtered only metadata to the wasm32-unknown-unknown target. Source checks, rustdoc and three web gamepad tests passed again.
    Scope: local macOS equivalent of public CI, without Linux runner setup or GitHub artifact upload.
id_source: "generated"
---
## Summary

Improve mouse and gamepad transitions and friendly recall in 0.3.5.

## Scope

Host pointer input and rendering, stationary menu focus, native and browser gamepad masks, friendly selection memory, tests and Cargo metadata. User approved adapting four render_audit zoom calls and repeating local CI. No publication.

## Plan

Implement pointer visibility, larger selection arrow and centered start, friendly-only recall, offline regression tests and local version 0.3.5.

## Verify Steps

Run cargo test --offline -p openburseg --features graphical --lib --bin openburseg for cursor and selection regressions. Check Cargo version parity and git diff --check.

## Verification

Pending execution.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-18T14:12:01.039Z — VERIFY — ok

By: CODER

Note: Public CI passed locally with offline WASM metadata filtering, 86.9527% native coverage and browser smoke tests. Seven render audit tests, three JS gamepad tests, source checks, Rustdoc, version parity and git diff --check passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T14:12:00.595Z, excerpt_hash=sha256:4c037f334bd30fc0c9536c1f69d6ea66eb53fe51c12e9e4f7a6878ef9b0bc1c0

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612181354-7PH9X3/blueprint/resolved-snapshot.json
- old_digest: 98f5f5498c1f976c6c3b920191500ab68bd77c869e397e2104440d025d16b2b4
- current_digest: 98f5f5498c1f976c6c3b920191500ab68bd77c869e397e2104440d025d16b2b4
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612181354-7PH9X3

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612181354-7PH9X3
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-18T14:12:13.697Z — VERIFY — ok

By: CODER

Note: OpenBurseg 0.3.5 centers mission input, gates menu hover on motion, enlarges the arrow, supports gamepad box feedback and friendly-only recall. Updated render audit and passed local public CI.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T14:12:01.117Z, excerpt_hash=sha256:4c037f334bd30fc0c9536c1f69d6ea66eb53fe51c12e9e4f7a6878ef9b0bc1c0

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612181354-7PH9X3/blueprint/resolved-snapshot.json
- old_digest: 98f5f5498c1f976c6c3b920191500ab68bd77c869e397e2104440d025d16b2b4
- current_digest: 98f5f5498c1f976c6c3b920191500ab68bd77c869e397e2104440d025d16b2b4
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612181354-7PH9X3

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612181354-7PH9X3 --result verified-202612181354-7PH9X3 --commit 23e0f454d197e4c989d6db66e31d0e753cf04cc3
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-18T14:12:23.553Z — VERIFY — ok

By: CODER

Note: OpenBurseg 0.3.5 centers mission input, gates menu hover on motion, enlarges the arrow, supports gamepad box feedback and friendly-only recall. Updated render audit and passed local public CI.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T14:12:13.786Z, excerpt_hash=sha256:4c037f334bd30fc0c9536c1f69d6ea66eb53fe51c12e9e4f7a6878ef9b0bc1c0

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612181354-7PH9X3/blueprint/resolved-snapshot.json
- old_digest: 98f5f5498c1f976c6c3b920191500ab68bd77c869e397e2104440d025d16b2b4
- current_digest: 98f5f5498c1f976c6c3b920191500ab68bd77c869e397e2104440d025d16b2b4
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612181354-7PH9X3

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612181354-7PH9X3 --result verified-202612181354-7PH9X3 --commit 163b8edc7fbbb02962ecd8609041097b04499d94
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the implementation commit to restore 0.3.4 and prior controls.

## Findings

Command: cargo test --offline -p openburseg --features graphical --lib --bin openburseg
Result: pass
Evidence: 722 library and 65 host tests passed, 94 ignored by default.
Scope: cursor, controller, menu focus and friendly recall.
Command: cargo check --offline -p openburseg --features graphical --bin openburseg
Result: pass
Evidence: graphical client compiled.
Scope: native renderer and controller bindings.
Command: node --test web/gamepad.test.cjs
Result: pass
Evidence: 3 tests passed.
Scope: browser gamepad bindings.
Command: git diff --check
Result: pass
Evidence: no whitespace errors. Cargo.toml and Cargo.lock match 0.3.5.
Scope: changed paths and version.
Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
Result: pass
Evidence: 1080 project paths validated after documenting parameters and returns.
Scope: CI source quality.
Command: CARGO_TARGET_DIR=target/7PH9X3-docs RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items
Result: pass
Evidence: workspace documentation generated in an isolated build directory after concurrent cache eviction. The interrupted cache was preserved in target/7PH9X3-interrupted-cache.
Scope: CI documentation.
Command: CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --offline --browser
Result: fail
Evidence: examples/render_audit/zoom.rs uses three floating point deltas and omits the new awaiting_anchor argument. Separate run_browser("public") passed with cargo metadata --filter-platform wasm32-unknown-unknown because cfg_aliases 0.2.2 was missing offline.
Scope: public CI and browser coverage. No remote runs or publication.

Resolution: Updated three wheel samples to ZoomDelta::Wheel and supplied false for awaiting_anchor because this trial does not anchor zoom to mouse motion.
Command: cargo test --offline --locked -p openburseg --all-features --example render_audit
Result: pass
Evidence: 7 tests passed.
Scope: zoom, camera, and rendering audit.
Command: CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --offline --browser
Result: pass
Evidence: 804 Rust test passes including the macOS audio check, 86.9527% native line coverage, two clean browser packages and Chromium smoke checks. Local temporary Cargo wrapper filtered only metadata to the wasm32-unknown-unknown target. Source checks, rustdoc and three web gamepad tests passed again.
Scope: local macOS equivalent of public CI, without Linux runner setup or GitHub artifact upload.
