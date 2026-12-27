---
id: "202612270444-4ZKFPQ"
title: "Restore loading of level seven saves"
result_summary: "Restored loading across both effect layouts and verified all 24 device copies and 818 library tests."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 12
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-27T04:44:58.915Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-27T04:49:02.594Z"
  updated_by: "CODER"
  note: "Restored loading across both effect layouts and verified all 24 device copies and 818 library tests."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-27T04:48:54.333Z"
  updated_by: "EVALUATOR"
  note: "Compatible loading verified for campaign and temporary network layouts."
  evaluated_sha: "f79460b4e8a64c61b70920dae0676c75628d836d"
  blueprint_digest: "384d9d8b437d29d515ec2b9a467af4eda7d9cc26216dc71815414e983f66af2a"
  evidence_refs:
    - ".agentplane/tasks/202612270444-4ZKFPQ/README.md"
    - ".agentplane/tasks/202612270444-4ZKFPQ/quality/20261227-044854333-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612270444-4ZKFPQ/quality/20261227-044854333-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612270444-4ZKFPQ/quality/20261227-044854333-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612270444-4ZKFPQ/blueprint/resolved-snapshot.json"
    - "cargo test --offline --lib save"
    - "src/world/map/tests.rs"
  findings:
    - "Both reads use the same checksum, size, complete payload and mission checks. The field remains available for multiplayer visibility."
commit:
  hash: "f79460b4e8a64c61b70920dae0676c75628d836d"
  message: "🐛 4ZKFPQ code: load campaign saves with either active effect layout"
comments:
  -
    author: "CODER"
    body: "Start: reproduce stage seven loading using read-only device access."
  -
    author: "CODER"
    body: "Verified: Restored loading across both effect layouts and verified all 24 device copies and 818 library tests.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-27T04:45:03.487Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: reproduce stage seven loading using read-only device access."
  -
    type: "verify"
    at: "2026-12-27T04:48:43.134Z"
    author: "CODER"
    state: "ok"
    note: "All 24 device copies round-trip exactly, all manual saves resume. Both animation formats covered, 818 library tests passed."
  -
    type: "verify"
    at: "2026-12-27T04:48:47.598Z"
    author: "CODER"
    state: "ok"
    note: "Restored campaign loading with active effects across both layouts. Verified all 24 copied saves and 818 library tests."
  -
    type: "verify"
    at: "2026-12-27T04:48:54.890Z"
    author: "CODER"
    state: "ok"
    note: "Restored loading across both effect layouts and verified all 24 device copies and 818 library tests."
  -
    type: "verify"
    at: "2026-12-27T04:49:02.594Z"
    author: "CODER"
    state: "ok"
    note: "Restored loading across both effect layouts and verified all 24 device copies and 818 library tests."
  -
    type: "status"
    at: "2026-12-27T04:49:02.692Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Restored loading across both effect layouts and verified all 24 device copies and 818 library tests.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-27T04:49:02.693Z"
doc_updated_by: "CODER"
description: "Identify the failure using copied device saves and fix the loader with regression coverage where recoverable."
sections:
  Summary: |-
    Restore loading of level seven saves

    Identify the failure using copied device saves and fix the loader with regression coverage where recoverable.
  Scope: |-
    - In scope: Identify the failure using copied device saves and fix the loader with regression coverage where recoverable.
    - Out of scope: unrelated refactors not required for "Restore loading of level seven saves".
  Plan: "Reproduce on local copies, isolate the failure, correct loading if recoverable, and test without changing device files."
  Verify Steps: |-
    1. Exercise level seven device copies through the local decoder and compare with a working save.
    2. Run cargo test --offline --lib save and a focused regression for the diagnosed failure.
    3. Run git diff --check and verify no device data is staged.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-27T04:48:43.134Z — VERIFY — ok

    By: CODER

    Note: All 24 device copies round-trip exactly, all manual saves resume. Both animation formats covered, 818 library tests passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-27T04:48:42.858Z, excerpt_hash=sha256:4727096cb4fc39be67ad026f7702f13bd7054707b89904123cc0b6686c975d81

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612270444-4ZKFPQ/blueprint/resolved-snapshot.json
    - old_digest: 384d9d8b437d29d515ec2b9a467af4eda7d9cc26216dc71815414e983f66af2a
    - current_digest: 384d9d8b437d29d515ec2b9a467af4eda7d9cc26216dc71815414e983f66af2a
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612270444-4ZKFPQ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612270444-4ZKFPQ
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-27T04:48:47.598Z — VERIFY — ok

    By: CODER

    Note: Restored campaign loading with active effects across both layouts. Verified all 24 copied saves and 818 library tests.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-27T04:48:43.190Z, excerpt_hash=sha256:4727096cb4fc39be67ad026f7702f13bd7054707b89904123cc0b6686c975d81

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612270444-4ZKFPQ/blueprint/resolved-snapshot.json
    - old_digest: 384d9d8b437d29d515ec2b9a467af4eda7d9cc26216dc71815414e983f66af2a
    - current_digest: 384d9d8b437d29d515ec2b9a467af4eda7d9cc26216dc71815414e983f66af2a
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612270444-4ZKFPQ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612270444-4ZKFPQ --result verified-202612270444-4ZKFPQ --commit f79460b4e8a64c61b70920dae0676c75628d836d
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-27T04:48:54.890Z — VERIFY — ok

    By: CODER

    Note: Restored loading across both effect layouts and verified all 24 device copies and 818 library tests.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-27T04:48:47.654Z, excerpt_hash=sha256:4727096cb4fc39be67ad026f7702f13bd7054707b89904123cc0b6686c975d81

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612270444-4ZKFPQ/blueprint/resolved-snapshot.json
    - old_digest: 384d9d8b437d29d515ec2b9a467af4eda7d9cc26216dc71815414e983f66af2a
    - current_digest: 384d9d8b437d29d515ec2b9a467af4eda7d9cc26216dc71815414e983f66af2a
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612270444-4ZKFPQ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612270444-4ZKFPQ --result verified-202612270444-4ZKFPQ --commit f79460b4e8a64c61b70920dae0676c75628d836d
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-27T04:49:02.594Z — VERIFY — ok

    By: CODER

    Note: Restored loading across both effect layouts and verified all 24 device copies and 818 library tests.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-27T04:48:54.949Z, excerpt_hash=sha256:4727096cb4fc39be67ad026f7702f13bd7054707b89904123cc0b6686c975d81

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612270444-4ZKFPQ/blueprint/resolved-snapshot.json
    - old_digest: 384d9d8b437d29d515ec2b9a467af4eda7d9cc26216dc71815414e983f66af2a
    - current_digest: 384d9d8b437d29d515ec2b9a467af4eda7d9cc26216dc71815414e983f66af2a
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612270444-4ZKFPQ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612270444-4ZKFPQ --result verified-202612270444-4ZKFPQ --commit 4959c2aa5f23716ba96852dec7e622be79a09e5b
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
    Unversioned network builds added an optional house before each sprite animation ID. Nine files failed, including the stage seven checkpoint and manual save. No device writes or deployment.

    - Command: cargo run --offline --quiet --example check_4zkfpq -- target/level7-4ZKFPQ/*.obs (temporary local harness)
    - Result: pass
    - Evidence: 24/24 decoded and encoded byte-identically, all manual saves resumed, checkpoints identified.
    - Scope: local device copies, no graphical host run.

    - Command: cargo test --offline --lib save
    - Result: pass
    - Evidence: 10 passed
    - Scope: save regressions including both effect layouts.

    - Command: cargo test --offline --lib
    - Result: pass
    - Evidence: 818 passed, 49 ignored by default.
    - Scope: workspace libraries.

    - Command: git diff --check && git diff --cached --name-only
    - Result: pass
    - Evidence: no whitespace errors, only five intended Rust files staged for implementation.
    - Scope: implementation diff.
id_source: "generated"
---
## Summary

Restore loading of level seven saves

Identify the failure using copied device saves and fix the loader with regression coverage where recoverable.

## Scope

- In scope: Identify the failure using copied device saves and fix the loader with regression coverage where recoverable.
- Out of scope: unrelated refactors not required for "Restore loading of level seven saves".

## Plan

Reproduce on local copies, isolate the failure, correct loading if recoverable, and test without changing device files.

## Verify Steps

1. Exercise level seven device copies through the local decoder and compare with a working save.
2. Run cargo test --offline --lib save and a focused regression for the diagnosed failure.
3. Run git diff --check and verify no device data is staged.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-27T04:48:43.134Z — VERIFY — ok

By: CODER

Note: All 24 device copies round-trip exactly, all manual saves resume. Both animation formats covered, 818 library tests passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-27T04:48:42.858Z, excerpt_hash=sha256:4727096cb4fc39be67ad026f7702f13bd7054707b89904123cc0b6686c975d81

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612270444-4ZKFPQ/blueprint/resolved-snapshot.json
- old_digest: 384d9d8b437d29d515ec2b9a467af4eda7d9cc26216dc71815414e983f66af2a
- current_digest: 384d9d8b437d29d515ec2b9a467af4eda7d9cc26216dc71815414e983f66af2a
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612270444-4ZKFPQ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612270444-4ZKFPQ
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-27T04:48:47.598Z — VERIFY — ok

By: CODER

Note: Restored campaign loading with active effects across both layouts. Verified all 24 copied saves and 818 library tests.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-27T04:48:43.190Z, excerpt_hash=sha256:4727096cb4fc39be67ad026f7702f13bd7054707b89904123cc0b6686c975d81

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612270444-4ZKFPQ/blueprint/resolved-snapshot.json
- old_digest: 384d9d8b437d29d515ec2b9a467af4eda7d9cc26216dc71815414e983f66af2a
- current_digest: 384d9d8b437d29d515ec2b9a467af4eda7d9cc26216dc71815414e983f66af2a
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612270444-4ZKFPQ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612270444-4ZKFPQ --result verified-202612270444-4ZKFPQ --commit f79460b4e8a64c61b70920dae0676c75628d836d
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-27T04:48:54.890Z — VERIFY — ok

By: CODER

Note: Restored loading across both effect layouts and verified all 24 device copies and 818 library tests.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-27T04:48:47.654Z, excerpt_hash=sha256:4727096cb4fc39be67ad026f7702f13bd7054707b89904123cc0b6686c975d81

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612270444-4ZKFPQ/blueprint/resolved-snapshot.json
- old_digest: 384d9d8b437d29d515ec2b9a467af4eda7d9cc26216dc71815414e983f66af2a
- current_digest: 384d9d8b437d29d515ec2b9a467af4eda7d9cc26216dc71815414e983f66af2a
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612270444-4ZKFPQ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612270444-4ZKFPQ --result verified-202612270444-4ZKFPQ --commit f79460b4e8a64c61b70920dae0676c75628d836d
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-27T04:49:02.594Z — VERIFY — ok

By: CODER

Note: Restored loading across both effect layouts and verified all 24 device copies and 818 library tests.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-27T04:48:54.949Z, excerpt_hash=sha256:4727096cb4fc39be67ad026f7702f13bd7054707b89904123cc0b6686c975d81

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612270444-4ZKFPQ/blueprint/resolved-snapshot.json
- old_digest: 384d9d8b437d29d515ec2b9a467af4eda7d9cc26216dc71815414e983f66af2a
- current_digest: 384d9d8b437d29d515ec2b9a467af4eda7d9cc26216dc71815414e983f66af2a
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612270444-4ZKFPQ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612270444-4ZKFPQ --result verified-202612270444-4ZKFPQ --commit 4959c2aa5f23716ba96852dec7e622be79a09e5b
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

Unversioned network builds added an optional house before each sprite animation ID. Nine files failed, including the stage seven checkpoint and manual save. No device writes or deployment.

- Command: cargo run --offline --quiet --example check_4zkfpq -- target/level7-4ZKFPQ/*.obs (temporary local harness)
- Result: pass
- Evidence: 24/24 decoded and encoded byte-identically, all manual saves resumed, checkpoints identified.
- Scope: local device copies, no graphical host run.

- Command: cargo test --offline --lib save
- Result: pass
- Evidence: 10 passed
- Scope: save regressions including both effect layouts.

- Command: cargo test --offline --lib
- Result: pass
- Evidence: 818 passed, 49 ignored by default.
- Scope: workspace libraries.

- Command: git diff --check && git diff --cached --name-only
- Result: pass
- Evidence: no whitespace errors, only five intended Rust files staged for implementation.
- Scope: implementation diff.
