---
id: "202612170655-FH63RN"
title: "Show the white pointer over the clickable radar"
result_summary: "verified-202612170655-FH63RN"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 16
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "cargo check --offline --locked --features graphical --bin openburseg"
  - "cargo test --offline --locked --features graphical --bin openburseg host::tests::pointer"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T06:56:16.270Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T07:08:08.805Z"
  updated_by: "CODER"
  note: "verified-202612170655-FH63RN"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T07:07:49.951Z"
  updated_by: "EVALUATOR"
  note: "The Extended radar pointer meets the approved behavior and the source, host, and whitespace checks pass."
  evaluated_sha: "607b394bee06d8178ba665d906021034af2327da"
  blueprint_digest: "5cd3a14bf7e05a7c74d8c67b3047da186b1af921b048be861f3ca994f6806fba"
  evidence_refs:
    - ".agentplane/tasks/202612170655-FH63RN/README.md"
    - ".agentplane/tasks/202612170655-FH63RN/quality/20261217-070749951-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612170655-FH63RN/quality/20261217-070749951-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612170655-FH63RN/quality/20261217-070749951-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612170655-FH63RN/blueprint/resolved-snapshot.json"
    - "5ddc7bee942a"
    - "607b394bee06"
    - "cargo test --offline --locked --features graphical --bin openburseg host::tests::pointer"
    - "cargo check --offline --locked --features graphical --bin openburseg"
    - "cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check"
    - "git diff --check"
    - "ap doctor"
    - "node .agentplane/policy/check-routing.mjs"
  findings:
    - "Input and presentation share the radar hit test. The synthetic regression verifies the white arrow, its exact right boundary, and restoration when the radar is hidden."
    - "Both radar helpers have the Rustdoc required by the source check."
commit:
  hash: "607b394bee06d8178ba665d906021034af2327da"
  message: "🧩 FH63RN code: describe the radar pointer helpers"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Blocked: implementation is verified and committed; AgentPlane evaluator requires the six tracked changes from the separate rendering work to be settled before closeout."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: verified-202612170655-FH63RN. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-17T06:56:20.568Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-17T06:59:16.640Z"
    author: "CODER"
    state: "ok"
    note: "Confirmed the radar hover arrow and restoration at the boundary and when the radar is hidden. Graphical host and whitespace checks passed."
  -
    type: "verify"
    at: "2026-12-17T06:59:20.830Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612170655-FH63RN"
  -
    type: "status"
    at: "2026-12-17T06:59:54.912Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: implementation is verified and committed; AgentPlane evaluator requires the six tracked changes from the separate rendering work to be settled before closeout."
  -
    type: "status"
    at: "2026-12-17T07:05:54.266Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "status"
    at: "2026-12-17T07:07:41.258Z"
    author: "CODER"
    from: "DOING"
    to: "DOING"
  -
    type: "verify"
    at: "2026-12-17T07:07:57.364Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612170655-FH63RN"
  -
    type: "verify"
    at: "2026-12-17T07:08:08.805Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612170655-FH63RN"
  -
    type: "status"
    at: "2026-12-17T07:08:08.921Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612170655-FH63RN. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-17T07:08:08.922Z"
doc_updated_by: "CODER"
description: "Use the existing radar hit test to show the white mouse arrow over the clickable Extended battlefield radar and restore the gameplay cursor outside it. Keep radar camera clicks and other pointer behavior intact."
sections:
  Summary: |-
    Show the white pointer over the clickable radar

    Use the existing radar hit test to show the white mouse arrow over the clickable Extended battlefield radar and restore the gameplay cursor outside it. Keep radar camera clicks and other pointer behavior intact.
  Scope: |-
    - In scope: Use the existing radar hit test to show the white mouse arrow over the clickable Extended battlefield radar and restore the gameplay cursor outside it. Keep radar camera clicks and other pointer behavior intact.
    - Out of scope: unrelated refactors not required for "Show the white pointer over the clickable radar".
  Plan: "1. Use the current Extended radar hit to select the white pointer and preserve the camera click. 2. Verify entry, exit, and visibility against a published radar and compile the graphical host."
  Verify Steps: |-
    1. Run `cargo test --offline --locked --features graphical --bin openburseg host::tests::pointer`. The radar regression must cover entry, exit, and a hidden radar using synthetic resources.
    2. Run `cargo check --offline --locked --features graphical --bin openburseg` to compile the native overlay integration.
    3. Run `git diff --check` to verify patch whitespace.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T06:59:16.640Z — VERIFY — ok

    By: CODER

    Note: Confirmed the radar hover arrow and restoration at the boundary and when the radar is hidden. Graphical host and whitespace checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T06:56:20.568Z, excerpt_hash=sha256:1c1f38bd05837fe9068a178bd856c838e4df1a261c852e7fde9c2d1344ab2903

    Details:

    Command: cargo test --offline --locked --features graphical --bin openburseg host::tests::pointer
    Result: pass
    Evidence: 4 passed and 3 pre-existing asset/device tests ignored. The regression verifies hover, exact right boundary, and a hidden radar.
    Scope: host pointer and radar hit behavior, including white arrow presentation in the test renderer.

    Command: cargo check --offline --locked --features graphical --bin openburseg
    Result: pass
    Evidence: the graphical binary compiled.
    Scope: the native Extended presentation call and overlay fallback.

    Command: git diff --check
    Result: pass
    Evidence: no whitespace errors.
    Scope: the working patch before commit.

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170655-FH63RN/blueprint/resolved-snapshot.json
    - old_digest: 5cd3a14bf7e05a7c74d8c67b3047da186b1af921b048be861f3ca994f6806fba
    - current_digest: 5cd3a14bf7e05a7c74d8c67b3047da186b1af921b048be861f3ca994f6806fba
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170655-FH63RN

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612170655-FH63RN
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-17T06:59:20.830Z — VERIFY — ok

    By: CODER

    Note: verified-202612170655-FH63RN
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T06:59:16.697Z, excerpt_hash=sha256:1c1f38bd05837fe9068a178bd856c838e4df1a261c852e7fde9c2d1344ab2903

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170655-FH63RN/blueprint/resolved-snapshot.json
    - old_digest: 5cd3a14bf7e05a7c74d8c67b3047da186b1af921b048be861f3ca994f6806fba
    - current_digest: 5cd3a14bf7e05a7c74d8c67b3047da186b1af921b048be861f3ca994f6806fba
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170655-FH63RN

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612170655-FH63RN --result verified-202612170655-FH63RN --commit 5ddc7bee942a744128fd0bdf04ccf7a4a00a4837
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-17T07:07:57.364Z — VERIFY — ok

    By: CODER

    Note: verified-202612170655-FH63RN
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:07:41.258Z, excerpt_hash=sha256:1c1f38bd05837fe9068a178bd856c838e4df1a261c852e7fde9c2d1344ab2903

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170655-FH63RN/blueprint/resolved-snapshot.json
    - old_digest: 5cd3a14bf7e05a7c74d8c67b3047da186b1af921b048be861f3ca994f6806fba
    - current_digest: 5cd3a14bf7e05a7c74d8c67b3047da186b1af921b048be861f3ca994f6806fba
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170655-FH63RN

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612170655-FH63RN --result verified-202612170655-FH63RN --commit 607b394bee06d8178ba665d906021034af2327da
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-17T07:08:08.805Z — VERIFY — ok

    By: CODER

    Note: verified-202612170655-FH63RN
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:07:57.421Z, excerpt_hash=sha256:1c1f38bd05837fe9068a178bd856c838e4df1a261c852e7fde9c2d1344ab2903

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170655-FH63RN/blueprint/resolved-snapshot.json
    - old_digest: 5cd3a14bf7e05a7c74d8c67b3047da186b1af921b048be861f3ca994f6806fba
    - current_digest: 5cd3a14bf7e05a7c74d8c67b3047da186b1af921b048be861f3ca994f6806fba
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170655-FH63RN

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612170655-FH63RN --result verified-202612170655-FH63RN --commit 607b394bee06d8178ba665d906021034af2327da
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
  Findings: "The implementation is committed as 5ddc7bee942a. The separate rendering changes initially blocked the AgentPlane evaluator. After that work was committed, all four runnable pointer tests, the graphical host build, and whitespace checks passed again. The synthetic test drew the white arrow. Interactive rendering on a real graphics device was not exercised."
id_source: "generated"
---
## Summary

Show the white pointer over the clickable radar

Use the existing radar hit test to show the white mouse arrow over the clickable Extended battlefield radar and restore the gameplay cursor outside it. Keep radar camera clicks and other pointer behavior intact.

## Scope

- In scope: Use the existing radar hit test to show the white mouse arrow over the clickable Extended battlefield radar and restore the gameplay cursor outside it. Keep radar camera clicks and other pointer behavior intact.
- Out of scope: unrelated refactors not required for "Show the white pointer over the clickable radar".

## Plan

1. Use the current Extended radar hit to select the white pointer and preserve the camera click. 2. Verify entry, exit, and visibility against a published radar and compile the graphical host.

## Verify Steps

1. Run `cargo test --offline --locked --features graphical --bin openburseg host::tests::pointer`. The radar regression must cover entry, exit, and a hidden radar using synthetic resources.
2. Run `cargo check --offline --locked --features graphical --bin openburseg` to compile the native overlay integration.
3. Run `git diff --check` to verify patch whitespace.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T06:59:16.640Z — VERIFY — ok

By: CODER

Note: Confirmed the radar hover arrow and restoration at the boundary and when the radar is hidden. Graphical host and whitespace checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T06:56:20.568Z, excerpt_hash=sha256:1c1f38bd05837fe9068a178bd856c838e4df1a261c852e7fde9c2d1344ab2903

Details:

Command: cargo test --offline --locked --features graphical --bin openburseg host::tests::pointer
Result: pass
Evidence: 4 passed and 3 pre-existing asset/device tests ignored. The regression verifies hover, exact right boundary, and a hidden radar.
Scope: host pointer and radar hit behavior, including white arrow presentation in the test renderer.

Command: cargo check --offline --locked --features graphical --bin openburseg
Result: pass
Evidence: the graphical binary compiled.
Scope: the native Extended presentation call and overlay fallback.

Command: git diff --check
Result: pass
Evidence: no whitespace errors.
Scope: the working patch before commit.

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170655-FH63RN/blueprint/resolved-snapshot.json
- old_digest: 5cd3a14bf7e05a7c74d8c67b3047da186b1af921b048be861f3ca994f6806fba
- current_digest: 5cd3a14bf7e05a7c74d8c67b3047da186b1af921b048be861f3ca994f6806fba
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170655-FH63RN

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612170655-FH63RN
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-17T06:59:20.830Z — VERIFY — ok

By: CODER

Note: verified-202612170655-FH63RN
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T06:59:16.697Z, excerpt_hash=sha256:1c1f38bd05837fe9068a178bd856c838e4df1a261c852e7fde9c2d1344ab2903

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170655-FH63RN/blueprint/resolved-snapshot.json
- old_digest: 5cd3a14bf7e05a7c74d8c67b3047da186b1af921b048be861f3ca994f6806fba
- current_digest: 5cd3a14bf7e05a7c74d8c67b3047da186b1af921b048be861f3ca994f6806fba
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170655-FH63RN

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612170655-FH63RN --result verified-202612170655-FH63RN --commit 5ddc7bee942a744128fd0bdf04ccf7a4a00a4837
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-17T07:07:57.364Z — VERIFY — ok

By: CODER

Note: verified-202612170655-FH63RN
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:07:41.258Z, excerpt_hash=sha256:1c1f38bd05837fe9068a178bd856c838e4df1a261c852e7fde9c2d1344ab2903

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170655-FH63RN/blueprint/resolved-snapshot.json
- old_digest: 5cd3a14bf7e05a7c74d8c67b3047da186b1af921b048be861f3ca994f6806fba
- current_digest: 5cd3a14bf7e05a7c74d8c67b3047da186b1af921b048be861f3ca994f6806fba
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170655-FH63RN

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612170655-FH63RN --result verified-202612170655-FH63RN --commit 607b394bee06d8178ba665d906021034af2327da
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-17T07:08:08.805Z — VERIFY — ok

By: CODER

Note: verified-202612170655-FH63RN
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:07:57.421Z, excerpt_hash=sha256:1c1f38bd05837fe9068a178bd856c838e4df1a261c852e7fde9c2d1344ab2903

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170655-FH63RN/blueprint/resolved-snapshot.json
- old_digest: 5cd3a14bf7e05a7c74d8c67b3047da186b1af921b048be861f3ca994f6806fba
- current_digest: 5cd3a14bf7e05a7c74d8c67b3047da186b1af921b048be861f3ca994f6806fba
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170655-FH63RN

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612170655-FH63RN --result verified-202612170655-FH63RN --commit 607b394bee06d8178ba665d906021034af2327da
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

The implementation is committed as 5ddc7bee942a. The separate rendering changes initially blocked the AgentPlane evaluator. After that work was committed, all four runnable pointer tests, the graphical host build, and whitespace checks passed again. The synthetic test drew the white arrow. Interactive rendering on a real graphics device was not exercised.
