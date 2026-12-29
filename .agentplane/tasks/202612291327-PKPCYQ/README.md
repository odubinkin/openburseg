---
id: "202612291327-PKPCYQ"
title: "Revise multiplayer lobby, options and match results"
result_summary: "verified-202612291327-PKPCYQ"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 15
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-29T13:27:16.313Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-29T13:35:22.051Z"
  updated_by: "CODER"
  note: "verified-202612291327-PKPCYQ"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-29T13:35:10.438Z"
  updated_by: "EVALUATOR"
  note: "Offline acceptance checks passed for lobby, settings and results."
  evaluated_sha: "518ec3a44b399cddcf2e3da57b0334ad2fbe18ce"
  blueprint_digest: "28b4269d006a5a8336274d94616d7e009bce861cec361231a374dfa5ad287f96"
  evidence_refs:
    - ".agentplane/tasks/202612291327-PKPCYQ/README.md"
    - ".agentplane/tasks/202612291327-PKPCYQ/quality/20261229-133510438-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612291327-PKPCYQ/quality/20261229-133510438-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612291327-PKPCYQ/quality/20261229-133510438-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612291327-PKPCYQ/blueprint/resolved-snapshot.json"
    - "cargo test --offline"
    - "cargo build --offline --features graphical"
  findings:
    - "Both network loops pump before the local settings frame. Terminal results supersede Options."
commit:
  hash: "518ec3a44b399cddcf2e3da57b0334ad2fbe18ce"
  message: "🎮 PKPCYQ code: split multiplayer entry, share live settings and present match results"
comments:
  -
    author: "CODER"
    body: "Start: implement approved multiplayer and main menu changes."
  -
    author: "CODER"
    body: "Verified: verified-202612291327-PKPCYQ. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-29T13:27:21.499Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: implement approved multiplayer and main menu changes."
  -
    type: "verify"
    at: "2026-12-29T13:35:10.152Z"
    author: "CODER"
    state: "ok"
    note: "Offline builds and 937 tests passed. Reviewed host and guest pump order, options input isolation, copy actions and terminal menu. Implementation 518ec3a."
  -
    type: "verify"
    at: "2026-12-29T13:35:14.979Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612291327-PKPCYQ"
  -
    type: "verify"
    at: "2026-12-29T13:35:22.051Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612291327-PKPCYQ"
  -
    type: "status"
    at: "2026-12-29T13:35:22.138Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612291327-PKPCYQ. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-29T13:35:22.138Z"
doc_updated_by: "CODER"
description: "Separate internet and LAN entry, copy connection details, share options and campaign results UI with live multiplayer."
sections:
  Summary: "Improve multiplayer menus and main menu options."
  Scope: "Rust menu, presentation, host input, clipboard, settings and tests."
  Plan: "Split connection modes, replace invitation with copy icons, share Options with context restrictions, render match results with popup, test offline."
  Verify Steps: "Run cargo test --offline, cargo build --offline, git diff --check and inspect menu transitions and live simulation flow."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-29T13:35:10.152Z — VERIFY — ok

    By: CODER

    Note: Offline builds and 937 tests passed. Reviewed host and guest pump order, options input isolation, copy actions and terminal menu. Implementation 518ec3a.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T13:35:09.891Z, excerpt_hash=sha256:6c048cf023e723cca5b6f1b9dd09a7f115a2ccbd49006787909f47816e068e36

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291327-PKPCYQ/blueprint/resolved-snapshot.json
    - old_digest: 28b4269d006a5a8336274d94616d7e009bce861cec361231a374dfa5ad287f96
    - current_digest: 28b4269d006a5a8336274d94616d7e009bce861cec361231a374dfa5ad287f96
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291327-PKPCYQ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612291327-PKPCYQ
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-29T13:35:14.979Z — VERIFY — ok

    By: CODER

    Note: verified-202612291327-PKPCYQ
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T13:35:10.201Z, excerpt_hash=sha256:6c048cf023e723cca5b6f1b9dd09a7f115a2ccbd49006787909f47816e068e36

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291327-PKPCYQ/blueprint/resolved-snapshot.json
    - old_digest: 28b4269d006a5a8336274d94616d7e009bce861cec361231a374dfa5ad287f96
    - current_digest: 28b4269d006a5a8336274d94616d7e009bce861cec361231a374dfa5ad287f96
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291327-PKPCYQ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612291327-PKPCYQ --result verified-202612291327-PKPCYQ --commit 518ec3a44b399cddcf2e3da57b0334ad2fbe18ce
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-29T13:35:22.051Z — VERIFY — ok

    By: CODER

    Note: verified-202612291327-PKPCYQ
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T13:35:15.028Z, excerpt_hash=sha256:6c048cf023e723cca5b6f1b9dd09a7f115a2ccbd49006787909f47816e068e36

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291327-PKPCYQ/blueprint/resolved-snapshot.json
    - old_digest: 28b4269d006a5a8336274d94616d7e009bce861cec361231a374dfa5ad287f96
    - current_digest: 28b4269d006a5a8336274d94616d7e009bce861cec361231a374dfa5ad287f96
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291327-PKPCYQ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612291327-PKPCYQ --result verified-202612291327-PKPCYQ --commit 9f2a533644ed435220a88f36316e76c5d0c49bc9
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the implementation commit to restore prior menus."
  Findings: |-
    Command: cargo test --offline
    Result: pass
    Evidence: 853 passed, 57 ignored by test definitions. Includes local network lifecycle and terminal raster, menu parity and LAN loopback.
    Scope: workspace defaults.

    Command: cargo test --offline --features graphical --bin openburseg
    Result: pass
    Evidence: 84 passed, 63 ignored by test definitions. Navigation, settings and host tests.
    Scope: graphical test harness.

    Command: cargo build --offline && cargo build --offline --features graphical
    Result: pass
    Evidence: dev builds completed.
    Scope: default and graphical targets.

    Command: git diff --check
    Result: pass
    Evidence: no whitespace errors.
    Scope: implementation changes before commit.

    Review: 518ec3a keeps network pumps outside local per-frame options. Results supersede options and retain replay, host rematch and leave. Campaign-specific actions remain in campaign contexts. No external relay, manual clipboard or interactive display validation. Clippy completed with warnings.
id_source: "generated"
---
## Summary

Improve multiplayer menus and main menu options.

## Scope

Rust menu, presentation, host input, clipboard, settings and tests.

## Plan

Split connection modes, replace invitation with copy icons, share Options with context restrictions, render match results with popup, test offline.

## Verify Steps

Run cargo test --offline, cargo build --offline, git diff --check and inspect menu transitions and live simulation flow.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-29T13:35:10.152Z — VERIFY — ok

By: CODER

Note: Offline builds and 937 tests passed. Reviewed host and guest pump order, options input isolation, copy actions and terminal menu. Implementation 518ec3a.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T13:35:09.891Z, excerpt_hash=sha256:6c048cf023e723cca5b6f1b9dd09a7f115a2ccbd49006787909f47816e068e36

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291327-PKPCYQ/blueprint/resolved-snapshot.json
- old_digest: 28b4269d006a5a8336274d94616d7e009bce861cec361231a374dfa5ad287f96
- current_digest: 28b4269d006a5a8336274d94616d7e009bce861cec361231a374dfa5ad287f96
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291327-PKPCYQ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612291327-PKPCYQ
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-29T13:35:14.979Z — VERIFY — ok

By: CODER

Note: verified-202612291327-PKPCYQ
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T13:35:10.201Z, excerpt_hash=sha256:6c048cf023e723cca5b6f1b9dd09a7f115a2ccbd49006787909f47816e068e36

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291327-PKPCYQ/blueprint/resolved-snapshot.json
- old_digest: 28b4269d006a5a8336274d94616d7e009bce861cec361231a374dfa5ad287f96
- current_digest: 28b4269d006a5a8336274d94616d7e009bce861cec361231a374dfa5ad287f96
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291327-PKPCYQ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612291327-PKPCYQ --result verified-202612291327-PKPCYQ --commit 518ec3a44b399cddcf2e3da57b0334ad2fbe18ce
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-29T13:35:22.051Z — VERIFY — ok

By: CODER

Note: verified-202612291327-PKPCYQ
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T13:35:15.028Z, excerpt_hash=sha256:6c048cf023e723cca5b6f1b9dd09a7f115a2ccbd49006787909f47816e068e36

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291327-PKPCYQ/blueprint/resolved-snapshot.json
- old_digest: 28b4269d006a5a8336274d94616d7e009bce861cec361231a374dfa5ad287f96
- current_digest: 28b4269d006a5a8336274d94616d7e009bce861cec361231a374dfa5ad287f96
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291327-PKPCYQ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612291327-PKPCYQ --result verified-202612291327-PKPCYQ --commit 9f2a533644ed435220a88f36316e76c5d0c49bc9
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the implementation commit to restore prior menus.

## Findings

Command: cargo test --offline
Result: pass
Evidence: 853 passed, 57 ignored by test definitions. Includes local network lifecycle and terminal raster, menu parity and LAN loopback.
Scope: workspace defaults.

Command: cargo test --offline --features graphical --bin openburseg
Result: pass
Evidence: 84 passed, 63 ignored by test definitions. Navigation, settings and host tests.
Scope: graphical test harness.

Command: cargo build --offline && cargo build --offline --features graphical
Result: pass
Evidence: dev builds completed.
Scope: default and graphical targets.

Command: git diff --check
Result: pass
Evidence: no whitespace errors.
Scope: implementation changes before commit.

Review: 518ec3a keeps network pumps outside local per-frame options. Results supersede options and retain replay, host rematch and leave. Campaign-specific actions remain in campaign contexts. No external relay, manual clipboard or interactive display validation. Clippy completed with warnings.
