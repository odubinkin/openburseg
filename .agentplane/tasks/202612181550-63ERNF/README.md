---
id: "202612181550-63ERNF"
title: "Use a shared three-second menu pointer timeout in 0.4.0"
result_summary: "OpenBurseg 0.4.0 keeps the menu arrow visible across transitions until three seconds of inactivity or a controller press. Implementation f86604c passed local public CI."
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
  updated_at: "2026-12-18T15:50:31.828Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-18T15:55:38.637Z"
  updated_by: "CODER"
  note: "OpenBurseg 0.4.0 keeps the menu arrow visible across transitions until three seconds of inactivity or a controller press. Implementation f86604c passed local public CI."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-18T15:55:29.311Z"
  updated_by: "EVALUATOR"
  note: "Menu timeout and immediate gamepad dismissal validated."
  evaluated_sha: "f86604c0da29b39a6702aaf1525a4bb6ce0cfb5c"
  blueprint_digest: "f4fea7b4d4e0d91580e00d37ebd690a713f3fdd1830d98c53b0297b13e01411d"
  evidence_refs:
    - ".agentplane/tasks/202612181550-63ERNF/README.md"
    - ".agentplane/tasks/202612181550-63ERNF/quality/20261218-155529311-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612181550-63ERNF/quality/20261218-155529311-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612181550-63ERNF/quality/20261218-155529311-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612181550-63ERNF/blueprint/resolved-snapshot.json"
    - "target/coverage/public/summary.txt"
    - "target/63ERNF-host.log"
  findings:
    - "Session deadline survives screen transitions and duplicate polls. Gameplay arrow rendering stays independent."
commit:
  hash: "f86604c0da29b39a6702aaf1525a4bb6ce0cfb5c"
  message: "✨ 63ERNF code: share the three-second mouse timeout across menus in 0.4.0"
comments:
  -
    author: "CODER"
    body: "Start: implement the approved session-wide menu timeout and local 0.4.0 minor bump."
  -
    author: "CODER"
    body: "Verified: OpenBurseg 0.4.0 keeps the menu arrow visible across transitions until three seconds of inactivity or a controller press. Implementation f86604c passed local public CI.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-18T15:50:33.268Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: implement the approved session-wide menu timeout and local 0.4.0 minor bump."
  -
    type: "verify"
    at: "2026-12-18T15:55:28.837Z"
    author: "CODER"
    state: "ok"
    note: "Local public CI passed with 805 Rust test passes and 86.9560% line coverage, browser smoke tests, 3 gamepad JS tests, 66 host tests, source quality, Rustdoc, 0.4.0 parity and whitespace checks."
  -
    type: "verify"
    at: "2026-12-18T15:55:38.637Z"
    author: "CODER"
    state: "ok"
    note: "OpenBurseg 0.4.0 keeps the menu arrow visible across transitions until three seconds of inactivity or a controller press. Implementation f86604c passed local public CI."
  -
    type: "status"
    at: "2026-12-18T15:55:38.799Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: OpenBurseg 0.4.0 keeps the menu arrow visible across transitions until three seconds of inactivity or a controller press. Implementation f86604c passed local public CI.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-18T15:55:38.800Z"
doc_updated_by: "CODER"
description: "Hide arrow until mouse motion, expire after three idle seconds independent of screens and gamepad input, preserve gameplay and hover semantics, bump minor and run local CI."
sections:
  Summary: "Use one inactivity timer for the menu arrow in 0.4.0."
  Scope: "Host visibility across startup, menus and dialogs, motion and controller tests, local Cargo version 0.4.0. Latest user clarification supersedes the initial plan for gamepad input. Keep immediate hiding on gamepad presses and wait for new mouse movement."
  Plan: "Replace menu and controller visibility resets with one three-second timeout. Test initial state, motion, expiration, dialog transitions and gameplay isolation. Set local version 0.4.0 and check local CI."
  Verify Steps: "Run cargo test --offline --locked -p openburseg --features graphical --bin openburseg, source-check, public coverage with browser checks, workspace Rustdoc, version parity and git diff --check. Limit offline packaging metadata to wasm32 as needed."
  Verification: |-
    Pending execution.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-18T15:55:28.837Z — VERIFY — ok

    By: CODER

    Note: Local public CI passed with 805 Rust test passes and 86.9560% line coverage, browser smoke tests, 3 gamepad JS tests, 66 host tests, source quality, Rustdoc, 0.4.0 parity and whitespace checks.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T15:55:28.153Z, excerpt_hash=sha256:185b21419a6319127fc05991864ef9b57c35571f6533ecab3f9d8ca384cb0fcb

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612181550-63ERNF/blueprint/resolved-snapshot.json
    - old_digest: f4fea7b4d4e0d91580e00d37ebd690a713f3fdd1830d98c53b0297b13e01411d
    - current_digest: f4fea7b4d4e0d91580e00d37ebd690a713f3fdd1830d98c53b0297b13e01411d
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612181550-63ERNF

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612181550-63ERNF
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-18T15:55:38.637Z — VERIFY — ok

    By: CODER

    Note: OpenBurseg 0.4.0 keeps the menu arrow visible across transitions until three seconds of inactivity or a controller press. Implementation f86604c passed local public CI.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T15:55:28.923Z, excerpt_hash=sha256:185b21419a6319127fc05991864ef9b57c35571f6533ecab3f9d8ca384cb0fcb

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612181550-63ERNF/blueprint/resolved-snapshot.json
    - old_digest: f4fea7b4d4e0d91580e00d37ebd690a713f3fdd1830d98c53b0297b13e01411d
    - current_digest: f4fea7b4d4e0d91580e00d37ebd690a713f3fdd1830d98c53b0297b13e01411d
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612181550-63ERNF

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612181550-63ERNF --result verified-202612181550-63ERNF --commit 299f695d72c30e0206cb99e44567ec1c1b761c05
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the implementation commit to restore 0.3.5 behavior."
  Findings: |-
    The final user clarification keeps immediate gamepad dismissal. A shared deadline avoids accumulating elapsed time twice during startup and continues across screen transitions. Gameplay uses its existing drawing path.
    Command: CARGO_TARGET_DIR=target/7PH9X3-docs cargo test --offline --locked -p openburseg --features graphical --bin openburseg
    Result: pass
    Evidence: 66 passed, 63 ignored by default. Tests cover duplicate polls, inactivity at 2.75 and 3 seconds, renewed motion, gamepad input, dialog transitions and gameplay.
    Scope: graphical host.
    Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
    Result: pass
    Evidence: 1085 paths checked.
    Scope: source layout and documentation.
    Command: node --test web/gamepad.test.cjs
    Result: pass
    Evidence: 3 tests passed.
    Scope: web controller mappings.
    Command: CARGO_TARGET_DIR=target/7PH9X3-docs RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items
    Result: pass
    Evidence: workspace documentation generated.
    Scope: Rustdoc.
    Command: git diff --cached --check
    Result: pass
    Evidence: clean diff. Python tomllib parsed openburseg 0.4.0 in both Cargo files.
    Scope: implementation commit.
    Command: CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --offline --browser
    Result: pass
    Evidence: 805 Rust test passes, including macOS audio. Browser smoke checks passed. A temporary local wrapper limited cargo metadata to wasm32-unknown-unknown to use cached dependencies.
    Scope: public CI on macOS, without hosted actions or publication.
id_source: "generated"
---
## Summary

Use one inactivity timer for the menu arrow in 0.4.0.

## Scope

Host visibility across startup, menus and dialogs, motion and controller tests, local Cargo version 0.4.0. Latest user clarification supersedes the initial plan for gamepad input. Keep immediate hiding on gamepad presses and wait for new mouse movement.

## Plan

Replace menu and controller visibility resets with one three-second timeout. Test initial state, motion, expiration, dialog transitions and gameplay isolation. Set local version 0.4.0 and check local CI.

## Verify Steps

Run cargo test --offline --locked -p openburseg --features graphical --bin openburseg, source-check, public coverage with browser checks, workspace Rustdoc, version parity and git diff --check. Limit offline packaging metadata to wasm32 as needed.

## Verification

Pending execution.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-18T15:55:28.837Z — VERIFY — ok

By: CODER

Note: Local public CI passed with 805 Rust test passes and 86.9560% line coverage, browser smoke tests, 3 gamepad JS tests, 66 host tests, source quality, Rustdoc, 0.4.0 parity and whitespace checks.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T15:55:28.153Z, excerpt_hash=sha256:185b21419a6319127fc05991864ef9b57c35571f6533ecab3f9d8ca384cb0fcb

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612181550-63ERNF/blueprint/resolved-snapshot.json
- old_digest: f4fea7b4d4e0d91580e00d37ebd690a713f3fdd1830d98c53b0297b13e01411d
- current_digest: f4fea7b4d4e0d91580e00d37ebd690a713f3fdd1830d98c53b0297b13e01411d
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612181550-63ERNF

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612181550-63ERNF
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-18T15:55:38.637Z — VERIFY — ok

By: CODER

Note: OpenBurseg 0.4.0 keeps the menu arrow visible across transitions until three seconds of inactivity or a controller press. Implementation f86604c passed local public CI.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T15:55:28.923Z, excerpt_hash=sha256:185b21419a6319127fc05991864ef9b57c35571f6533ecab3f9d8ca384cb0fcb

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612181550-63ERNF/blueprint/resolved-snapshot.json
- old_digest: f4fea7b4d4e0d91580e00d37ebd690a713f3fdd1830d98c53b0297b13e01411d
- current_digest: f4fea7b4d4e0d91580e00d37ebd690a713f3fdd1830d98c53b0297b13e01411d
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612181550-63ERNF

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612181550-63ERNF --result verified-202612181550-63ERNF --commit 299f695d72c30e0206cb99e44567ec1c1b761c05
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the implementation commit to restore 0.3.5 behavior.

## Findings

The final user clarification keeps immediate gamepad dismissal. A shared deadline avoids accumulating elapsed time twice during startup and continues across screen transitions. Gameplay uses its existing drawing path.
Command: CARGO_TARGET_DIR=target/7PH9X3-docs cargo test --offline --locked -p openburseg --features graphical --bin openburseg
Result: pass
Evidence: 66 passed, 63 ignored by default. Tests cover duplicate polls, inactivity at 2.75 and 3 seconds, renewed motion, gamepad input, dialog transitions and gameplay.
Scope: graphical host.
Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
Result: pass
Evidence: 1085 paths checked.
Scope: source layout and documentation.
Command: node --test web/gamepad.test.cjs
Result: pass
Evidence: 3 tests passed.
Scope: web controller mappings.
Command: CARGO_TARGET_DIR=target/7PH9X3-docs RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items
Result: pass
Evidence: workspace documentation generated.
Scope: Rustdoc.
Command: git diff --cached --check
Result: pass
Evidence: clean diff. Python tomllib parsed openburseg 0.4.0 in both Cargo files.
Scope: implementation commit.
Command: CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --offline --browser
Result: pass
Evidence: 805 Rust test passes, including macOS audio. Browser smoke checks passed. A temporary local wrapper limited cargo metadata to wasm32-unknown-unknown to use cached dependencies.
Scope: public CI on macOS, without hosted actions or publication.
