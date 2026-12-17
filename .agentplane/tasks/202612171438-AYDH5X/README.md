---
id: "202612171438-AYDH5X"
title: "Fix battlefield mouse gestures and bump version to 0.3.1"
result_summary: "verified-202612171438-AYDH5X"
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
  updated_at: "2026-12-17T14:38:48.822Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T14:47:58.571Z"
  updated_by: "CODER"
  note: "verified-202612171438-AYDH5X"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T14:47:33.369Z"
  updated_by: "EVALUATOR"
  note: "The local 0.3.1 change meets the approved battlefield input and version checks."
  evaluated_sha: "6c3f0b53c24339048c47927228a1ede49df2f61f"
  blueprint_digest: "affaeaa2100dd202a83312cb600e98be19a75808d4fd42bb2c25ffa87fcb2c3c"
  evidence_refs:
    - ".agentplane/tasks/202612171438-AYDH5X/README.md"
    - ".agentplane/tasks/202612171438-AYDH5X/quality/20261217-144733369-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612171438-AYDH5X/quality/20261217-144733369-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612171438-AYDH5X/quality/20261217-144733369-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612171438-AYDH5X/blueprint/resolved-snapshot.json"
    - "6c3f0b53c24339048c47927228a1ede49df2f61f"
    - "Locked graphical and library suite: 767 passed"
    - "Graphical cargo check, source-check, cargo pkgid, ap doctor, routing validator"
  findings:
    - "The regression tests exercise Classic and Extended radar overlap, both primary button mappings, grabbed drag through release outside the radar, click navigation, and point-preserving inward zoom."
commit:
  hash: "1866e78f8393684cbdf7c486345bc3903c8950f9"
  message: "✅ AYDH5X task: record local verification and quality review"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: verified-202612171438-AYDH5X. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-17T14:38:53.365Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-17T14:47:05.563Z"
    author: "CODER"
    state: "ok"
    note: "Passed 767 runnable engine and host tests, the graphical client check, repository source validation, and locked Cargo version resolution for 0.3.1."
  -
    type: "verify"
    at: "2026-12-17T14:47:40.779Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612171438-AYDH5X"
  -
    type: "verify"
    at: "2026-12-17T14:47:58.571Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612171438-AYDH5X"
  -
    type: "status"
    at: "2026-12-17T14:47:58.876Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612171438-AYDH5X. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-17T14:47:58.876Z"
doc_updated_by: "CODER"
description: "Complete box selection over the radar, preserve radar click navigation and add viewport dragging, anchor inward Extended zoom under the pointer, and bump the local application version to 0.3.1."
sections:
  Summary: "Complete Modern battlefield selection through the radar overlay, add radar viewport dragging, and zoom toward the cursor. Set the local application version to 0.3.1."
  Scope: "Battlefield host pointer routing and camera navigation, live projection geometry, focused regression tests, and Cargo application version metadata."
  Plan: "Capture battlefield selection through release; preserve radar clicks and drag the radar viewport from a fixed grab offset; anchor inward zoom using the displayed projection; then bump the application crate to version 0.3.1 and run the local checks."
  Verify Steps: |-
    1. `cargo test --offline --locked -p openburseg --features graphical --bin openburseg --lib` covers release over the radar, radar click and drag, and inward zoom geometry.
    2. `cargo check --offline --locked -p openburseg --features graphical --bin openburseg` compiles the live graphical input path.
    3. `cargo run --offline --locked -p openburseg-source-check` validates repository Rust source quality.
    4. `cargo pkgid --offline --locked -p openburseg` reports the local application version 0.3.1.
  Verification: |-
    Pending implementation.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T14:47:05.563Z — VERIFY — ok

    By: CODER

    Note: Passed 767 runnable engine and host tests, the graphical client check, repository source validation, and locked Cargo version resolution for 0.3.1.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T14:47:05.045Z, excerpt_hash=sha256:9ec79fa575450d8569b8bbf7719a60deca3df781c9b0c4afb06966971efc812a

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171438-AYDH5X/blueprint/resolved-snapshot.json
    - old_digest: affaeaa2100dd202a83312cb600e98be19a75808d4fd42bb2c25ffa87fcb2c3c
    - current_digest: affaeaa2100dd202a83312cb600e98be19a75808d4fd42bb2c25ffa87fcb2c3c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171438-AYDH5X

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612171438-AYDH5X
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-17T14:47:40.779Z — VERIFY — ok

    By: CODER

    Note: verified-202612171438-AYDH5X
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T14:47:05.640Z, excerpt_hash=sha256:9ec79fa575450d8569b8bbf7719a60deca3df781c9b0c4afb06966971efc812a

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171438-AYDH5X/blueprint/resolved-snapshot.json
    - old_digest: affaeaa2100dd202a83312cb600e98be19a75808d4fd42bb2c25ffa87fcb2c3c
    - current_digest: affaeaa2100dd202a83312cb600e98be19a75808d4fd42bb2c25ffa87fcb2c3c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171438-AYDH5X

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612171438-AYDH5X --result verified-202612171438-AYDH5X --commit 6c3f0b53c24339048c47927228a1ede49df2f61f
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-17T14:47:58.571Z — VERIFY — ok

    By: CODER

    Note: verified-202612171438-AYDH5X
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T14:47:40.857Z, excerpt_hash=sha256:9ec79fa575450d8569b8bbf7719a60deca3df781c9b0c4afb06966971efc812a

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171438-AYDH5X/blueprint/resolved-snapshot.json
    - old_digest: affaeaa2100dd202a83312cb600e98be19a75808d4fd42bb2c25ffa87fcb2c3c
    - current_digest: affaeaa2100dd202a83312cb600e98be19a75808d4fd42bb2c25ffa87fcb2c3c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171438-AYDH5X

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612171438-AYDH5X --result verified-202612171438-AYDH5X --commit 1866e78f8393684cbdf7c486345bc3903c8950f9
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the task's local implementation and Cargo version changes."
  Findings: |-
    Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg --lib
    Result: pass
    Evidence: Library 721 passed and 31 ignored; graphical host 46 passed and 63 ignored. The new box selection, radar drag and click, and inward zoom regressions passed.
    Scope: Engine and graphical host tests under the default asset-independent test selection.

    Command: cargo check --offline --locked -p openburseg --features graphical --bin openburseg
    Result: pass
    Evidence: The graphical binary compiled as openburseg v0.3.1.
    Scope: Production graphical host input and presentation.

    Command: cargo run --offline --locked -p openburseg-source-check
    Result: pass
    Evidence: Checked 1017 project paths, including 290 production Rust files.
    Scope: Repository source structure and documentation contract.

    Command: cargo pkgid --offline --locked -p openburseg
    Result: pass
    Evidence: Cargo resolved openburseg#0.3.1 with the locked manifest.
    Scope: Local application version parity.

    Command: git diff --check
    Result: pass
    Evidence: No whitespace errors.
    Scope: Task changes.
extensions:
  implementation_commit:
    hash: "6c3f0b53c24339048c47927228a1ede49df2f61f"
    message: "🎮 AYDH5X code: fix battlefield pointer controls for OpenBurseg 0.3.1"
id_source: "generated"
---
## Summary

Complete Modern battlefield selection through the radar overlay, add radar viewport dragging, and zoom toward the cursor. Set the local application version to 0.3.1.

## Scope

Battlefield host pointer routing and camera navigation, live projection geometry, focused regression tests, and Cargo application version metadata.

## Plan

Capture battlefield selection through release; preserve radar clicks and drag the radar viewport from a fixed grab offset; anchor inward zoom using the displayed projection; then bump the application crate to version 0.3.1 and run the local checks.

## Verify Steps

1. `cargo test --offline --locked -p openburseg --features graphical --bin openburseg --lib` covers release over the radar, radar click and drag, and inward zoom geometry.
2. `cargo check --offline --locked -p openburseg --features graphical --bin openburseg` compiles the live graphical input path.
3. `cargo run --offline --locked -p openburseg-source-check` validates repository Rust source quality.
4. `cargo pkgid --offline --locked -p openburseg` reports the local application version 0.3.1.

## Verification

Pending implementation.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T14:47:05.563Z — VERIFY — ok

By: CODER

Note: Passed 767 runnable engine and host tests, the graphical client check, repository source validation, and locked Cargo version resolution for 0.3.1.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T14:47:05.045Z, excerpt_hash=sha256:9ec79fa575450d8569b8bbf7719a60deca3df781c9b0c4afb06966971efc812a

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171438-AYDH5X/blueprint/resolved-snapshot.json
- old_digest: affaeaa2100dd202a83312cb600e98be19a75808d4fd42bb2c25ffa87fcb2c3c
- current_digest: affaeaa2100dd202a83312cb600e98be19a75808d4fd42bb2c25ffa87fcb2c3c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171438-AYDH5X

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612171438-AYDH5X
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-17T14:47:40.779Z — VERIFY — ok

By: CODER

Note: verified-202612171438-AYDH5X
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T14:47:05.640Z, excerpt_hash=sha256:9ec79fa575450d8569b8bbf7719a60deca3df781c9b0c4afb06966971efc812a

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171438-AYDH5X/blueprint/resolved-snapshot.json
- old_digest: affaeaa2100dd202a83312cb600e98be19a75808d4fd42bb2c25ffa87fcb2c3c
- current_digest: affaeaa2100dd202a83312cb600e98be19a75808d4fd42bb2c25ffa87fcb2c3c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171438-AYDH5X

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612171438-AYDH5X --result verified-202612171438-AYDH5X --commit 6c3f0b53c24339048c47927228a1ede49df2f61f
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-17T14:47:58.571Z — VERIFY — ok

By: CODER

Note: verified-202612171438-AYDH5X
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T14:47:40.857Z, excerpt_hash=sha256:9ec79fa575450d8569b8bbf7719a60deca3df781c9b0c4afb06966971efc812a

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171438-AYDH5X/blueprint/resolved-snapshot.json
- old_digest: affaeaa2100dd202a83312cb600e98be19a75808d4fd42bb2c25ffa87fcb2c3c
- current_digest: affaeaa2100dd202a83312cb600e98be19a75808d4fd42bb2c25ffa87fcb2c3c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171438-AYDH5X

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612171438-AYDH5X --result verified-202612171438-AYDH5X --commit 1866e78f8393684cbdf7c486345bc3903c8950f9
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the task's local implementation and Cargo version changes.

## Findings

Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg --lib
Result: pass
Evidence: Library 721 passed and 31 ignored; graphical host 46 passed and 63 ignored. The new box selection, radar drag and click, and inward zoom regressions passed.
Scope: Engine and graphical host tests under the default asset-independent test selection.

Command: cargo check --offline --locked -p openburseg --features graphical --bin openburseg
Result: pass
Evidence: The graphical binary compiled as openburseg v0.3.1.
Scope: Production graphical host input and presentation.

Command: cargo run --offline --locked -p openburseg-source-check
Result: pass
Evidence: Checked 1017 project paths, including 290 production Rust files.
Scope: Repository source structure and documentation contract.

Command: cargo pkgid --offline --locked -p openburseg
Result: pass
Evidence: Cargo resolved openburseg#0.3.1 with the locked manifest.
Scope: Local application version parity.

Command: git diff --check
Result: pass
Evidence: No whitespace errors.
Scope: Task changes.
