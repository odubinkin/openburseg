---
id: "202612300425-4H5AFB"
title: "Unify campaign and multiplayer gameplay rules without changing campaign behavior"
result_summary: "Shared campaign input, orders, production, feedback and sight with network players and verified stock flight and launch behavior."
status: "DONE"
priority: "high"
owner: "CODER"
revision: 13
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-30T04:25:36.318Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T04:38:55.415Z"
  updated_by: "CODER"
  note: "Shared campaign input, orders, production, feedback and sight with network players and verified stock flight and launch behavior."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T04:38:48.573Z"
  updated_by: "EVALUATOR"
  note: "Shared gameplay decisions passed campaign and multiplayer regression checks."
  evaluated_sha: "86c96b9eac7cf792ec2af4d1c67db2a945347c3f"
  blueprint_digest: "967988e494af6ae331cfb378e4dc281cd5f6a2c537150708d86446c366de1261"
  evidence_refs:
    - ".agentplane/tasks/202612300425-4H5AFB/README.md"
    - ".agentplane/tasks/202612300425-4H5AFB/quality/20261230-043848573-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612300425-4H5AFB/quality/20261230-043848573-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612300425-4H5AFB/quality/20261230-043848573-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612300425-4H5AFB/blueprint/resolved-snapshot.json"
    - "cargo test --offline"
    - "cargo test --offline --features graphical --bin openburseg"
    - "cargo test --offline --lib stock_ornithopter -- --ignored"
  findings:
    - "No passive scouting or private target detection during overflight. Launch exploration follows campaign rules."
commit:
  hash: "86c96b9eac7cf792ec2af4d1c67db2a945347c3f"
  message: "🎮 4H5AFB code: share campaign commands and visibility across player sessions"
comments:
  -
    author: "CODER"
    body: "Start: Implement the approved shared gameplay refactor using campaign behavior as reference."
  -
    author: "CODER"
    body: "Blocked: Target action extraction must retain the campaign building suppression flag."
  -
    author: "CODER"
    body: "Start: Retain the shared targeting decision for the later campaign selection fallback."
  -
    author: "CODER"
    body: "Verified: Shared campaign input, orders, production, feedback and sight with network players and verified stock flight and launch behavior.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-30T04:25:37.065Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the approved shared gameplay refactor using campaign behavior as reference."
  -
    type: "status"
    at: "2026-12-30T04:30:20.326Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Target action extraction must retain the campaign building suppression flag."
  -
    type: "status"
    at: "2026-12-30T04:30:20.756Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: Retain the shared targeting decision for the later campaign selection fallback."
  -
    type: "verify"
    at: "2026-12-30T04:38:42.454Z"
    author: "CODER"
    state: "ok"
    note: "Offline workspace 868 passed, graphical 87 passed and build checked, two stock flight checks and the first campaign mission passed. Clean whitespace."
  -
    type: "verify"
    at: "2026-12-30T04:38:55.415Z"
    author: "CODER"
    state: "ok"
    note: "Shared campaign input, orders, production, feedback and sight with network players and verified stock flight and launch behavior."
  -
    type: "status"
    at: "2026-12-30T04:38:55.510Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Shared campaign input, orders, production, feedback and sight with network players and verified stock flight and launch behavior.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-30T04:38:55.511Z"
doc_updated_by: "CODER"
description: "Audit mode branches, share command execution, visibility, reactions and player controls, and compare modes against campaign behavior."
sections:
  Summary: "Share gameplay decisions between campaign and network clients and authority, preserving campaign timing, inputs and results."
  Scope: "World control, skirmish execution, sight, combat feedback, audio, host input and equivalence tests. Keep transport, seat authorization, fog filtering and scenario setup distinct."
  Plan: "Audit differences, share player commands, exploration, feedback and UI decisions, then add paired tests and run campaign, network, graphical and stock checks."
  Verify Steps: |-
    1. Run cargo test --offline before and after, including authored campaign replay checks and loopback networking.
    2. Run cargo check --offline --features graphical --bin openburseg and cargo test --offline --features graphical --bin openburseg.
    3. Run stock ornithopter visibility test against extracted assets and git diff --check.
  Verification: |-
    Pending.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T04:38:42.454Z — VERIFY — ok

    By: CODER

    Note: Offline workspace 868 passed, graphical 87 passed and build checked, two stock flight checks and the first campaign mission passed. Clean whitespace.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T04:38:42.130Z, excerpt_hash=sha256:ad5478e7a47ed564347e3dd4db78f962441d0e8da39197179030063dd93b4381

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300425-4H5AFB/blueprint/resolved-snapshot.json
    - old_digest: 967988e494af6ae331cfb378e4dc281cd5f6a2c537150708d86446c366de1261
    - current_digest: 967988e494af6ae331cfb378e4dc281cd5f6a2c537150708d86446c366de1261
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300425-4H5AFB

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612300425-4H5AFB
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-30T04:38:55.415Z — VERIFY — ok

    By: CODER

    Note: Shared campaign input, orders, production, feedback and sight with network players and verified stock flight and launch behavior.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T04:38:42.518Z, excerpt_hash=sha256:ad5478e7a47ed564347e3dd4db78f962441d0e8da39197179030063dd93b4381

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300425-4H5AFB/blueprint/resolved-snapshot.json
    - old_digest: 967988e494af6ae331cfb378e4dc281cd5f6a2c537150708d86446c366de1261
    - current_digest: 967988e494af6ae331cfb378e4dc281cd5f6a2c537150708d86446c366de1261
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300425-4H5AFB

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300425-4H5AFB --result verified-202612300425-4H5AFB --commit a5555d0f5112d255440d1ff2637834805babc8bf
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped implementation commit."
  Findings: |-
    Both modes already advance MissionSimulation, classify clicks, commit orders and use mission music scheduling. Shared classic and modern selection, placement, production, palace, special actions, feedback and exploration. Retained campaign building suppression after an intermediate compile error. Network-only boundaries include authenticated orders and rollback, independent market queues, seat fog and event audiences, setup, elimination, AI ownership, pause and private audio clocks. A hidden yard remains ineligible even directly beneath a zero-sight aircraft. Scouting enables autonomous launches. No live display or speaker playthrough.

    Command: cargo test --offline
    Result: pass
    Evidence: 867 before and 868 after, no failures, including offline_lan_real_websockets and replay tests.
    Scope: Workspace, campaign, seat input and loopback.

    Command: cargo check --offline --features graphical --bin openburseg
    Result: pass
    Evidence: Finished dev profile.
    Scope: Graphical binary.

    Command: cargo test --offline --features graphical --bin openburseg
    Result: pass
    Evidence: 87 passed, 63 ignored by default.
    Scope: Graphical host and client.

    Command: cargo test --offline --lib stock_ornithopter -- --ignored
    Result: pass
    Evidence: 2 passed.
    Scope: Hidden overflight, scouted target, live missile and launch exploration with extracted assets.

    Command: cargo test --offline --lib native_gameplay_chain_atreides_first_mission_return -- --ignored
    Result: pass
    Evidence: 1 passed.
    Scope: First Atreides mission construction and harvester return.

    Command: git diff --check
    Result: pass
    Evidence: No whitespace errors.
    Scope: All modified files.
id_source: "generated"
---
## Summary

Share gameplay decisions between campaign and network clients and authority, preserving campaign timing, inputs and results.

## Scope

World control, skirmish execution, sight, combat feedback, audio, host input and equivalence tests. Keep transport, seat authorization, fog filtering and scenario setup distinct.

## Plan

Audit differences, share player commands, exploration, feedback and UI decisions, then add paired tests and run campaign, network, graphical and stock checks.

## Verify Steps

1. Run cargo test --offline before and after, including authored campaign replay checks and loopback networking.
2. Run cargo check --offline --features graphical --bin openburseg and cargo test --offline --features graphical --bin openburseg.
3. Run stock ornithopter visibility test against extracted assets and git diff --check.

## Verification

Pending.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T04:38:42.454Z — VERIFY — ok

By: CODER

Note: Offline workspace 868 passed, graphical 87 passed and build checked, two stock flight checks and the first campaign mission passed. Clean whitespace.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T04:38:42.130Z, excerpt_hash=sha256:ad5478e7a47ed564347e3dd4db78f962441d0e8da39197179030063dd93b4381

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300425-4H5AFB/blueprint/resolved-snapshot.json
- old_digest: 967988e494af6ae331cfb378e4dc281cd5f6a2c537150708d86446c366de1261
- current_digest: 967988e494af6ae331cfb378e4dc281cd5f6a2c537150708d86446c366de1261
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300425-4H5AFB

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612300425-4H5AFB
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-30T04:38:55.415Z — VERIFY — ok

By: CODER

Note: Shared campaign input, orders, production, feedback and sight with network players and verified stock flight and launch behavior.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T04:38:42.518Z, excerpt_hash=sha256:ad5478e7a47ed564347e3dd4db78f962441d0e8da39197179030063dd93b4381

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300425-4H5AFB/blueprint/resolved-snapshot.json
- old_digest: 967988e494af6ae331cfb378e4dc281cd5f6a2c537150708d86446c366de1261
- current_digest: 967988e494af6ae331cfb378e4dc281cd5f6a2c537150708d86446c366de1261
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300425-4H5AFB

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300425-4H5AFB --result verified-202612300425-4H5AFB --commit a5555d0f5112d255440d1ff2637834805babc8bf
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped implementation commit.

## Findings

Both modes already advance MissionSimulation, classify clicks, commit orders and use mission music scheduling. Shared classic and modern selection, placement, production, palace, special actions, feedback and exploration. Retained campaign building suppression after an intermediate compile error. Network-only boundaries include authenticated orders and rollback, independent market queues, seat fog and event audiences, setup, elimination, AI ownership, pause and private audio clocks. A hidden yard remains ineligible even directly beneath a zero-sight aircraft. Scouting enables autonomous launches. No live display or speaker playthrough.

Command: cargo test --offline
Result: pass
Evidence: 867 before and 868 after, no failures, including offline_lan_real_websockets and replay tests.
Scope: Workspace, campaign, seat input and loopback.

Command: cargo check --offline --features graphical --bin openburseg
Result: pass
Evidence: Finished dev profile.
Scope: Graphical binary.

Command: cargo test --offline --features graphical --bin openburseg
Result: pass
Evidence: 87 passed, 63 ignored by default.
Scope: Graphical host and client.

Command: cargo test --offline --lib stock_ornithopter -- --ignored
Result: pass
Evidence: 2 passed.
Scope: Hidden overflight, scouted target, live missile and launch exploration with extracted assets.

Command: cargo test --offline --lib native_gameplay_chain_atreides_first_mission_return -- --ignored
Result: pass
Evidence: 1 passed.
Scope: First Atreides mission construction and harvester return.

Command: git diff --check
Result: pass
Evidence: No whitespace errors.
Scope: All modified files.
