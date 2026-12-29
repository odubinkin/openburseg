---
id: "202612291348-17ATTP"
title: "Validate empty multiplayer join fields"
status: "DOING"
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
  updated_at: "2026-12-29T13:48:13.735Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-29T13:48:56.720Z"
  updated_by: "CODER"
  note: "Six input tests and graphical build passed. Empty targets focus the required field and skip guest launch."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-29T13:48:57.019Z"
  updated_by: "EVALUATOR"
  note: "Validated both join destinations"
  evaluated_sha: "3009b5a7711722de199e9a5863de83f898b083ab"
  blueprint_digest: "c7936a3584e6abe2a232bef6d33a90e590121262148b964458fc897dd77763ed"
  evidence_refs:
    - ".agentplane/tasks/202612291348-17ATTP/README.md"
    - ".agentplane/tasks/202612291348-17ATTP/quality/20261229-134857019-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612291348-17ATTP/quality/20261229-134857019-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612291348-17ATTP/quality/20261229-134857019-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612291348-17ATTP/blueprint/resolved-snapshot.json"
    - "cargo test --offline --features graphical --bin openburseg multiplayer_input"
  findings:
    - "Only populated targets start a guest connection."
commit: null
comments:
  -
    author: "CODER"
    body: "Start: guard the Join game action for both connection modes."
events:
  -
    type: "status"
    at: "2026-12-29T13:48:14.141Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: guard the Join game action for both connection modes."
  -
    type: "verify"
    at: "2026-12-29T13:48:56.720Z"
    author: "CODER"
    state: "ok"
    note: "Six input tests and graphical build passed. Empty targets focus the required field and skip guest launch."
doc_version: 3
doc_updated_at: "2026-12-29T13:48:56.772Z"
doc_updated_by: "CODER"
description: "Show a mode-specific prompt and focus the missing target before connecting."
sections:
  Summary: "Prevent empty joins from reaching the network."
  Scope: "Multiplayer menu and input tests only."
  Plan: "Validate selected target on Join, focus empty input with a specific prompt and test both modes."
  Verify Steps: "Run cargo test --offline --features graphical --bin openburseg multiplayer_input and cargo build --offline --features graphical and git diff --check."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-29T13:48:56.720Z — VERIFY — ok

    By: CODER

    Note: Six input tests and graphical build passed. Empty targets focus the required field and skip guest launch.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T13:48:56.449Z, excerpt_hash=sha256:40ed640e4290fb639305757a11b2a3afd5ad12777ab2de083becbb0feed414c0

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291348-17ATTP/blueprint/resolved-snapshot.json
    - old_digest: c7936a3584e6abe2a232bef6d33a90e590121262148b964458fc897dd77763ed
    - current_digest: c7936a3584e6abe2a232bef6d33a90e590121262148b964458fc897dd77763ed
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291348-17ATTP

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612291348-17ATTP
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the join validation commit."
  Findings: |-
    Command: cargo test --offline --features graphical --bin openburseg multiplayer_input
    Result: pass
    Evidence: 6 passed, including empty, whitespace and populated destinations.
    Scope: menu input and navigation.

    Command: cargo build --offline --features graphical && git diff --check
    Result: pass
    Evidence: client built and diff clean.
    Scope: graphical integration. Reviewed the launch guard and focus handling without opening a live game.
id_source: "generated"
---
## Summary

Prevent empty joins from reaching the network.

## Scope

Multiplayer menu and input tests only.

## Plan

Validate selected target on Join, focus empty input with a specific prompt and test both modes.

## Verify Steps

Run cargo test --offline --features graphical --bin openburseg multiplayer_input and cargo build --offline --features graphical and git diff --check.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-29T13:48:56.720Z — VERIFY — ok

By: CODER

Note: Six input tests and graphical build passed. Empty targets focus the required field and skip guest launch.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T13:48:56.449Z, excerpt_hash=sha256:40ed640e4290fb639305757a11b2a3afd5ad12777ab2de083becbb0feed414c0

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291348-17ATTP/blueprint/resolved-snapshot.json
- old_digest: c7936a3584e6abe2a232bef6d33a90e590121262148b964458fc897dd77763ed
- current_digest: c7936a3584e6abe2a232bef6d33a90e590121262148b964458fc897dd77763ed
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291348-17ATTP

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612291348-17ATTP
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the join validation commit.

## Findings

Command: cargo test --offline --features graphical --bin openburseg multiplayer_input
Result: pass
Evidence: 6 passed, including empty, whitespace and populated destinations.
Scope: menu input and navigation.

Command: cargo build --offline --features graphical && git diff --check
Result: pass
Evidence: client built and diff clean.
Scope: graphical integration. Reviewed the launch guard and focus handling without opening a live game.
