---
id: "202701011432-2PC49D"
title: "Raise shared structure capacity to 1024 and widen building counts"
result_summary: "verified-202701011432-2PC49D"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 25
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2027-01-01T14:33:00.564Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2027-01-01T14:42:00.275Z"
  updated_by: "CODER"
  note: "verified-202701011432-2PC49D"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2027-01-01T14:41:48.467Z"
  updated_by: "EVALUATOR"
  note: "The shared capacity and widened counts cover both modes. All default library tests pass."
  evaluated_sha: "dd0c5b603f7462a5d9fc8b5621005f3741d60eca"
  blueprint_digest: "9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c"
  evidence_refs:
    - ".agentplane/tasks/202701011432-2PC49D/README.md"
    - ".agentplane/tasks/202701011432-2PC49D/quality/20270101-144148467-recovery-context/quality-report.json"
    - ".agentplane/tasks/202701011432-2PC49D/quality/20270101-144148467-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202701011432-2PC49D/quality/20270101-144148467-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202701011432-2PC49D/blueprint/resolved-snapshot.json"
    - "cargo test --offline --lib"
    - "src/world/network_tests.rs"
  findings:
    - "The allocation iterator excludes the three legacy terrain ranks. Tests verify admission refusal and reuse, save counter conversion and network transfer including the full flag."
commit:
  hash: "dd0c5b603f7462a5d9fc8b5621005f3741d60eca"
  message: "🏗️ 2PC49D code: support 1024 structures and 16-bit counts in campaign and multiplayer"
comments:
  -
    author: "CODER"
    body: "Start: Implement approved shared capacity, counter and compatibility changes with tests."
  -
    author: "CODER"
    body: "Blocked: Existing scenario roster fixture generates too few sites to cover the new boundary. Expand it within the approved test plan."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Blocked: Command: cargo test --offline --lib large_bases. Result: fail. Evidence: E0502. Scope: release the test host asset borrow before building projections."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Blocked: Command: cargo test --offline --lib. Result: fail. Evidence: network::qualification::parity matched both simulations but differed from the rules 13 digest after the rules 14 bump. Scope: refresh the versioned wire trace and rerun."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Blocked: Command: ap commit with world scope. Result: fail. Evidence: commit-msg requires code scope for this task. Scope: retry with code scope."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: verified-202701011432-2PC49D. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2027-01-01T14:33:00.945Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement approved shared capacity, counter and compatibility changes with tests."
  -
    type: "status"
    at: "2027-01-01T14:35:37.048Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Existing scenario roster fixture generates too few sites to cover the new boundary. Expand it within the approved test plan."
  -
    type: "status"
    at: "2027-01-01T14:35:49.888Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "status"
    at: "2027-01-01T14:36:41.406Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Command: cargo test --offline --lib large_bases. Result: fail. Evidence: E0502. Scope: release the test host asset borrow before building projections."
  -
    type: "status"
    at: "2027-01-01T14:36:41.971Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "status"
    at: "2027-01-01T14:39:24.377Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Command: cargo test --offline --lib. Result: fail. Evidence: network::qualification::parity matched both simulations but differed from the rules 13 digest after the rules 14 bump. Scope: refresh the versioned wire trace and rerun."
  -
    type: "status"
    at: "2027-01-01T14:39:25.630Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "status"
    at: "2027-01-01T14:41:10.153Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Command: ap commit with world scope. Result: fail. Evidence: commit-msg requires code scope for this task. Scope: retry with code scope."
  -
    type: "status"
    at: "2027-01-01T14:41:10.962Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2027-01-01T14:41:37.797Z"
    author: "CODER"
    state: "ok"
    note: "cargo test --offline --lib passed 911 tests with 20 ignored by default. git diff --check and formatting checks passed. Verified legacy save import and network rules 14 parity."
  -
    type: "verify"
    at: "2027-01-01T14:41:42.199Z"
    author: "CODER"
    state: "ok"
    note: "verified-202701011432-2PC49D"
  -
    type: "verify"
    at: "2027-01-01T14:41:49.192Z"
    author: "CODER"
    state: "ok"
    note: "verified-202701011432-2PC49D"
  -
    type: "verify"
    at: "2027-01-01T14:41:52.854Z"
    author: "CODER"
    state: "ok"
    note: "verified-202701011432-2PC49D"
  -
    type: "verify"
    at: "2027-01-01T14:42:00.275Z"
    author: "CODER"
    state: "ok"
    note: "verified-202701011432-2PC49D"
  -
    type: "status"
    at: "2027-01-01T14:42:00.414Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202701011432-2PC49D. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2027-01-01T14:42:00.415Z"
doc_updated_by: "CODER"
description: "Support 1024 ordinary structures in campaign and multiplayer, preserve special structures and legacy saves, test boundaries."
sections:
  Summary: |-
    Raise shared structure capacity to 1024 and widen building counts

    Support 1024 ordinary structures in campaign and multiplayer, preserve special structures and legacy saves, test boundaries.
  Scope: |-
    - In scope: Support 1024 ordinary structures in campaign and multiplayer, preserve special structures and legacy saves, test boundaries.
    - Out of scope: unrelated refactors not required for "Raise shared structure capacity to 1024 and widen building counts".
  Plan: "Widen counts, preserve legacy slots and saves, expand the shared pool and validate campaign and network boundaries."
  Verify Steps: "Run cargo test --offline --lib for shared world capacity, network and save regressions. Run git diff --check for whitespace."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2027-01-01T14:41:37.797Z — VERIFY — ok

    By: CODER

    Note: cargo test --offline --lib passed 911 tests with 20 ignored by default. git diff --check and formatting checks passed. Verified legacy save import and network rules 14 parity.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2027-01-01T14:41:37.395Z, excerpt_hash=sha256:9ea1fabd99b73cb8b3f1f8be1d6acb59ec87e64e23e3a689ae87777147852033

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202701011432-2PC49D/blueprint/resolved-snapshot.json
    - old_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
    - current_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202701011432-2PC49D

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202701011432-2PC49D
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2027-01-01T14:41:42.199Z — VERIFY — ok

    By: CODER

    Note: verified-202701011432-2PC49D
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2027-01-01T14:41:37.861Z, excerpt_hash=sha256:9ea1fabd99b73cb8b3f1f8be1d6acb59ec87e64e23e3a689ae87777147852033

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202701011432-2PC49D/blueprint/resolved-snapshot.json
    - old_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
    - current_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202701011432-2PC49D

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202701011432-2PC49D --result verified-202701011432-2PC49D --commit dd0c5b603f7462a5d9fc8b5621005f3741d60eca
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2027-01-01T14:41:49.192Z — VERIFY — ok

    By: CODER

    Note: verified-202701011432-2PC49D
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2027-01-01T14:41:42.282Z, excerpt_hash=sha256:9ea1fabd99b73cb8b3f1f8be1d6acb59ec87e64e23e3a689ae87777147852033

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202701011432-2PC49D/blueprint/resolved-snapshot.json
    - old_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
    - current_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202701011432-2PC49D

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202701011432-2PC49D --result verified-202701011432-2PC49D --commit dd0c5b603f7462a5d9fc8b5621005f3741d60eca
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2027-01-01T14:41:52.854Z — VERIFY — ok

    By: CODER

    Note: verified-202701011432-2PC49D
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2027-01-01T14:41:49.264Z, excerpt_hash=sha256:9ea1fabd99b73cb8b3f1f8be1d6acb59ec87e64e23e3a689ae87777147852033

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202701011432-2PC49D/blueprint/resolved-snapshot.json
    - old_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
    - current_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202701011432-2PC49D

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202701011432-2PC49D --result verified-202701011432-2PC49D --commit dd0c5b603f7462a5d9fc8b5621005f3741d60eca
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2027-01-01T14:42:00.275Z — VERIFY — ok

    By: CODER

    Note: verified-202701011432-2PC49D
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2027-01-01T14:41:52.927Z, excerpt_hash=sha256:9ea1fabd99b73cb8b3f1f8be1d6acb59ec87e64e23e3a689ae87777147852033

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202701011432-2PC49D/blueprint/resolved-snapshot.json
    - old_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
    - current_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202701011432-2PC49D

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202701011432-2PC49D --result verified-202701011432-2PC49D --commit 0fc464a4186550616389a81fd55027fae0aec957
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
    Command: cargo test --offline --lib. Result: fail. Evidence: scenario_roster_skips_structures_beyond_the_general_admission_limit only generated 121 sites. Scope: update test map to exercise the approved 1024 boundary.
    Command: cargo test --offline --lib large_bases. Result: fail. Evidence: E0502. Scope: release the test host asset borrow before building projections.
    Command: cargo test --offline --lib. Result: fail. Evidence: network::qualification::parity matched both simulations but differed from the rules 13 digest after the rules 14 bump. Scope: refresh the versioned wire trace and rerun.
    Command: ap commit with world scope. Result: fail. Evidence: commit-msg requires code scope for this task. Scope: retry with code scope.

    Command: cargo test --offline --lib
    Result: pass
    Evidence: 888 game and 23 extractor tests passed, 20 ignored by default. Rules 14 parity and large snapshot transfers passed. A pre-change paused save was separately decoded and re-encoded identically to the new equivalent.
    Scope: 1024 shared slots, 1025th rejection, terrain, legacy counts, power, multiplayer snapshots at 256/512/1024. No external relay or prolonged load run.

    Command: git diff --check
    Result: pass
    Evidence: no whitespace errors.
    Scope: implementation and task changes.
id_source: "generated"
---
## Summary

Raise shared structure capacity to 1024 and widen building counts

Support 1024 ordinary structures in campaign and multiplayer, preserve special structures and legacy saves, test boundaries.

## Scope

- In scope: Support 1024 ordinary structures in campaign and multiplayer, preserve special structures and legacy saves, test boundaries.
- Out of scope: unrelated refactors not required for "Raise shared structure capacity to 1024 and widen building counts".

## Plan

Widen counts, preserve legacy slots and saves, expand the shared pool and validate campaign and network boundaries.

## Verify Steps

Run cargo test --offline --lib for shared world capacity, network and save regressions. Run git diff --check for whitespace.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2027-01-01T14:41:37.797Z — VERIFY — ok

By: CODER

Note: cargo test --offline --lib passed 911 tests with 20 ignored by default. git diff --check and formatting checks passed. Verified legacy save import and network rules 14 parity.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2027-01-01T14:41:37.395Z, excerpt_hash=sha256:9ea1fabd99b73cb8b3f1f8be1d6acb59ec87e64e23e3a689ae87777147852033

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202701011432-2PC49D/blueprint/resolved-snapshot.json
- old_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
- current_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202701011432-2PC49D

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202701011432-2PC49D
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2027-01-01T14:41:42.199Z — VERIFY — ok

By: CODER

Note: verified-202701011432-2PC49D
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2027-01-01T14:41:37.861Z, excerpt_hash=sha256:9ea1fabd99b73cb8b3f1f8be1d6acb59ec87e64e23e3a689ae87777147852033

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202701011432-2PC49D/blueprint/resolved-snapshot.json
- old_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
- current_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202701011432-2PC49D

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202701011432-2PC49D --result verified-202701011432-2PC49D --commit dd0c5b603f7462a5d9fc8b5621005f3741d60eca
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2027-01-01T14:41:49.192Z — VERIFY — ok

By: CODER

Note: verified-202701011432-2PC49D
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2027-01-01T14:41:42.282Z, excerpt_hash=sha256:9ea1fabd99b73cb8b3f1f8be1d6acb59ec87e64e23e3a689ae87777147852033

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202701011432-2PC49D/blueprint/resolved-snapshot.json
- old_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
- current_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202701011432-2PC49D

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202701011432-2PC49D --result verified-202701011432-2PC49D --commit dd0c5b603f7462a5d9fc8b5621005f3741d60eca
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2027-01-01T14:41:52.854Z — VERIFY — ok

By: CODER

Note: verified-202701011432-2PC49D
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2027-01-01T14:41:49.264Z, excerpt_hash=sha256:9ea1fabd99b73cb8b3f1f8be1d6acb59ec87e64e23e3a689ae87777147852033

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202701011432-2PC49D/blueprint/resolved-snapshot.json
- old_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
- current_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202701011432-2PC49D

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202701011432-2PC49D --result verified-202701011432-2PC49D --commit dd0c5b603f7462a5d9fc8b5621005f3741d60eca
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2027-01-01T14:42:00.275Z — VERIFY — ok

By: CODER

Note: verified-202701011432-2PC49D
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2027-01-01T14:41:52.927Z, excerpt_hash=sha256:9ea1fabd99b73cb8b3f1f8be1d6acb59ec87e64e23e3a689ae87777147852033

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202701011432-2PC49D/blueprint/resolved-snapshot.json
- old_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
- current_digest: 9a434dab3964d8e2f58d2e7330f940f20dca80ca1d5ca30c0d078aefa9af1a8c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202701011432-2PC49D

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202701011432-2PC49D --result verified-202701011432-2PC49D --commit 0fc464a4186550616389a81fd55027fae0aec957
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

Command: cargo test --offline --lib. Result: fail. Evidence: scenario_roster_skips_structures_beyond_the_general_admission_limit only generated 121 sites. Scope: update test map to exercise the approved 1024 boundary.
Command: cargo test --offline --lib large_bases. Result: fail. Evidence: E0502. Scope: release the test host asset borrow before building projections.
Command: cargo test --offline --lib. Result: fail. Evidence: network::qualification::parity matched both simulations but differed from the rules 13 digest after the rules 14 bump. Scope: refresh the versioned wire trace and rerun.
Command: ap commit with world scope. Result: fail. Evidence: commit-msg requires code scope for this task. Scope: retry with code scope.

Command: cargo test --offline --lib
Result: pass
Evidence: 888 game and 23 extractor tests passed, 20 ignored by default. Rules 14 parity and large snapshot transfers passed. A pre-change paused save was separately decoded and re-encoded identically to the new equivalent.
Scope: 1024 shared slots, 1025th rejection, terrain, legacy counts, power, multiplayer snapshots at 256/512/1024. No external relay or prolonged load run.

Command: git diff --check
Result: pass
Evidence: no whitespace errors.
Scope: implementation and task changes.
