---
id: "202612290937-N16TVN"
title: "Refactoring 07 stage 01 resolve unit orders and group clicks"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-29T09:37:46.318Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "needs_rework"
  updated_at: "2026-12-29T09:41:06.817Z"
  updated_by: "CODER"
  note: "Baseline mismatch reproduced on pinned campaign and seat paths before production edits. Stage 01 cannot pass until the compatibility decision."
  attempts: 1
commit: null
comments:
  -
    author: "CODER"
    body: "Start: Separate contextual classification from effects and share friendly structure decisions across campaign, seat and host. Exercise mixed selection order and stale contacts."
  -
    author: "CODER"
    body: "Blocked: Pinned repair bay click behavior differs for non-admitted infantry. Awaiting explicit decision under refactoring-07 failure handling."
  -
    author: "CODER"
    body: "Start: User approved matching main for the repair bay click, without requiring protocol compatibility. Preserve other comparisons."
events:
  -
    type: "status"
    at: "2026-12-29T09:37:47.025Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Separate contextual classification from effects and share friendly structure decisions across campaign, seat and host. Exercise mixed selection order and stale contacts."
  -
    type: "verify"
    at: "2026-12-29T09:41:06.817Z"
    author: "CODER"
    state: "needs_rework"
    note: "Baseline mismatch reproduced on pinned campaign and seat paths before production edits. Stage 01 cannot pass until the compatibility decision."
  -
    type: "status"
    at: "2026-12-29T09:41:08.084Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Pinned repair bay click behavior differs for non-admitted infantry. Awaiting explicit decision under refactoring-07 failure handling."
  -
    type: "status"
    at: "2026-12-29T09:42:13.758Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: User approved matching main for the repair bay click, without requiring protocol compatibility. Preserve other comparisons."
doc_version: 3
doc_updated_at: "2026-12-29T09:42:13.758Z"
doc_updated_by: "CODER"
description: "Separate contextual classification from effects and share friendly structure decisions across campaign, seat and host. Exercise mixed selection order and stale contacts."
sections:
  Summary: |-
    Refactoring 07 stage 01 resolve unit orders and group clicks

    Separate contextual classification from effects and share friendly structure decisions across campaign, seat and host. Exercise mixed selection order and stale contacts.
  Scope: |-
    - In scope: Separate contextual classification from effects and share friendly structure decisions across campaign, seat and host. Exercise mixed selection order and stale contacts.
    - Out of scope: unrelated refactors not required for "Refactoring 07 stage 01 resolve unit orders and group clicks".
  Plan: "Separate contextual classification from effects and share friendly structure decisions across campaign, seat and host. Exercise mixed selection order and stale contacts. Follow stage 01 in docs/specs/refactoring-07.md and preserve both pinned contracts."
  Verify Steps: "Run the per-stage gate in docs/specs/refactoring-07.md and its stage 01 exit cases. Require zero differences in native and Chromium campaign traces, pinned authority and replica observations and review performance for hot paths."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-29T09:41:06.817Z — VERIFY — needs_rework

    By: CODER

    Note: Baseline mismatch reproduced on pinned campaign and seat paths before production edits. Stage 01 cannot pass until the compatibility decision.
    Attempts: 1

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T09:41:05.470Z, excerpt_hash=sha256:d97eab71b4519c2d946868cf68480e215bcb8e0f9792bdc1207656eee0024bb6

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290937-N16TVN/blueprint/resolved-snapshot.json
    - old_digest: a3f897f3c847420661d1da82df8bb4ec1070a1d8e713cf9bfe1453ba73123b27
    - current_digest: a3f897f3c847420661d1da82df8bb4ec1070a1d8e713cf9bfe1453ba73123b27
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612290937-N16TVN

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612290937-N16TVN
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: "Command: cargo test --locked -p openburseg --lib non_admitted_infantry_clicks_friendly_repair_bay -- --nocapture. Result: fail before implementation, repeated on pinned d899a386ed3d17a2146aa85b35b98a3da4f7bf1a and candidate f334b4581ba7d53000c6e914c412d564ffa3446f with the same test appended. Independent campaign click on 624b6e8c4bd61e074b9f931b92686a12610956e1 confirmed AreaGuard. Evidence: host seed [7,7,7], seat 0 Atreides, tick 0 before FIELD, input 1 after selecting infantry UnitId(0) kind 2 at (8,14). Click friendly repair bay BuildingId(0) kind 13 at (8,10), allowed cargo mask 1 << 9. With attack_own_base=true campaign keeps unit focus, changes Guard to AreaGuard and targets the bay. Seat selects building without an intent. With false both route to building selection. Scope: MouseGroup::order versus SeatScene::click_with_policy and issue_unit. No gameplay edits. No existing time, perspective, scenario or delivery exception covers this difference."
id_source: "generated"
---
## Summary

Refactoring 07 stage 01 resolve unit orders and group clicks

Separate contextual classification from effects and share friendly structure decisions across campaign, seat and host. Exercise mixed selection order and stale contacts.

## Scope

- In scope: Separate contextual classification from effects and share friendly structure decisions across campaign, seat and host. Exercise mixed selection order and stale contacts.
- Out of scope: unrelated refactors not required for "Refactoring 07 stage 01 resolve unit orders and group clicks".

## Plan

Separate contextual classification from effects and share friendly structure decisions across campaign, seat and host. Exercise mixed selection order and stale contacts. Follow stage 01 in docs/specs/refactoring-07.md and preserve both pinned contracts.

## Verify Steps

Run the per-stage gate in docs/specs/refactoring-07.md and its stage 01 exit cases. Require zero differences in native and Chromium campaign traces, pinned authority and replica observations and review performance for hot paths.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-29T09:41:06.817Z — VERIFY — needs_rework

By: CODER

Note: Baseline mismatch reproduced on pinned campaign and seat paths before production edits. Stage 01 cannot pass until the compatibility decision.
Attempts: 1

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T09:41:05.470Z, excerpt_hash=sha256:d97eab71b4519c2d946868cf68480e215bcb8e0f9792bdc1207656eee0024bb6

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290937-N16TVN/blueprint/resolved-snapshot.json
- old_digest: a3f897f3c847420661d1da82df8bb4ec1070a1d8e713cf9bfe1453ba73123b27
- current_digest: a3f897f3c847420661d1da82df8bb4ec1070a1d8e713cf9bfe1453ba73123b27
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612290937-N16TVN

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612290937-N16TVN
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Command: cargo test --locked -p openburseg --lib non_admitted_infantry_clicks_friendly_repair_bay -- --nocapture. Result: fail before implementation, repeated on pinned d899a386ed3d17a2146aa85b35b98a3da4f7bf1a and candidate f334b4581ba7d53000c6e914c412d564ffa3446f with the same test appended. Independent campaign click on 624b6e8c4bd61e074b9f931b92686a12610956e1 confirmed AreaGuard. Evidence: host seed [7,7,7], seat 0 Atreides, tick 0 before FIELD, input 1 after selecting infantry UnitId(0) kind 2 at (8,14). Click friendly repair bay BuildingId(0) kind 13 at (8,10), allowed cargo mask 1 << 9. With attack_own_base=true campaign keeps unit focus, changes Guard to AreaGuard and targets the bay. Seat selects building without an intent. With false both route to building selection. Scope: MouseGroup::order versus SeatScene::click_with_policy and issue_unit. No gameplay edits. No existing time, perspective, scenario or delivery exception covers this difference.
