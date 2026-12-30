---
id: "202612300602-0NPQXN"
title: "Align multiplayer controls with campaign input"
result_summary: "verified-202612300602-0NPQXN"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-30T06:02:18.376Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T06:07:50.125Z"
  updated_by: "CODER"
  note: "verified-202612300602-0NPQXN"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T06:07:41.461Z"
  updated_by: "EVALUATOR"
  note: "Verified controls against campaign targeting, focus, pointer ownership and production behavior."
  evaluated_sha: "a17fbaea5daf0ef8701b7ecf9adf5829a4ccc1f9"
  blueprint_digest: "eaebc02799053fbcbde7c9b84e30a46bfa81cbc56d41baa51e9edb2f0895181b"
  evidence_refs:
    - ".agentplane/tasks/202612300602-0NPQXN/README.md"
    - ".agentplane/tasks/202612300602-0NPQXN/quality/20261230-060741461-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612300602-0NPQXN/quality/20261230-060741461-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612300602-0NPQXN/quality/20261230-060741461-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612300602-0NPQXN/blueprint/resolved-snapshot.json"
    - "src/world/network_tests/seats.rs"
  findings:
    - "Network orders remain authoritative and P toggles a local menu. Projected targets match mouse hits and recall preserves camera position."
commit:
  hash: "941778baf249f909432c4c607ecead4f58945143"
  message: "🧩 0NPQXN task: record campaign control parity tests and target checks"
comments:
  -
    author: "CODER"
    body: "Start: Align multiplayer control dispatch with campaign while retaining authoritative network orders."
  -
    author: "CODER"
    body: "Verified: verified-202612300602-0NPQXN. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-30T06:02:18.764Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Align multiplayer control dispatch with campaign while retaining authoritative network orders."
  -
    type: "verify"
    at: "2026-12-30T06:07:40.951Z"
    author: "CODER"
    state: "ok"
    note: "111 network and 91 graphical tests passed including 27 pointer tests. Both target checks and whitespace pass. Optional source scanner findings are outside edited files."
  -
    type: "verify"
    at: "2026-12-30T06:07:50.125Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612300602-0NPQXN"
  -
    type: "status"
    at: "2026-12-30T06:07:50.274Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612300602-0NPQXN. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-30T06:07:50.274Z"
doc_updated_by: "CODER"
description: "Use campaign pointer and camera geometry, selection shortcuts, placement transitions, production input, zoom and menu shortcuts in multiplayer. Update controls documentation and tests."
sections:
  Summary: |-
    Align multiplayer controls with campaign input

    Use campaign pointer and camera geometry, selection shortcuts, placement transitions, production input, zoom and menu shortcuts in multiplayer. Update controls documentation and tests.
  Scope: |-
    - In scope: Use campaign pointer and camera geometry, selection shortcuts, placement transitions, production input, zoom and menu shortcuts in multiplayer. Update controls documentation and tests.
    - Out of scope: unrelated refactors not required for "Align multiplayer controls with campaign input".
  Plan: "Match campaign targeting, physical pointer ownership, focus guards and recall, placement and portrait transitions, production panel edges, zoom coverage and P menu. Keep multiplayer authority and live simulation. Share mechanisms, document and test."
  Verify Steps: "Run cargo test --offline --features graphical --bin openburseg pointer, cargo test --offline --lib network, cargo check --offline --features graphical --bin openburseg for native and wasm32-unknown-unknown and git diff --check. Cover pointer confirmation, panel and focus transitions."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T06:07:40.951Z — VERIFY — ok

    By: CODER

    Note: 111 network and 91 graphical tests passed including 27 pointer tests. Both target checks and whitespace pass. Optional source scanner findings are outside edited files.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:07:40.620Z, excerpt_hash=sha256:bae0ece306f8f494b5d617f0b45d3c3163236c7aa9588f032b499738da185b6a

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300602-0NPQXN/blueprint/resolved-snapshot.json
    - old_digest: eaebc02799053fbcbde7c9b84e30a46bfa81cbc56d41baa51e9edb2f0895181b
    - current_digest: eaebc02799053fbcbde7c9b84e30a46bfa81cbc56d41baa51e9edb2f0895181b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300602-0NPQXN

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612300602-0NPQXN
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-30T06:07:50.125Z — VERIFY — ok

    By: CODER

    Note: verified-202612300602-0NPQXN
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:07:41.005Z, excerpt_hash=sha256:bae0ece306f8f494b5d617f0b45d3c3163236c7aa9588f032b499738da185b6a

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300602-0NPQXN/blueprint/resolved-snapshot.json
    - old_digest: eaebc02799053fbcbde7c9b84e30a46bfa81cbc56d41baa51e9edb2f0895181b
    - current_digest: eaebc02799053fbcbde7c9b84e30a46bfa81cbc56d41baa51e9edb2f0895181b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300602-0NPQXN

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300602-0NPQXN --result verified-202612300602-0NPQXN --commit 941778baf249f909432c4c607ecead4f58945143
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    Command: cargo test --offline --lib network
    Result: pass
    Evidence: 111 passed, 15 ignored. Confirmed recall has no camera destination and panel, ready yard and palace targeting protect selection. Ready yard accepts its portrait origin.
    Scope: Network scene, simulation, replication and integration tests.

    Command: cargo test --offline --features graphical --bin openburseg pointer
    Result: pass
    Evidence: 27 passed, 3 ignored. Covered projected target coordinates, held entry buttons, radar release, and controller navigation.
    Scope: Shared pointer code and campaign input.

    Command: cargo test --offline --features graphical --bin openburseg
    Result: pass
    Evidence: 91 passed, 63 ignored by default.
    Scope: Graphical binary tests. No manual multiplayer or physical controller session.

    Command: cargo check --offline --features graphical --bin openburseg
    Result: pass
    Evidence: Finished dev profile.
    Scope: Native game and multiplayer seat.

    Command: cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
    Result: pass
    Evidence: Finished dev profile.
    Scope: Browser game and multiplayer seat.

    Command: git diff --check && git diff --cached --check
    Result: pass
    Evidence: No whitespace issues.
    Scope: Changed paths.

    Command: target/cargo/debug/openburseg-source-check
    Result: fail
    Evidence: 34 existing issues outside modified files. Six documentation findings resolved in touched files.
    Scope: Optional repository-wide source quality scan.
extensions:
  implementation_commit:
    hash: "a17fbaea5daf0ef8701b7ecf9adf5829a4ccc1f9"
    message: "🎮 0NPQXN code: align multiplayer targeting, focus and production controls with campaign"
id_source: "generated"
---
## Summary

Align multiplayer controls with campaign input

Use campaign pointer and camera geometry, selection shortcuts, placement transitions, production input, zoom and menu shortcuts in multiplayer. Update controls documentation and tests.

## Scope

- In scope: Use campaign pointer and camera geometry, selection shortcuts, placement transitions, production input, zoom and menu shortcuts in multiplayer. Update controls documentation and tests.
- Out of scope: unrelated refactors not required for "Align multiplayer controls with campaign input".

## Plan

Match campaign targeting, physical pointer ownership, focus guards and recall, placement and portrait transitions, production panel edges, zoom coverage and P menu. Keep multiplayer authority and live simulation. Share mechanisms, document and test.

## Verify Steps

Run cargo test --offline --features graphical --bin openburseg pointer, cargo test --offline --lib network, cargo check --offline --features graphical --bin openburseg for native and wasm32-unknown-unknown and git diff --check. Cover pointer confirmation, panel and focus transitions.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T06:07:40.951Z — VERIFY — ok

By: CODER

Note: 111 network and 91 graphical tests passed including 27 pointer tests. Both target checks and whitespace pass. Optional source scanner findings are outside edited files.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:07:40.620Z, excerpt_hash=sha256:bae0ece306f8f494b5d617f0b45d3c3163236c7aa9588f032b499738da185b6a

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300602-0NPQXN/blueprint/resolved-snapshot.json
- old_digest: eaebc02799053fbcbde7c9b84e30a46bfa81cbc56d41baa51e9edb2f0895181b
- current_digest: eaebc02799053fbcbde7c9b84e30a46bfa81cbc56d41baa51e9edb2f0895181b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300602-0NPQXN

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612300602-0NPQXN
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-30T06:07:50.125Z — VERIFY — ok

By: CODER

Note: verified-202612300602-0NPQXN
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:07:41.005Z, excerpt_hash=sha256:bae0ece306f8f494b5d617f0b45d3c3163236c7aa9588f032b499738da185b6a

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300602-0NPQXN/blueprint/resolved-snapshot.json
- old_digest: eaebc02799053fbcbde7c9b84e30a46bfa81cbc56d41baa51e9edb2f0895181b
- current_digest: eaebc02799053fbcbde7c9b84e30a46bfa81cbc56d41baa51e9edb2f0895181b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300602-0NPQXN

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300602-0NPQXN --result verified-202612300602-0NPQXN --commit 941778baf249f909432c4c607ecead4f58945143
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Command: cargo test --offline --lib network
Result: pass
Evidence: 111 passed, 15 ignored. Confirmed recall has no camera destination and panel, ready yard and palace targeting protect selection. Ready yard accepts its portrait origin.
Scope: Network scene, simulation, replication and integration tests.

Command: cargo test --offline --features graphical --bin openburseg pointer
Result: pass
Evidence: 27 passed, 3 ignored. Covered projected target coordinates, held entry buttons, radar release, and controller navigation.
Scope: Shared pointer code and campaign input.

Command: cargo test --offline --features graphical --bin openburseg
Result: pass
Evidence: 91 passed, 63 ignored by default.
Scope: Graphical binary tests. No manual multiplayer or physical controller session.

Command: cargo check --offline --features graphical --bin openburseg
Result: pass
Evidence: Finished dev profile.
Scope: Native game and multiplayer seat.

Command: cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
Result: pass
Evidence: Finished dev profile.
Scope: Browser game and multiplayer seat.

Command: git diff --check && git diff --cached --check
Result: pass
Evidence: No whitespace issues.
Scope: Changed paths.

Command: target/cargo/debug/openburseg-source-check
Result: fail
Evidence: 34 existing issues outside modified files. Six documentation findings resolved in touched files.
Scope: Optional repository-wide source quality scan.
