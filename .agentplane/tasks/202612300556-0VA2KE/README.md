---
id: "202612300556-0VA2KE"
title: "Preserve multiplayer box selection over the minimap"
result_summary: "verified-202612300556-0VA2KE"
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
  updated_at: "2026-12-30T05:56:56.025Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T05:58:28.490Z"
  updated_by: "CODER"
  note: "verified-202612300556-0VA2KE"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T05:58:20.237Z"
  updated_by: "EVALUATOR"
  note: "Both modes use the same gesture projection. Ordinary commands stay masked over radar."
  evaluated_sha: "29bf432a563bfbdbd5132b67a35977033fcf1795"
  blueprint_digest: "e5ee344fb955ab2ba7113f77b25cc129ce7e36d61fa006834873ad74b0af3a3c"
  evidence_refs:
    - ".agentplane/tasks/202612300556-0VA2KE/README.md"
    - ".agentplane/tasks/202612300556-0VA2KE/quality/20261230-055820237-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612300556-0VA2KE/quality/20261230-055820237-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612300556-0VA2KE/quality/20261230-055820237-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612300556-0VA2KE/blueprint/resolved-snapshot.json"
    - "src/bin/host/mouse.rs"
  findings:
    - "A fresh minimap press does not begin selection and a battlefield drag retains its end coordinates."
commit:
  hash: "bf11b712469fb6da3c8c86c33c2d184755d8834f"
  message: "🧩 0VA2KE task: record radar input regression coverage and build results"
comments:
  -
    author: "CODER"
    body: "Start: Share minimap pointer routing with campaign and cover selection releases in graphical tests."
  -
    author: "CODER"
    body: "Verified: verified-202612300556-0VA2KE. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-30T05:56:56.603Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Share minimap pointer routing with campaign and cover selection releases in graphical tests."
  -
    type: "verify"
    at: "2026-12-30T05:58:19.747Z"
    author: "CODER"
    state: "ok"
    note: "Shared minimap release regression, multi-unit selection, and radar navigation passed with 25 active pointer tests. Native and browser checks and whitespace checks passed."
  -
    type: "verify"
    at: "2026-12-30T05:58:28.490Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612300556-0VA2KE"
  -
    type: "status"
    at: "2026-12-30T05:58:28.621Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612300556-0VA2KE. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-30T05:58:28.621Z"
doc_updated_by: "CODER"
description: "Share the campaign pointer behavior when releasing a battlefield selection over radar and test normal minimap input."
sections:
  Summary: |-
    Preserve multiplayer box selection over the minimap

    Share the campaign pointer behavior when releasing a battlefield selection over radar and test normal minimap input.
  Scope: |-
    - In scope: Share the campaign pointer behavior when releasing a battlefield selection over radar and test normal minimap input.
    - Out of scope: unrelated refactors not required for "Preserve multiplayer box selection over the minimap".
  Plan: "Share campaign pointer masking between campaign and multiplayer. Keep radar clicks and inactive input masked, retain drag releases over radar, and add pointer regression coverage."
  Verify Steps: "Run cargo test --offline --features graphical --bin openburseg pointer, cargo check --offline --features graphical --bin openburseg for native and wasm32-unknown-unknown, and git diff --check. Verify battlefield drag release over radar and normal radar presses."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T05:58:19.747Z — VERIFY — ok

    By: CODER

    Note: Shared minimap release regression, multi-unit selection, and radar navigation passed with 25 active pointer tests. Native and browser checks and whitespace checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:58:19.475Z, excerpt_hash=sha256:da791e78f195eee78955d33a7a6906475c65a92e4696317adf96b92ce7df88d0

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300556-0VA2KE/blueprint/resolved-snapshot.json
    - old_digest: e5ee344fb955ab2ba7113f77b25cc129ce7e36d61fa006834873ad74b0af3a3c
    - current_digest: e5ee344fb955ab2ba7113f77b25cc129ce7e36d61fa006834873ad74b0af3a3c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300556-0VA2KE

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612300556-0VA2KE
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-30T05:58:28.490Z — VERIFY — ok

    By: CODER

    Note: verified-202612300556-0VA2KE
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:58:19.796Z, excerpt_hash=sha256:da791e78f195eee78955d33a7a6906475c65a92e4696317adf96b92ce7df88d0

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300556-0VA2KE/blueprint/resolved-snapshot.json
    - old_digest: e5ee344fb955ab2ba7113f77b25cc129ce7e36d61fa006834873ad74b0af3a3c
    - current_digest: e5ee344fb955ab2ba7113f77b25cc129ce7e36d61fa006834873ad74b0af3a3c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300556-0VA2KE

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300556-0VA2KE --result verified-202612300556-0VA2KE --commit bf11b712469fb6da3c8c86c33c2d184755d8834f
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
    Command: cargo test --offline --features graphical --bin openburseg pointer
    Result: pass
    Evidence: 25 passed, 3 ignored by default. Shared pointer sampling emits the expected box on release and ignores a fresh radar press. Campaign multi-unit selection and radar navigation tests passed.
    Scope: Shared mouse input and campaign graphical tests. Multiplayer seat wiring checked by builds, no interactive network session.

    Command: cargo check --offline --features graphical --bin openburseg
    Result: pass
    Evidence: Finished dev profile.
    Scope: Native seat and campaign.

    Command: cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
    Result: pass
    Evidence: Finished dev profile.
    Scope: Browser seat and campaign.

    Command: git diff --check && git diff --cached --check
    Result: pass
    Evidence: No whitespace warnings.
    Scope: All edited source files.
extensions:
  implementation_commit:
    hash: "29bf432a563bfbdbd5132b67a35977033fcf1795"
    message: "🖱️ 0VA2KE code: preserve battlefield selection releases over multiplayer radar"
id_source: "generated"
---
## Summary

Preserve multiplayer box selection over the minimap

Share the campaign pointer behavior when releasing a battlefield selection over radar and test normal minimap input.

## Scope

- In scope: Share the campaign pointer behavior when releasing a battlefield selection over radar and test normal minimap input.
- Out of scope: unrelated refactors not required for "Preserve multiplayer box selection over the minimap".

## Plan

Share campaign pointer masking between campaign and multiplayer. Keep radar clicks and inactive input masked, retain drag releases over radar, and add pointer regression coverage.

## Verify Steps

Run cargo test --offline --features graphical --bin openburseg pointer, cargo check --offline --features graphical --bin openburseg for native and wasm32-unknown-unknown, and git diff --check. Verify battlefield drag release over radar and normal radar presses.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T05:58:19.747Z — VERIFY — ok

By: CODER

Note: Shared minimap release regression, multi-unit selection, and radar navigation passed with 25 active pointer tests. Native and browser checks and whitespace checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:58:19.475Z, excerpt_hash=sha256:da791e78f195eee78955d33a7a6906475c65a92e4696317adf96b92ce7df88d0

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300556-0VA2KE/blueprint/resolved-snapshot.json
- old_digest: e5ee344fb955ab2ba7113f77b25cc129ce7e36d61fa006834873ad74b0af3a3c
- current_digest: e5ee344fb955ab2ba7113f77b25cc129ce7e36d61fa006834873ad74b0af3a3c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300556-0VA2KE

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612300556-0VA2KE
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-30T05:58:28.490Z — VERIFY — ok

By: CODER

Note: verified-202612300556-0VA2KE
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:58:19.796Z, excerpt_hash=sha256:da791e78f195eee78955d33a7a6906475c65a92e4696317adf96b92ce7df88d0

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300556-0VA2KE/blueprint/resolved-snapshot.json
- old_digest: e5ee344fb955ab2ba7113f77b25cc129ce7e36d61fa006834873ad74b0af3a3c
- current_digest: e5ee344fb955ab2ba7113f77b25cc129ce7e36d61fa006834873ad74b0af3a3c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300556-0VA2KE

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300556-0VA2KE --result verified-202612300556-0VA2KE --commit bf11b712469fb6da3c8c86c33c2d184755d8834f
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

Command: cargo test --offline --features graphical --bin openburseg pointer
Result: pass
Evidence: 25 passed, 3 ignored by default. Shared pointer sampling emits the expected box on release and ignores a fresh radar press. Campaign multi-unit selection and radar navigation tests passed.
Scope: Shared mouse input and campaign graphical tests. Multiplayer seat wiring checked by builds, no interactive network session.

Command: cargo check --offline --features graphical --bin openburseg
Result: pass
Evidence: Finished dev profile.
Scope: Native seat and campaign.

Command: cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
Result: pass
Evidence: Finished dev profile.
Scope: Browser seat and campaign.

Command: git diff --check && git diff --cached --check
Result: pass
Evidence: No whitespace warnings.
Scope: All edited source files.
