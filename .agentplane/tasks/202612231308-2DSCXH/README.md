---
id: "202612231308-2DSCXH"
title: "Show unloading harvesters and give starting yards full health in multiplayer"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 12
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "cargo test --offline"
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T13:08:13.496Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T13:13:08.931Z"
  updated_by: "CODER"
  note: "All 813 enabled tests passed with three additional local checks. No game assets or unrelated changes staged."
  attempts: 0
commit: null
comments:
  -
    author: "CODER"
    body: "Start: Restore multiplayer unloading visuals and full starting yard health."
events:
  -
    type: "status"
    at: "2026-12-23T13:08:14.205Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Restore multiplayer unloading visuals and full starting yard health."
  -
    type: "verify"
    at: "2026-12-23T13:13:08.931Z"
    author: "CODER"
    state: "ok"
    note: "All 813 enabled tests passed with three additional local checks. No game assets or unrelated changes staged."
doc_version: 3
doc_updated_at: "2026-12-23T13:13:26.740Z"
doc_updated_by: "CODER"
description: "Preserve refinery platform rendering on network seats and start multiplayer yards at full health. Keep solo gameplay intact and use synthetic tests."
sections:
  Summary: "Network refinery display and starting yard health."
  Scope: "Multiplayer projection, seat scene, starting yard initialization and synthetic regression tests only."
  Plan: "Expose the refinery platform pose without restoring map occupancy. Initialize network yards at full health. Test host and guest behavior with synthetic assets and run solo regressions."
  Verify Steps: "Run cargo test --offline for synthetic refinery, starting health and solo regressions. Run git diff --check on the task files."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T13:13:08.931Z — VERIFY — ok

    By: CODER

    Note: All 813 enabled tests passed with three additional local checks. No game assets or unrelated changes staged.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T13:13:08.650Z, excerpt_hash=sha256:089b596db38e3f4f27ad494d4a549a39e89e3c46c029d3c0d81b1fbf423c1c79

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231308-2DSCXH/blueprint/resolved-snapshot.json
    - old_digest: 904d257316b8d75409712ed79d64aff54d858326eb5667b8c05eec3edffc3a83
    - current_digest: 904d257316b8d75409712ed79d64aff54d858326eb5667b8c05eec3edffc3a83
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231308-2DSCXH

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612231308-2DSCXH
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped implementation commit."
  Findings: |-
    Command: cargo test --offline
    Result: pass
    Evidence: 813 passed, 54 ignored. Host and seat health, docked body rendering, visibility, snapshot reconstruction and exit all passed.
    Scope: multiplayer setup and projection, synthetic regression and solo suite.

    Command: cargo test --offline --lib -- --ignored local_platform_check native_campaign_harvest_victory_and_reload native_gameplay_chain_atreides_first_mission_return
    Result: pass
    Evidence: 3 passed. The temporary installed-asset platform check was removed after validation. Only synthetic tests are retained.
    Scope: local multiplayer rendering and solo campaign economy.

    Command: git diff --check -- src
    Result: pass
    Evidence: no whitespace errors.
    Scope: six changed source files. Pre-existing relay, lockfile and unrelated task edits excluded.

    Command: ap evaluator run 202612231308-2DSCXH
    Result: fail
    Evidence: unstaged_blocking=4. Existing relay and dependency work prevents recording the quality review. Implementation commit 2cc9e2f and successful verification are present.
    Scope: AgentPlane closeout only. Leave unrelated edits untouched.
id_source: "generated"
---
## Summary

Network refinery display and starting yard health.

## Scope

Multiplayer projection, seat scene, starting yard initialization and synthetic regression tests only.

## Plan

Expose the refinery platform pose without restoring map occupancy. Initialize network yards at full health. Test host and guest behavior with synthetic assets and run solo regressions.

## Verify Steps

Run cargo test --offline for synthetic refinery, starting health and solo regressions. Run git diff --check on the task files.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T13:13:08.931Z — VERIFY — ok

By: CODER

Note: All 813 enabled tests passed with three additional local checks. No game assets or unrelated changes staged.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T13:13:08.650Z, excerpt_hash=sha256:089b596db38e3f4f27ad494d4a549a39e89e3c46c029d3c0d81b1fbf423c1c79

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231308-2DSCXH/blueprint/resolved-snapshot.json
- old_digest: 904d257316b8d75409712ed79d64aff54d858326eb5667b8c05eec3edffc3a83
- current_digest: 904d257316b8d75409712ed79d64aff54d858326eb5667b8c05eec3edffc3a83
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231308-2DSCXH

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612231308-2DSCXH
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped implementation commit.

## Findings

Command: cargo test --offline
Result: pass
Evidence: 813 passed, 54 ignored. Host and seat health, docked body rendering, visibility, snapshot reconstruction and exit all passed.
Scope: multiplayer setup and projection, synthetic regression and solo suite.

Command: cargo test --offline --lib -- --ignored local_platform_check native_campaign_harvest_victory_and_reload native_gameplay_chain_atreides_first_mission_return
Result: pass
Evidence: 3 passed. The temporary installed-asset platform check was removed after validation. Only synthetic tests are retained.
Scope: local multiplayer rendering and solo campaign economy.

Command: git diff --check -- src
Result: pass
Evidence: no whitespace errors.
Scope: six changed source files. Pre-existing relay, lockfile and unrelated task edits excluded.

Command: ap evaluator run 202612231308-2DSCXH
Result: fail
Evidence: unstaged_blocking=4. Existing relay and dependency work prevents recording the quality review. Implementation commit 2cc9e2f and successful verification are present.
Scope: AgentPlane closeout only. Leave unrelated edits untouched.
