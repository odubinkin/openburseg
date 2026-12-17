---
id: "202612171238-WWYQXJ"
title: "Add modern and classic mouse controls"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 7
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T12:38:20.276Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T12:47:17.631Z"
  updated_by: "CODER"
  note: "762 active tests passed across CLI, library and graphical client. Both offline checks passed. Reviewed Rust-only implementation diff and whitespace."
  attempts: 0
commit: null
comments:
  -
    author: "CODER"
    body: "Start: Implement approved controls settings and modern mouse commands with synthetic coverage."
events:
  -
    type: "status"
    at: "2026-12-17T12:38:21.254Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement approved controls settings and modern mouse commands with synthetic coverage."
  -
    type: "verify"
    at: "2026-12-17T12:47:17.631Z"
    author: "CODER"
    state: "ok"
    note: "762 active tests passed across CLI, library and graphical client. Both offline checks passed. Reviewed Rust-only implementation diff and whitespace."
doc_version: 3
doc_updated_at: "2026-12-17T12:47:17.789Z"
doc_updated_by: "CODER"
description: "Add persistent controls settings, modern selection and group commands, left hand mapping and move Exit Game last. Synthetic tests only."
sections:
  Summary: |-
    Add modern and classic mouse controls

    Add persistent controls settings, modern selection and group commands, left hand mapping and move Exit Game last. Synthetic tests only.
  Scope: |-
    - In scope: Add persistent controls settings, modern selection and group commands, left hand mapping and move Exit Game last. Synthetic tests only.
    - Out of scope: unrelated refactors not required for "Add modern and classic mouse controls".
  Plan: "Create controls from main. Persist both options, reorder menus, implement modern cursor, rectangle and persistent group orders, swap mouse bindings in both modes. Validate with synthetic tests and review staged paths."
  Verify Steps: |-
    1. Run cargo test --offline --locked -p openburseg --lib --bins for synthetic settings, selection, orders and regressions.
    2. Run cargo check --offline --locked -p openburseg --bins to check native rendering and input.
    3. Inspect git diff --cached --stat and git diff --cached --check for source-only changes and no ROM content.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T12:47:17.631Z — VERIFY — ok

    By: CODER

    Note: 762 active tests passed across CLI, library and graphical client. Both offline checks passed. Reviewed Rust-only implementation diff and whitespace.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T12:47:16.430Z, excerpt_hash=sha256:b6bdd5006a90a236e36b1ae8b61738819ea7cb8ccf6e47d08a95dea678cc779d

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171238-WWYQXJ/blueprint/resolved-snapshot.json
    - old_digest: 886b1df60b0752658c0576dd71d18ce288b7f5c46fae500cdf55e70853438512
    - current_digest: 886b1df60b0752658c0576dd71d18ce288b7f5c46fae500cdf55e70853438512
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171238-WWYQXJ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612171238-WWYQXJ
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    Command: cargo test --offline --locked -p openburseg --lib --bins
    Result: pass
    Evidence: 718 library and 1 CLI passed, 31 ignored. Updated old row assumptions after the first run.
    Scope: Both menus, synthetic rectangle selection, move, retarget, attack, loss of primary and selection replacement.

    Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg
    Result: pass
    Evidence: 43 passed, 63 ignored. In-memory missions and simulated mouse input.
    Scope: Arrow and rectangle drawing, normal and swapped controls, zoom, settings persistence and panel regressions.

    Command: cargo check --offline --locked -p openburseg --bins
    Result: pass
    Evidence: dev profile finished.
    Scope: Default CLI build.

    Command: cargo check --offline --locked -p openburseg --features graphical --bins
    Result: pass
    Evidence: dev profile finished after resolving a panel borrow conflict.
    Scope: Native graphical client including rendering paths.

    Command: git diff --cached --stat && git diff --cached --check
    Result: pass
    Evidence: 20 Rust files only, no whitespace errors or ROM data.
    Scope: Implementation index. No manual playthrough. Group membership is transient to preserve the save format.
id_source: "generated"
---
## Summary

Add modern and classic mouse controls

Add persistent controls settings, modern selection and group commands, left hand mapping and move Exit Game last. Synthetic tests only.

## Scope

- In scope: Add persistent controls settings, modern selection and group commands, left hand mapping and move Exit Game last. Synthetic tests only.
- Out of scope: unrelated refactors not required for "Add modern and classic mouse controls".

## Plan

Create controls from main. Persist both options, reorder menus, implement modern cursor, rectangle and persistent group orders, swap mouse bindings in both modes. Validate with synthetic tests and review staged paths.

## Verify Steps

1. Run cargo test --offline --locked -p openburseg --lib --bins for synthetic settings, selection, orders and regressions.
2. Run cargo check --offline --locked -p openburseg --bins to check native rendering and input.
3. Inspect git diff --cached --stat and git diff --cached --check for source-only changes and no ROM content.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T12:47:17.631Z — VERIFY — ok

By: CODER

Note: 762 active tests passed across CLI, library and graphical client. Both offline checks passed. Reviewed Rust-only implementation diff and whitespace.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T12:47:16.430Z, excerpt_hash=sha256:b6bdd5006a90a236e36b1ae8b61738819ea7cb8ccf6e47d08a95dea678cc779d

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171238-WWYQXJ/blueprint/resolved-snapshot.json
- old_digest: 886b1df60b0752658c0576dd71d18ce288b7f5c46fae500cdf55e70853438512
- current_digest: 886b1df60b0752658c0576dd71d18ce288b7f5c46fae500cdf55e70853438512
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171238-WWYQXJ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612171238-WWYQXJ
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Command: cargo test --offline --locked -p openburseg --lib --bins
Result: pass
Evidence: 718 library and 1 CLI passed, 31 ignored. Updated old row assumptions after the first run.
Scope: Both menus, synthetic rectangle selection, move, retarget, attack, loss of primary and selection replacement.

Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg
Result: pass
Evidence: 43 passed, 63 ignored. In-memory missions and simulated mouse input.
Scope: Arrow and rectangle drawing, normal and swapped controls, zoom, settings persistence and panel regressions.

Command: cargo check --offline --locked -p openburseg --bins
Result: pass
Evidence: dev profile finished.
Scope: Default CLI build.

Command: cargo check --offline --locked -p openburseg --features graphical --bins
Result: pass
Evidence: dev profile finished after resolving a panel borrow conflict.
Scope: Native graphical client including rendering paths.

Command: git diff --cached --stat && git diff --cached --check
Result: pass
Evidence: 20 Rust files only, no whitespace errors or ROM data.
Scope: Implementation index. No manual playthrough. Group membership is transient to preserve the save format.
