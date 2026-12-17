---
id: "202612170637-YKC4JC"
title: "Persist pause menu preferences and reorganize options"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 8
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T06:37:27.999Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T06:47:09.416Z"
  updated_by: "CODER"
  note: "Persisted pause menu settings beside desktop saves and assets, with Graphics and Sound last and Radar under Graphics."
  attempts: 0
commit: null
comments:
  -
    author: "CODER"
    body: "Start: implement the approved pause layout and desktop preferences with focused tests."
events:
  -
    type: "status"
    at: "2026-12-17T06:37:32.081Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: implement the approved pause layout and desktop preferences with focused tests."
  -
    type: "verify"
    at: "2026-12-17T06:46:38.723Z"
    author: "CODER"
    state: "ok"
    note: "The graphical package passed 752 tests, including settings persistence and action-only coverage. Desktop and WASM builds, source validation, and diff checks also passed."
  -
    type: "verify"
    at: "2026-12-17T06:47:09.416Z"
    author: "CODER"
    state: "ok"
    note: "Persisted pause menu settings beside desktop saves and assets, with Graphics and Sound last and Radar under Graphics."
doc_version: 3
doc_updated_at: "2026-12-17T06:47:45.255Z"
doc_updated_by: "CODER"
description: "Move Radar to Graphics, put Graphics and Sound last, and persist actual user settings beside assets and saves."
sections:
  Summary: "Reorganize Options and persist pause preferences across desktop launches."
  Scope: "Pause menu and presentation, the graphical host and native configuration store, mission preference application, and focused tests. Use the existing user data directory without new dependencies or network access. Preserve the active renderer task changes."
  Plan: "Reorder Options and move Radar to Graphics. Persist changed preferences in a settings.ini beside desktop saves and assets and restore them through the host startup and mission load paths. Verify with graphical package tests, production check and diff validation."
  Verify Steps: |-
    - Run `cargo test --offline --locked -p openburseg --features graphical` for pause menu navigation, settings persistence and graphical host integration.
    - Run `cargo check --offline --locked -p openburseg --features graphical --bin openburseg` for the production desktop path.
    - Run `git diff --check` and inspect full Git status for unrelated changes.
  Verification: |-
    Pending implementation.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T06:46:38.723Z — VERIFY — ok

    By: CODER

    Note: The graphical package passed 752 tests, including settings persistence and action-only coverage. Desktop and WASM builds, source validation, and diff checks also passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T06:37:32.081Z, excerpt_hash=sha256:400f934e7f66b758e4d8bae26531e85664885bb51696efaeec1eb977218b1504

    Details:

    Command: cargo test --offline --locked -p openburseg --features graphical
    Result: pass
    Evidence: 752 passed, 101 ignored by the existing test configuration. The host test covers graphics and sound changes, radar, reloading preferences and older mission saves, and no file creation or replacement for previews and save commands.
    Scope: pause options, native settings, and graphical host.

    Command: cargo check --offline --locked -p openburseg --features graphical --bin openburseg
    Result: pass
    Evidence: production desktop host compiles.
    Scope: desktop startup and configuration.

    Command: cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
    Result: pass
    Evidence: production WASM host compiles.
    Scope: portable menu layout.

    Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
    Result: pass
    Evidence: 861 paths checked.
    Scope: repository Rust documentation and source file size.

    Command: git diff --check and git status --short --untracked-files=all
    Result: pass
    Evidence: no whitespace errors. The six previously modified graphics audit and renderer paths belong to the active renderer task and are excluded from this task commit.
    Scope: task diff and checkout state.

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170637-YKC4JC/blueprint/resolved-snapshot.json
    - old_digest: db153c548b1efa5eac07314ab5d0c263e74cd5d3054c4767f95e48ecf5e8ae3a
    - current_digest: db153c548b1efa5eac07314ab5d0c263e74cd5d3054c4767f95e48ecf5e8ae3a
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170637-YKC4JC

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612170637-YKC4JC
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-17T06:47:09.416Z — VERIFY — ok

    By: CODER

    Note: Persisted pause menu settings beside desktop saves and assets, with Graphics and Sound last and Radar under Graphics.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T06:46:38.781Z, excerpt_hash=sha256:400f934e7f66b758e4d8bae26531e85664885bb51696efaeec1eb977218b1504

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170637-YKC4JC/blueprint/resolved-snapshot.json
    - old_digest: db153c548b1efa5eac07314ab5d0c263e74cd5d3054c4767f95e48ecf5e8ae3a
    - current_digest: db153c548b1efa5eac07314ab5d0c263e74cd5d3054c4767f95e48ecf5e8ae3a
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170637-YKC4JC

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612170637-YKC4JC --result verified-202612170637-YKC4JC --commit 38de30dfeece57465af0fa1ba24492ee463a1dbb
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the task commit. Existing mission saves remain readable and the settings file can be removed independently."
  Findings: |-
    The checkout contains in-progress changes for task 202612170624-BTHSWP.

    - Observation: The code is committed and verified, but the EVALUATOR recording command requires no dirty tracked paths outside this task subtree. Six pre-existing renderer and audit changes fail that gate.
      Impact: Only AgentPlane closeout is pending. The implementation and its local verification are complete.
      Resolution: Record the quality review when the renderer task has reconciled those six paths. Keep those changes outside this task.
id_source: "generated"
---
## Summary

Reorganize Options and persist pause preferences across desktop launches.

## Scope

Pause menu and presentation, the graphical host and native configuration store, mission preference application, and focused tests. Use the existing user data directory without new dependencies or network access. Preserve the active renderer task changes.

## Plan

Reorder Options and move Radar to Graphics. Persist changed preferences in a settings.ini beside desktop saves and assets and restore them through the host startup and mission load paths. Verify with graphical package tests, production check and diff validation.

## Verify Steps

- Run `cargo test --offline --locked -p openburseg --features graphical` for pause menu navigation, settings persistence and graphical host integration.
- Run `cargo check --offline --locked -p openburseg --features graphical --bin openburseg` for the production desktop path.
- Run `git diff --check` and inspect full Git status for unrelated changes.

## Verification

Pending implementation.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T06:46:38.723Z — VERIFY — ok

By: CODER

Note: The graphical package passed 752 tests, including settings persistence and action-only coverage. Desktop and WASM builds, source validation, and diff checks also passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T06:37:32.081Z, excerpt_hash=sha256:400f934e7f66b758e4d8bae26531e85664885bb51696efaeec1eb977218b1504

Details:

Command: cargo test --offline --locked -p openburseg --features graphical
Result: pass
Evidence: 752 passed, 101 ignored by the existing test configuration. The host test covers graphics and sound changes, radar, reloading preferences and older mission saves, and no file creation or replacement for previews and save commands.
Scope: pause options, native settings, and graphical host.

Command: cargo check --offline --locked -p openburseg --features graphical --bin openburseg
Result: pass
Evidence: production desktop host compiles.
Scope: desktop startup and configuration.

Command: cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
Result: pass
Evidence: production WASM host compiles.
Scope: portable menu layout.

Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
Result: pass
Evidence: 861 paths checked.
Scope: repository Rust documentation and source file size.

Command: git diff --check and git status --short --untracked-files=all
Result: pass
Evidence: no whitespace errors. The six previously modified graphics audit and renderer paths belong to the active renderer task and are excluded from this task commit.
Scope: task diff and checkout state.

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170637-YKC4JC/blueprint/resolved-snapshot.json
- old_digest: db153c548b1efa5eac07314ab5d0c263e74cd5d3054c4767f95e48ecf5e8ae3a
- current_digest: db153c548b1efa5eac07314ab5d0c263e74cd5d3054c4767f95e48ecf5e8ae3a
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170637-YKC4JC

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612170637-YKC4JC
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-17T06:47:09.416Z — VERIFY — ok

By: CODER

Note: Persisted pause menu settings beside desktop saves and assets, with Graphics and Sound last and Radar under Graphics.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T06:46:38.781Z, excerpt_hash=sha256:400f934e7f66b758e4d8bae26531e85664885bb51696efaeec1eb977218b1504

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170637-YKC4JC/blueprint/resolved-snapshot.json
- old_digest: db153c548b1efa5eac07314ab5d0c263e74cd5d3054c4767f95e48ecf5e8ae3a
- current_digest: db153c548b1efa5eac07314ab5d0c263e74cd5d3054c4767f95e48ecf5e8ae3a
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170637-YKC4JC

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612170637-YKC4JC --result verified-202612170637-YKC4JC --commit 38de30dfeece57465af0fa1ba24492ee463a1dbb
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the task commit. Existing mission saves remain readable and the settings file can be removed independently.

## Findings

The checkout contains in-progress changes for task 202612170624-BTHSWP.

- Observation: The code is committed and verified, but the EVALUATOR recording command requires no dirty tracked paths outside this task subtree. Six pre-existing renderer and audit changes fail that gate.
  Impact: Only AgentPlane closeout is pending. The implementation and its local verification are complete.
  Resolution: Record the quality review when the renderer task has reconciled those six paths. Keep those changes outside this task.
