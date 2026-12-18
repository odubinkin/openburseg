---
id: "202612181618-DWF2XC"
title: "Configure own structure attacks and bump OpenBurseg to 0.4.1"
result_summary: "Added persistent Attack Own Base control and bumped OpenBurseg to 0.4.1. All 821 enabled tests passed."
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
  updated_at: "2026-12-18T16:18:57.785Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-18T16:23:26.219Z"
  updated_by: "CODER"
  note: "Added persistent Attack Own Base control and bumped OpenBurseg to 0.4.1. All 821 enabled tests passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-18T16:23:16.795Z"
  updated_by: "EVALUATOR"
  note: "Both input paths preserve default orders and forward blocked clicks to normal building selection. Version and menu layout verified."
  evaluated_sha: "0a0d594961495da509c2a8310889ad97a53a41ec"
  blueprint_digest: "ea4ae0f37be8c57834c2adcf1cd1cb9971ac8244e1e55e3f271d1dfa5e72eac7"
  evidence_refs:
    - ".agentplane/tasks/202612181618-DWF2XC/README.md"
    - ".agentplane/tasks/202612181618-DWF2XC/quality/20261218-162316795-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612181618-DWF2XC/quality/20261218-162316795-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612181618-DWF2XC/quality/20261218-162316795-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612181618-DWF2XC/blueprint/resolved-snapshot.json"
    - "src/world/control/group.rs"
    - "src/bin/host/tests/pointer.rs"
    - "cargo test --offline --locked --features graphical --bin openburseg"
  findings:
    - "Ownership check limits selection override to player buildings. Group and retained selection clear before dispatch. Old preferences default to Allow."
commit:
  hash: "0a0d594961495da509c2a8310889ad97a53a41ec"
  message: "✨ DWF2XC code: allow selecting owned buildings instead of attacking in 0.4.1"
comments:
  -
    author: "CODER"
    body: "Start: implement approved Controls preference and local 0.4.1 version update."
  -
    author: "CODER"
    body: "Verified: Added persistent Attack Own Base control and bumped OpenBurseg to 0.4.1. All 821 enabled tests passed.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-18T16:19:03.223Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: implement approved Controls preference and local 0.4.1 version update."
  -
    type: "verify"
    at: "2026-12-18T16:23:03.677Z"
    author: "CODER"
    state: "ok"
    note: "Cargo tests passed (754 default and 67 graphical), including eight building click cases, rendering and persistence. Version parity 0.4.1 and git diff --check passed."
  -
    type: "verify"
    at: "2026-12-18T16:23:08.605Z"
    author: "CODER"
    state: "ok"
    note: "Added persistent Attack Own Base control and bumped OpenBurseg to 0.4.1. All 821 enabled tests passed."
  -
    type: "verify"
    at: "2026-12-18T16:23:17.571Z"
    author: "CODER"
    state: "ok"
    note: "Added persistent Attack Own Base control and bumped OpenBurseg to 0.4.1. All 821 enabled tests passed."
  -
    type: "verify"
    at: "2026-12-18T16:23:26.219Z"
    author: "CODER"
    state: "ok"
    note: "Added persistent Attack Own Base control and bumped OpenBurseg to 0.4.1. All 821 enabled tests passed."
  -
    type: "status"
    at: "2026-12-18T16:23:26.351Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Added persistent Attack Own Base control and bumped OpenBurseg to 0.4.1. All 821 enabled tests passed.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-18T16:23:26.351Z"
doc_updated_by: "CODER"
description: "Persist an Allow/Block control defaulting to Allow. Select owned buildings instead of attacking when blocked for single and grouped units. Update local package version only."
sections:
  Summary: |-
    Configure own structure attacks and bump OpenBurseg to 0.4.1

    Persist an Allow/Block control defaulting to Allow. Select owned buildings instead of attacking when blocked for single and grouped units. Update local package version only.
  Scope: |-
    - In scope: Persist an Allow/Block control defaulting to Allow. Select owned buildings instead of attacking when blocked for single and grouped units. Update local package version only.
    - Out of scope: unrelated refactors not required for "Configure own structure attacks and bump OpenBurseg to 0.4.1".
  Plan: "Release plan: version=0.4.1, tag=none, scope=local Cargo metadata only. Add persistent Attack Own Base control, route blocked friendly attacks to selection and test both settings. No publication."
  Verify Steps: |-
    1. Run cargo test --offline --locked for menu, persistence, default behavior, single and group structure selection and regressions.
    2. Check label fit and package version parity in Cargo.toml and Cargo.lock.
    3. Run git diff --check for whitespace errors.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-18T16:23:03.677Z — VERIFY — ok

    By: CODER

    Note: Cargo tests passed (754 default and 67 graphical), including eight building click cases, rendering and persistence. Version parity 0.4.1 and git diff --check passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T16:23:03.277Z, excerpt_hash=sha256:5f94752bb60a1e1b96a2437af4c26ba7c08aeae142393f8e013fcbe5191cf687

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612181618-DWF2XC/blueprint/resolved-snapshot.json
    - old_digest: ea4ae0f37be8c57834c2adcf1cd1cb9971ac8244e1e55e3f271d1dfa5e72eac7
    - current_digest: ea4ae0f37be8c57834c2adcf1cd1cb9971ac8244e1e55e3f271d1dfa5e72eac7
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612181618-DWF2XC

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612181618-DWF2XC
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-18T16:23:08.605Z — VERIFY — ok

    By: CODER

    Note: Added persistent Attack Own Base control and bumped OpenBurseg to 0.4.1. All 821 enabled tests passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T16:23:03.748Z, excerpt_hash=sha256:5f94752bb60a1e1b96a2437af4c26ba7c08aeae142393f8e013fcbe5191cf687

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612181618-DWF2XC/blueprint/resolved-snapshot.json
    - old_digest: ea4ae0f37be8c57834c2adcf1cd1cb9971ac8244e1e55e3f271d1dfa5e72eac7
    - current_digest: ea4ae0f37be8c57834c2adcf1cd1cb9971ac8244e1e55e3f271d1dfa5e72eac7
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612181618-DWF2XC

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612181618-DWF2XC --result verified-202612181618-DWF2XC --commit 0a0d594961495da509c2a8310889ad97a53a41ec
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-18T16:23:17.571Z — VERIFY — ok

    By: CODER

    Note: Added persistent Attack Own Base control and bumped OpenBurseg to 0.4.1. All 821 enabled tests passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T16:23:08.679Z, excerpt_hash=sha256:5f94752bb60a1e1b96a2437af4c26ba7c08aeae142393f8e013fcbe5191cf687

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612181618-DWF2XC/blueprint/resolved-snapshot.json
    - old_digest: ea4ae0f37be8c57834c2adcf1cd1cb9971ac8244e1e55e3f271d1dfa5e72eac7
    - current_digest: ea4ae0f37be8c57834c2adcf1cd1cb9971ac8244e1e55e3f271d1dfa5e72eac7
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612181618-DWF2XC

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612181618-DWF2XC --result verified-202612181618-DWF2XC --commit 0a0d594961495da509c2a8310889ad97a53a41ec
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-18T16:23:26.219Z — VERIFY — ok

    By: CODER

    Note: Added persistent Attack Own Base control and bumped OpenBurseg to 0.4.1. All 821 enabled tests passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T16:23:17.646Z, excerpt_hash=sha256:5f94752bb60a1e1b96a2437af4c26ba7c08aeae142393f8e013fcbe5191cf687

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612181618-DWF2XC/blueprint/resolved-snapshot.json
    - old_digest: ea4ae0f37be8c57834c2adcf1cd1cb9971ac8244e1e55e3f271d1dfa5e72eac7
    - current_digest: ea4ae0f37be8c57834c2adcf1cd1cb9971ac8244e1e55e3f271d1dfa5e72eac7
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612181618-DWF2XC

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612181618-DWF2XC --result verified-202612181618-DWF2XC --commit 304b1ba8e3cbd6faba2723c3c5b598403e7ee846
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
    OpenBurseg 0.4.1 adds ATTACK OWN BASE under Controls. ALLOW preserves existing orders. BLOCK selects owned buildings with single units and groups in Modern and Classic modes. Preferences persist across sessions.
    - Command: cargo test --offline --locked
    - Result: pass
    - Evidence: 754 passed, 49 ignored by default.
    - Scope: library, menu rendering, settings navigation, CLI and extractor.
    - Command: cargo test --offline --locked --features graphical --bin openburseg
    - Result: pass
    - Evidence: 67 passed, 63 ignored by default. All eight combinations of mode, selection and setting passed.
    - Scope: graphical host, pointer input and persistence.
    - Command: git diff --check
    - Result: pass
    - Evidence: no whitespace errors. Label ends at x=152 before value x=176.
    - Scope: changed files and menu layout.
    - Command: ap release plan --patch
    - Result: fail
    - Evidence: framework-only command. The local version was checked with cargo metadata --format-version 1 --no-deps --locked --offline and both Cargo files agree on 0.4.1. No tag or publication requested.
    - Scope: local package metadata. Commit subject scope corrected to code after hook validation.
id_source: "generated"
---
## Summary

Configure own structure attacks and bump OpenBurseg to 0.4.1

Persist an Allow/Block control defaulting to Allow. Select owned buildings instead of attacking when blocked for single and grouped units. Update local package version only.

## Scope

- In scope: Persist an Allow/Block control defaulting to Allow. Select owned buildings instead of attacking when blocked for single and grouped units. Update local package version only.
- Out of scope: unrelated refactors not required for "Configure own structure attacks and bump OpenBurseg to 0.4.1".

## Plan

Release plan: version=0.4.1, tag=none, scope=local Cargo metadata only. Add persistent Attack Own Base control, route blocked friendly attacks to selection and test both settings. No publication.

## Verify Steps

1. Run cargo test --offline --locked for menu, persistence, default behavior, single and group structure selection and regressions.
2. Check label fit and package version parity in Cargo.toml and Cargo.lock.
3. Run git diff --check for whitespace errors.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-18T16:23:03.677Z — VERIFY — ok

By: CODER

Note: Cargo tests passed (754 default and 67 graphical), including eight building click cases, rendering and persistence. Version parity 0.4.1 and git diff --check passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T16:23:03.277Z, excerpt_hash=sha256:5f94752bb60a1e1b96a2437af4c26ba7c08aeae142393f8e013fcbe5191cf687

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612181618-DWF2XC/blueprint/resolved-snapshot.json
- old_digest: ea4ae0f37be8c57834c2adcf1cd1cb9971ac8244e1e55e3f271d1dfa5e72eac7
- current_digest: ea4ae0f37be8c57834c2adcf1cd1cb9971ac8244e1e55e3f271d1dfa5e72eac7
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612181618-DWF2XC

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612181618-DWF2XC
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-18T16:23:08.605Z — VERIFY — ok

By: CODER

Note: Added persistent Attack Own Base control and bumped OpenBurseg to 0.4.1. All 821 enabled tests passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T16:23:03.748Z, excerpt_hash=sha256:5f94752bb60a1e1b96a2437af4c26ba7c08aeae142393f8e013fcbe5191cf687

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612181618-DWF2XC/blueprint/resolved-snapshot.json
- old_digest: ea4ae0f37be8c57834c2adcf1cd1cb9971ac8244e1e55e3f271d1dfa5e72eac7
- current_digest: ea4ae0f37be8c57834c2adcf1cd1cb9971ac8244e1e55e3f271d1dfa5e72eac7
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612181618-DWF2XC

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612181618-DWF2XC --result verified-202612181618-DWF2XC --commit 0a0d594961495da509c2a8310889ad97a53a41ec
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-18T16:23:17.571Z — VERIFY — ok

By: CODER

Note: Added persistent Attack Own Base control and bumped OpenBurseg to 0.4.1. All 821 enabled tests passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T16:23:08.679Z, excerpt_hash=sha256:5f94752bb60a1e1b96a2437af4c26ba7c08aeae142393f8e013fcbe5191cf687

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612181618-DWF2XC/blueprint/resolved-snapshot.json
- old_digest: ea4ae0f37be8c57834c2adcf1cd1cb9971ac8244e1e55e3f271d1dfa5e72eac7
- current_digest: ea4ae0f37be8c57834c2adcf1cd1cb9971ac8244e1e55e3f271d1dfa5e72eac7
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612181618-DWF2XC

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612181618-DWF2XC --result verified-202612181618-DWF2XC --commit 0a0d594961495da509c2a8310889ad97a53a41ec
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-18T16:23:26.219Z — VERIFY — ok

By: CODER

Note: Added persistent Attack Own Base control and bumped OpenBurseg to 0.4.1. All 821 enabled tests passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T16:23:17.646Z, excerpt_hash=sha256:5f94752bb60a1e1b96a2437af4c26ba7c08aeae142393f8e013fcbe5191cf687

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612181618-DWF2XC/blueprint/resolved-snapshot.json
- old_digest: ea4ae0f37be8c57834c2adcf1cd1cb9971ac8244e1e55e3f271d1dfa5e72eac7
- current_digest: ea4ae0f37be8c57834c2adcf1cd1cb9971ac8244e1e55e3f271d1dfa5e72eac7
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612181618-DWF2XC

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612181618-DWF2XC --result verified-202612181618-DWF2XC --commit 304b1ba8e3cbd6faba2723c3c5b598403e7ee846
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

OpenBurseg 0.4.1 adds ATTACK OWN BASE under Controls. ALLOW preserves existing orders. BLOCK selects owned buildings with single units and groups in Modern and Classic modes. Preferences persist across sessions.
- Command: cargo test --offline --locked
- Result: pass
- Evidence: 754 passed, 49 ignored by default.
- Scope: library, menu rendering, settings navigation, CLI and extractor.
- Command: cargo test --offline --locked --features graphical --bin openburseg
- Result: pass
- Evidence: 67 passed, 63 ignored by default. All eight combinations of mode, selection and setting passed.
- Scope: graphical host, pointer input and persistence.
- Command: git diff --check
- Result: pass
- Evidence: no whitespace errors. Label ends at x=152 before value x=176.
- Scope: changed files and menu layout.
- Command: ap release plan --patch
- Result: fail
- Evidence: framework-only command. The local version was checked with cargo metadata --format-version 1 --no-deps --locked --offline and both Cargo files agree on 0.4.1. No tag or publication requested.
- Scope: local package metadata. Commit subject scope corrected to code after hook validation.
