---
id: "202701011207-A1YE2F"
title: "Restore smooth multiplayer building placement and correct camera shake drift"
result_summary: "verified-202701011207-A1YE2F"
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
  updated_at: "2027-01-01T12:07:40.018Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2027-01-01T12:12:07.181Z"
  updated_by: "CODER"
  note: "verified-202701011207-A1YE2F"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2027-01-01T12:11:56.399Z"
  updated_by: "EVALUATOR"
  note: "The regression tests reproduce both failures before the fix and pass with the corrected seat camera and smooth rendering."
  evaluated_sha: "ac35bd000cd7143632f989f914eb73a2c6d291a1"
  blueprint_digest: "4066a91df35c0ecd8241b2535a7b0280f05b01af265ab54d1a924f33b0146f35"
  evidence_refs:
    - ".agentplane/tasks/202701011207-A1YE2F/README.md"
    - ".agentplane/tasks/202701011207-A1YE2F/quality/20270101-121156399-recovery-context/quality-report.json"
    - ".agentplane/tasks/202701011207-A1YE2F/quality/20270101-121156399-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202701011207-A1YE2F/quality/20270101-121156399-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202701011207-A1YE2F/blueprint/resolved-snapshot.json"
    - "src/bin/host/tests.rs"
    - "src/presentation/live/placement_tests.rs"
    - "cargo check --offline --features graphical --bin openburseg"
  findings:
    - "The fixed zero origin applies only to seat offsets. The render copy preserves input and hover while compensating actual camera displacement. All modified files pass formatting checks."
commit:
  hash: "ac35bd000cd7143632f989f914eb73a2c6d291a1"
  message: "🐛 A1YE2F code: restore smooth placement and prevent multiplayer camera drift"
comments:
  -
    author: "CODER"
    body: "Start: Reproduce repeated impact drift and restore continuous grid placement using the approved local plan."
  -
    author: "CODER"
    body: "Verified: verified-202701011207-A1YE2F. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2027-01-01T12:07:47.130Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Reproduce repeated impact drift and restore continuous grid placement using the approved local plan."
  -
    type: "verify"
    at: "2027-01-01T12:11:42.269Z"
    author: "CODER"
    state: "ok"
    note: "cargo test --offline --features graphical --bin openburseg shake passed 2 tests. cargo test --offline --lib placement passed 33 tests. Additional navigation, frames and pointer suites passed 14, 22 and 25 tests. cargo check --offline --features graphical --bin openburseg passed. Changed files pass rustfmt and git diff --check. Workspace formatting differences are confined to four unchanged files."
  -
    type: "verify"
    at: "2027-01-01T12:11:50.838Z"
    author: "CODER"
    state: "ok"
    note: "verified-202701011207-A1YE2F"
  -
    type: "verify"
    at: "2027-01-01T12:12:00.402Z"
    author: "CODER"
    state: "ok"
    note: "verified-202701011207-A1YE2F"
  -
    type: "verify"
    at: "2027-01-01T12:12:07.181Z"
    author: "CODER"
    state: "ok"
    note: "verified-202701011207-A1YE2F"
  -
    type: "status"
    at: "2027-01-01T12:12:07.335Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202701011207-A1YE2F. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2027-01-01T12:12:07.337Z"
doc_updated_by: "CODER"
description: "Restore campaign-style continuous placement motion, correct persistent multiplayer shake displacement and verify overlapping impacts and alignment."
sections:
  Summary: "Restore smooth building placement and prevent persistent multiplayer camera displacement."
  Scope: "Local seat camera effects, placement projection and regression tests. Preserve game rules and network protocol."
  Plan: "Reproduce overlapping impacts and intermediate movement. Restore continuous motion and keep camera shake independent from grid placement. Run offline regression checks."
  Verify Steps: |-
    1. Run cargo test --offline --features graphical --bin openburseg shake to check overlapping impact recovery.
    2. Run cargo test --offline --lib placement to verify smooth motion and placement targeting.
    3. Run cargo fmt --all -- --check and git diff --check to verify formatting.
  Verification: |-
    Pending offline regression checks.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2027-01-01T12:11:42.269Z — VERIFY — ok

    By: CODER

    Note: cargo test --offline --features graphical --bin openburseg shake passed 2 tests. cargo test --offline --lib placement passed 33 tests. Additional navigation, frames and pointer suites passed 14, 22 and 25 tests. cargo check --offline --features graphical --bin openburseg passed. Changed files pass rustfmt and git diff --check. Workspace formatting differences are confined to four unchanged files.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2027-01-01T12:11:41.979Z, excerpt_hash=sha256:e4972060964a8ca0309e0539059020dc54179761d7f759f5310770392eba16b6

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202701011207-A1YE2F/blueprint/resolved-snapshot.json
    - old_digest: 4066a91df35c0ecd8241b2535a7b0280f05b01af265ab54d1a924f33b0146f35
    - current_digest: 4066a91df35c0ecd8241b2535a7b0280f05b01af265ab54d1a924f33b0146f35
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202701011207-A1YE2F

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202701011207-A1YE2F
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2027-01-01T12:11:50.838Z — VERIFY — ok

    By: CODER

    Note: verified-202701011207-A1YE2F
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2027-01-01T12:11:42.320Z, excerpt_hash=sha256:e4972060964a8ca0309e0539059020dc54179761d7f759f5310770392eba16b6

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202701011207-A1YE2F/blueprint/resolved-snapshot.json
    - old_digest: 4066a91df35c0ecd8241b2535a7b0280f05b01af265ab54d1a924f33b0146f35
    - current_digest: 4066a91df35c0ecd8241b2535a7b0280f05b01af265ab54d1a924f33b0146f35
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202701011207-A1YE2F

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202701011207-A1YE2F --result verified-202701011207-A1YE2F --commit ac35bd000cd7143632f989f914eb73a2c6d291a1
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2027-01-01T12:12:00.402Z — VERIFY — ok

    By: CODER

    Note: verified-202701011207-A1YE2F
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2027-01-01T12:11:50.890Z, excerpt_hash=sha256:e4972060964a8ca0309e0539059020dc54179761d7f759f5310770392eba16b6

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202701011207-A1YE2F/blueprint/resolved-snapshot.json
    - old_digest: 4066a91df35c0ecd8241b2535a7b0280f05b01af265ab54d1a924f33b0146f35
    - current_digest: 4066a91df35c0ecd8241b2535a7b0280f05b01af265ab54d1a924f33b0146f35
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202701011207-A1YE2F

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202701011207-A1YE2F --result verified-202701011207-A1YE2F --commit ac35bd000cd7143632f989f914eb73a2c6d291a1
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2027-01-01T12:12:07.181Z — VERIFY — ok

    By: CODER

    Note: verified-202701011207-A1YE2F
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2027-01-01T12:12:00.454Z, excerpt_hash=sha256:e4972060964a8ca0309e0539059020dc54179761d7f759f5310770392eba16b6

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202701011207-A1YE2F/blueprint/resolved-snapshot.json
    - old_digest: 4066a91df35c0ecd8241b2535a7b0280f05b01af265ab54d1a924f33b0146f35
    - current_digest: 4066a91df35c0ecd8241b2535a7b0280f05b01af265ab54d1a924f33b0146f35
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202701011207-A1YE2F

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202701011207-A1YE2F --result verified-202701011207-A1YE2F --commit 803f42eff33b5e83964733b04ba3331970c6ab44
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped code commit and rerun placement tests."
  Findings: |-
    Before the fix, overlapping impacts left (6, 1) pixels after recovery and the rendered cursor snapped to (576, 576) instead of (578, 576). Both regressions now pass. The seat uses a zero anchor and compensates only the clamped picture displacement. No live multiplayer match was run.

    Command: cargo fmt --all -- --check
    Result: fail
    Evidence: pre-existing differences only in cursor/art.rs, cursor.rs, combat.rs and starport.rs.
    Scope: unrelated files left untouched. Targeted rustfmt with --edition 2021 --config skip_children=true --check passed for all seven modified Rust files. git diff --check passed.
id_source: "generated"
---
## Summary

Restore smooth building placement and prevent persistent multiplayer camera displacement.

## Scope

Local seat camera effects, placement projection and regression tests. Preserve game rules and network protocol.

## Plan

Reproduce overlapping impacts and intermediate movement. Restore continuous motion and keep camera shake independent from grid placement. Run offline regression checks.

## Verify Steps

1. Run cargo test --offline --features graphical --bin openburseg shake to check overlapping impact recovery.
2. Run cargo test --offline --lib placement to verify smooth motion and placement targeting.
3. Run cargo fmt --all -- --check and git diff --check to verify formatting.

## Verification

Pending offline regression checks.

<!-- BEGIN VERIFICATION RESULTS -->
### 2027-01-01T12:11:42.269Z — VERIFY — ok

By: CODER

Note: cargo test --offline --features graphical --bin openburseg shake passed 2 tests. cargo test --offline --lib placement passed 33 tests. Additional navigation, frames and pointer suites passed 14, 22 and 25 tests. cargo check --offline --features graphical --bin openburseg passed. Changed files pass rustfmt and git diff --check. Workspace formatting differences are confined to four unchanged files.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2027-01-01T12:11:41.979Z, excerpt_hash=sha256:e4972060964a8ca0309e0539059020dc54179761d7f759f5310770392eba16b6

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202701011207-A1YE2F/blueprint/resolved-snapshot.json
- old_digest: 4066a91df35c0ecd8241b2535a7b0280f05b01af265ab54d1a924f33b0146f35
- current_digest: 4066a91df35c0ecd8241b2535a7b0280f05b01af265ab54d1a924f33b0146f35
- route_changed: no
- safe_command: agentplane blueprint snapshot 202701011207-A1YE2F

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202701011207-A1YE2F
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2027-01-01T12:11:50.838Z — VERIFY — ok

By: CODER

Note: verified-202701011207-A1YE2F
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2027-01-01T12:11:42.320Z, excerpt_hash=sha256:e4972060964a8ca0309e0539059020dc54179761d7f759f5310770392eba16b6

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202701011207-A1YE2F/blueprint/resolved-snapshot.json
- old_digest: 4066a91df35c0ecd8241b2535a7b0280f05b01af265ab54d1a924f33b0146f35
- current_digest: 4066a91df35c0ecd8241b2535a7b0280f05b01af265ab54d1a924f33b0146f35
- route_changed: no
- safe_command: agentplane blueprint snapshot 202701011207-A1YE2F

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202701011207-A1YE2F --result verified-202701011207-A1YE2F --commit ac35bd000cd7143632f989f914eb73a2c6d291a1
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2027-01-01T12:12:00.402Z — VERIFY — ok

By: CODER

Note: verified-202701011207-A1YE2F
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2027-01-01T12:11:50.890Z, excerpt_hash=sha256:e4972060964a8ca0309e0539059020dc54179761d7f759f5310770392eba16b6

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202701011207-A1YE2F/blueprint/resolved-snapshot.json
- old_digest: 4066a91df35c0ecd8241b2535a7b0280f05b01af265ab54d1a924f33b0146f35
- current_digest: 4066a91df35c0ecd8241b2535a7b0280f05b01af265ab54d1a924f33b0146f35
- route_changed: no
- safe_command: agentplane blueprint snapshot 202701011207-A1YE2F

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202701011207-A1YE2F --result verified-202701011207-A1YE2F --commit ac35bd000cd7143632f989f914eb73a2c6d291a1
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2027-01-01T12:12:07.181Z — VERIFY — ok

By: CODER

Note: verified-202701011207-A1YE2F
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2027-01-01T12:12:00.454Z, excerpt_hash=sha256:e4972060964a8ca0309e0539059020dc54179761d7f759f5310770392eba16b6

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202701011207-A1YE2F/blueprint/resolved-snapshot.json
- old_digest: 4066a91df35c0ecd8241b2535a7b0280f05b01af265ab54d1a924f33b0146f35
- current_digest: 4066a91df35c0ecd8241b2535a7b0280f05b01af265ab54d1a924f33b0146f35
- route_changed: no
- safe_command: agentplane blueprint snapshot 202701011207-A1YE2F

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202701011207-A1YE2F --result verified-202701011207-A1YE2F --commit 803f42eff33b5e83964733b04ba3331970c6ab44
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped code commit and rerun placement tests.

## Findings

Before the fix, overlapping impacts left (6, 1) pixels after recovery and the rendered cursor snapped to (576, 576) instead of (578, 576). Both regressions now pass. The seat uses a zero anchor and compensates only the clamped picture displacement. No live multiplayer match was run.

Command: cargo fmt --all -- --check
Result: fail
Evidence: pre-existing differences only in cursor/art.rs, cursor.rs, combat.rs and starport.rs.
Scope: unrelated files left untouched. Targeted rustfmt with --edition 2021 --config skip_children=true --check passed for all seven modified Rust files. git diff --check passed.
