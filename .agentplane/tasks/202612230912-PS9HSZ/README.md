---
id: "202612230912-PS9HSZ"
title: "Support host-ready mixed multiplayer rosters and native menu entry"
result_summary: "verified-202612230912-PS9HSZ"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 20
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T09:13:10.964Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T09:19:06.148Z"
  updated_by: "CODER"
  note: "verified-202612230912-PS9HSZ"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-23T09:18:54.158Z"
  updated_by: "EVALUATOR"
  note: "Roster validation, simulation startup, main menu and LAN settings match the approved scope."
  evaluated_sha: "afc8ed2866a081c3e31a347a6f2878e946dbc8d4"
  blueprint_digest: "669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67"
  evidence_refs:
    - ".agentplane/tasks/202612230912-PS9HSZ/README.md"
    - ".agentplane/tasks/202612230912-PS9HSZ/quality/20261223-091854158-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612230912-PS9HSZ/quality/20261223-091854158-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612230912-PS9HSZ/quality/20261223-091854158-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612230912-PS9HSZ/blueprint/resolved-snapshot.json"
    - "cargo test --offline"
    - "cargo check --offline --features graphical --bin openburseg"
  findings:
    - "Start requires the ready host and an opponent. Stale exclusion decisions are refused. Cancel leaves the roster intact."
commit:
  hash: "afc8ed2866a081c3e31a347a6f2878e946dbc8d4"
  message: "🎮 PS9HSZ code: support mixed multiplayer rosters and title menu access"
comments:
  -
    author: "CODER"
    body: "Start: Implement the approved multiplayer roster, title and connection changes with local regression coverage."
  -
    author: "CODER"
    body: "Blocked: Two new regression tests exposed the existing two-human constraint in world setup. Resolve inside approved multiplayer scope."
  -
    author: "CODER"
    body: "Start: Apply the same approved roster requirement in world setup and rerun regression checks."
  -
    author: "CODER"
    body: "Blocked: Commit hook requires code scope in the subject. No change to verified source or acceptance criteria."
  -
    author: "CODER"
    body: "Start: Retry the implementation commit with the registered code scope and unchanged tested files."
  -
    author: "CODER"
    body: "Verified: verified-202612230912-PS9HSZ. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-23T09:13:11.596Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the approved multiplayer roster, title and connection changes with local regression coverage."
  -
    type: "status"
    at: "2026-12-23T09:16:19.208Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Two new regression tests exposed the existing two-human constraint in world setup. Resolve inside approved multiplayer scope."
  -
    type: "status"
    at: "2026-12-23T09:16:24.561Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: Apply the same approved roster requirement in world setup and rerun regression checks."
  -
    type: "verify"
    at: "2026-12-23T09:18:20.516Z"
    author: "CODER"
    state: "ok"
    note: "781 tests passed with 54 ignored. Graphical target compiled, confirmation and cancellation reviewed, formatting and whitespace checks passed."
  -
    type: "status"
    at: "2026-12-23T09:18:32.708Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Commit hook requires code scope in the subject. No change to verified source or acceptance criteria."
  -
    type: "status"
    at: "2026-12-23T09:18:38.903Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: Retry the implementation commit with the registered code scope and unchanged tested files."
  -
    type: "verify"
    at: "2026-12-23T09:18:43.283Z"
    author: "CODER"
    state: "ok"
    note: "Verified unchanged implementation with 781 passing tests, graphical build check, whitespace and formatting checks."
  -
    type: "verify"
    at: "2026-12-23T09:18:47.360Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612230912-PS9HSZ"
  -
    type: "verify"
    at: "2026-12-23T09:18:54.684Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612230912-PS9HSZ"
  -
    type: "verify"
    at: "2026-12-23T09:19:06.148Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612230912-PS9HSZ"
  -
    type: "status"
    at: "2026-12-23T09:19:06.239Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612230912-PS9HSZ. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-23T09:19:06.239Z"
doc_updated_by: "CODER"
description: "Allow one or two bot or human opponents, explicit ready and host confirmation, title menu, game font and optional LAN port."
sections:
  Summary: |-
    Support host-ready mixed multiplayer rosters and native menu entry

    Allow one or two bot or human opponents, explicit ready and host confirmation, title menu, game font and optional LAN port.
  Scope: |-
    - In scope: Allow one or two bot or human opponents, explicit ready and host confirmation, title menu, game font and optional LAN port.
    - Out of scope: unrelated refactors not required for "Support host-ready mixed multiplayer rosters and native menu entry".
  Plan: "Implement mixed rosters, explicit host readiness and confirmed exclusion, integrate menu, font and LAN parsing, test locally and commit."
  Verify Steps: "Run cargo test --offline for roster, start validation, menu and address coverage. Run cargo check --offline --features graphical --bin openburseg for UI integration and git diff --check for whitespace. Review confirmation and cancel paths."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T09:18:20.516Z — VERIFY — ok

    By: CODER

    Note: 781 tests passed with 54 ignored. Graphical target compiled, confirmation and cancellation reviewed, formatting and whitespace checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T09:18:20.245Z, excerpt_hash=sha256:0f9014eb5ddd104663b05c28b618b8108c9d0aa866b7d01c4a5cb283c503bf69

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230912-PS9HSZ/blueprint/resolved-snapshot.json
    - old_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
    - current_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230912-PS9HSZ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612230912-PS9HSZ
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-23T09:18:43.283Z — VERIFY — ok

    By: CODER

    Note: Verified unchanged implementation with 781 passing tests, graphical build check, whitespace and formatting checks.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T09:18:38.903Z, excerpt_hash=sha256:0f9014eb5ddd104663b05c28b618b8108c9d0aa866b7d01c4a5cb283c503bf69

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230912-PS9HSZ/blueprint/resolved-snapshot.json
    - old_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
    - current_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230912-PS9HSZ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612230912-PS9HSZ --result verified-202612230912-PS9HSZ --commit afc8ed2866a081c3e31a347a6f2878e946dbc8d4
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-23T09:18:47.360Z — VERIFY — ok

    By: CODER

    Note: verified-202612230912-PS9HSZ
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T09:18:43.343Z, excerpt_hash=sha256:0f9014eb5ddd104663b05c28b618b8108c9d0aa866b7d01c4a5cb283c503bf69

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230912-PS9HSZ/blueprint/resolved-snapshot.json
    - old_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
    - current_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230912-PS9HSZ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612230912-PS9HSZ --result verified-202612230912-PS9HSZ --commit afc8ed2866a081c3e31a347a6f2878e946dbc8d4
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-23T09:18:54.684Z — VERIFY — ok

    By: CODER

    Note: verified-202612230912-PS9HSZ
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T09:18:47.414Z, excerpt_hash=sha256:0f9014eb5ddd104663b05c28b618b8108c9d0aa866b7d01c4a5cb283c503bf69

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230912-PS9HSZ/blueprint/resolved-snapshot.json
    - old_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
    - current_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230912-PS9HSZ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612230912-PS9HSZ --result verified-202612230912-PS9HSZ --commit afc8ed2866a081c3e31a347a6f2878e946dbc8d4
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-23T09:19:06.148Z — VERIFY — ok

    By: CODER

    Note: verified-202612230912-PS9HSZ
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T09:18:54.738Z, excerpt_hash=sha256:0f9014eb5ddd104663b05c28b618b8108c9d0aa866b7d01c4a5cb283c503bf69

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230912-PS9HSZ/blueprint/resolved-snapshot.json
    - old_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
    - current_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230912-PS9HSZ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612230912-PS9HSZ --result verified-202612230912-PS9HSZ --commit 04631fdaa1fb1bd8985797b27fea7016e54d96d5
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
    Initial cargo test --offline failed two new cases because world creation still required two humans. Updated world validation to count occupied seats. Cargo.toml identifies the graphical binary as openburseg (source play.rs).
    Command: cargo test --offline
    Result: pass
    Evidence: 781 passed, 54 ignored, 0 failed, including offline_lan_real_websockets and both bot counts.
    Scope: Lobby, simulation, guest removal, title selection, LAN port parsing.
    Command: cargo check --offline --features graphical --bin openburseg
    Result: pass
    Evidence: Graphical target compiled. Existing relay rustls deprecation warning.
    Scope: Title dispatch, connection form, game settings font and lobby UI. Reviewed Cancel and Escape paths for no lobby mutation. No interactive graphical or external relay session.
    Command: git diff --check
    Result: pass
    Evidence: No output.
    Scope: All tracked changes.
    Commit hook rejected the multiplayer subject scope. Use the registered code scope for this task.
id_source: "generated"
---
## Summary

Support host-ready mixed multiplayer rosters and native menu entry

Allow one or two bot or human opponents, explicit ready and host confirmation, title menu, game font and optional LAN port.

## Scope

- In scope: Allow one or two bot or human opponents, explicit ready and host confirmation, title menu, game font and optional LAN port.
- Out of scope: unrelated refactors not required for "Support host-ready mixed multiplayer rosters and native menu entry".

## Plan

Implement mixed rosters, explicit host readiness and confirmed exclusion, integrate menu, font and LAN parsing, test locally and commit.

## Verify Steps

Run cargo test --offline for roster, start validation, menu and address coverage. Run cargo check --offline --features graphical --bin openburseg for UI integration and git diff --check for whitespace. Review confirmation and cancel paths.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T09:18:20.516Z — VERIFY — ok

By: CODER

Note: 781 tests passed with 54 ignored. Graphical target compiled, confirmation and cancellation reviewed, formatting and whitespace checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T09:18:20.245Z, excerpt_hash=sha256:0f9014eb5ddd104663b05c28b618b8108c9d0aa866b7d01c4a5cb283c503bf69

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230912-PS9HSZ/blueprint/resolved-snapshot.json
- old_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
- current_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230912-PS9HSZ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612230912-PS9HSZ
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-23T09:18:43.283Z — VERIFY — ok

By: CODER

Note: Verified unchanged implementation with 781 passing tests, graphical build check, whitespace and formatting checks.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T09:18:38.903Z, excerpt_hash=sha256:0f9014eb5ddd104663b05c28b618b8108c9d0aa866b7d01c4a5cb283c503bf69

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230912-PS9HSZ/blueprint/resolved-snapshot.json
- old_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
- current_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230912-PS9HSZ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612230912-PS9HSZ --result verified-202612230912-PS9HSZ --commit afc8ed2866a081c3e31a347a6f2878e946dbc8d4
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-23T09:18:47.360Z — VERIFY — ok

By: CODER

Note: verified-202612230912-PS9HSZ
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T09:18:43.343Z, excerpt_hash=sha256:0f9014eb5ddd104663b05c28b618b8108c9d0aa866b7d01c4a5cb283c503bf69

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230912-PS9HSZ/blueprint/resolved-snapshot.json
- old_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
- current_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230912-PS9HSZ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612230912-PS9HSZ --result verified-202612230912-PS9HSZ --commit afc8ed2866a081c3e31a347a6f2878e946dbc8d4
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-23T09:18:54.684Z — VERIFY — ok

By: CODER

Note: verified-202612230912-PS9HSZ
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T09:18:47.414Z, excerpt_hash=sha256:0f9014eb5ddd104663b05c28b618b8108c9d0aa866b7d01c4a5cb283c503bf69

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230912-PS9HSZ/blueprint/resolved-snapshot.json
- old_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
- current_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230912-PS9HSZ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612230912-PS9HSZ --result verified-202612230912-PS9HSZ --commit afc8ed2866a081c3e31a347a6f2878e946dbc8d4
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-23T09:19:06.148Z — VERIFY — ok

By: CODER

Note: verified-202612230912-PS9HSZ
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T09:18:54.738Z, excerpt_hash=sha256:0f9014eb5ddd104663b05c28b618b8108c9d0aa866b7d01c4a5cb283c503bf69

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230912-PS9HSZ/blueprint/resolved-snapshot.json
- old_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
- current_digest: 669a25e5032558f12bb7ac36e0d0de587438ca41332c15231d14a28b08ad9c67
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230912-PS9HSZ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612230912-PS9HSZ --result verified-202612230912-PS9HSZ --commit 04631fdaa1fb1bd8985797b27fea7016e54d96d5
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

Initial cargo test --offline failed two new cases because world creation still required two humans. Updated world validation to count occupied seats. Cargo.toml identifies the graphical binary as openburseg (source play.rs).
Command: cargo test --offline
Result: pass
Evidence: 781 passed, 54 ignored, 0 failed, including offline_lan_real_websockets and both bot counts.
Scope: Lobby, simulation, guest removal, title selection, LAN port parsing.
Command: cargo check --offline --features graphical --bin openburseg
Result: pass
Evidence: Graphical target compiled. Existing relay rustls deprecation warning.
Scope: Title dispatch, connection form, game settings font and lobby UI. Reviewed Cancel and Escape paths for no lobby mutation. No interactive graphical or external relay session.
Command: git diff --check
Result: pass
Evidence: No output.
Scope: All tracked changes.
Commit hook rejected the multiplayer subject scope. Use the registered code scope for this task.
