---
id: "202612291103-9PX1NY"
title: "Refactoring 07 stage 04 bind controller sight and credit floor policy"
result_summary: "share live sight, controller relations and credit limit decisions"
status: "DONE"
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
  updated_at: "2026-12-29T11:04:00.570Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-29T11:21:37.307Z"
  updated_by: "CODER"
  note: "Stage 04 passed 862 workspace tests, 74 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-29T11:21:39.089Z"
  updated_by: "EVALUATOR"
  note: "Stage 04 passed 862 workspace tests, 74 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
  evaluated_sha: "6d5285b1e5ae4c1b37dceed110285a0c7071e4f0"
  blueprint_digest: "5d3d56e87fb25de6cfcde9fe9ca048ff6d76cddce6f96193ded50d4a48d36917"
  evidence_refs:
    - ".agentplane/tasks/202612291103-9PX1NY/README.md"
    - ".agentplane/tasks/202612291103-9PX1NY/quality/20261229-112139089-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612291103-9PX1NY/quality/20261229-112139089-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612291103-9PX1NY/quality/20261229-112139089-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612291103-9PX1NY/blueprint/resolved-snapshot.json"
  findings:
    - "Refinery deposits retain the HOUSE floor as tested by refinery_uses_retained_floor_until_the_next_house_visit. Transfer uses defense orientation. Campaign history and seat sight stay separate. Schedule, controller and budgets remain independently bound."
commit:
  hash: "6d5285b1e5ae4c1b37dceed110285a0c7071e4f0"
  message: "🔧 9PX1NY code: share live sight, controller relations and credit limit decisions"
comments:
  -
    author: "CODER"
    body: "Start: Centralize observer queries and credit floor ownership without moving deposit or HOUSE updates. Preserve controller, acquisition, script budget and scheduler policy."
  -
    author: "CODER"
    body: "Verified: Stage 04 passed 862 workspace tests, 74 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
events:
  -
    type: "status"
    at: "2026-12-29T11:04:00.930Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Centralize observer queries and credit floor ownership without moving deposit or HOUSE updates. Preserve controller, acquisition, script budget and scheduler policy."
  -
    type: "verify"
    at: "2026-12-29T11:21:37.307Z"
    author: "CODER"
    state: "ok"
    note: "Stage 04 passed 862 workspace tests, 74 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
  -
    type: "status"
    at: "2026-12-29T11:21:39.873Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Stage 04 passed 862 workspace tests, 74 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
doc_version: 3
doc_updated_at: "2026-12-29T11:21:39.873Z"
doc_updated_by: "CODER"
description: "Centralize observer queries and credit floor ownership without moving deposit or HOUSE updates. Preserve controller, acquisition, script budget and scheduler policy."
sections:
  Summary: |-
    Refactoring 07 stage 04 bind controller sight and credit floor policy

    Centralize observer queries and credit floor ownership without moving deposit or HOUSE updates. Preserve controller, acquisition, script budget and scheduler policy.
  Scope: |-
    - In scope: Centralize observer queries and credit floor ownership without moving deposit or HOUSE updates. Preserve controller, acquisition, script budget and scheduler policy.
    - Out of scope: unrelated refactors not required for "Refactoring 07 stage 04 bind controller sight and credit floor policy".
  Plan: "Centralize observer queries and credit floor ownership without moving deposit or HOUSE updates. Preserve controller, acquisition, script budget and scheduler policy. Follow stage 04 in docs/specs/refactoring-07.md and preserve both pinned contracts."
  Verify Steps: "Run the per-stage gate in docs/specs/refactoring-07.md and its stage 04 exit cases. Require zero differences in native and Chromium campaign traces, pinned authority and replica observations and review performance for hot paths."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-29T11:21:37.307Z — VERIFY — ok

    By: CODER

    Note: Stage 04 passed 862 workspace tests, 74 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T11:21:36.854Z, excerpt_hash=sha256:d4b8b465ac91ee4ac044c4bdaf920685b9c9471837fa2da0e387f0de1a06b7d5

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291103-9PX1NY/blueprint/resolved-snapshot.json
    - old_digest: 5d3d56e87fb25de6cfcde9fe9ca048ff6d76cddce6f96193ded50d4a48d36917
    - current_digest: 5d3d56e87fb25de6cfcde9fe9ca048ff6d76cddce6f96193ded50d4a48d36917
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291103-9PX1NY

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612291103-9PX1NY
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
  Findings: "Command: docs/specs/refactoring-07.md per-stage gate and tools/campaign_parity/README.md against 624b6e8 and d899a38. Result: pass. Evidence: Stage 04 passed 862 workspace tests, 74 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations. 30450 visits 3210 polls. Alternating reference and candidate mean/p95/peak microseconds and misses at 16 then 20 ms: mean_us=775.27 p95_us=873 max_us=903 missed=0 mean_us=769.40 p95_us=866 max_us=4780 missed=0 mean_us=859.63 p95_us=891 max_us=1004 missed=0 mean_us=837.34 p95_us=881 max_us=961 missed=0 mean_us=836.03 p95_us=899 max_us=971 missed=0 mean_us=836.14 p95_us=896 max_us=1065 missed=0 mean_us=758.87 p95_us=795 max_us=892 missed=0 mean_us=845.14 p95_us=887 max_us=989 missed=0 mean_us=843.36 p95_us=882 max_us=1000 missed=0 mean_us=827.01 p95_us=884 max_us=1009 missed=0 mean_us=790.64 p95_us=863 max_us=988 missed=0 mean_us=820.10 p95_us=883 max_us=1158 missed=0 . Scope: Refinery deposits retain the HOUSE floor as tested by refinery_uses_retained_floor_until_the_next_house_visit. Transfer uses defense orientation. Campaign history and seat sight stay separate. Schedule, controller and budgets remain independently bound."
id_source: "generated"
---
## Summary

Refactoring 07 stage 04 bind controller sight and credit floor policy

Centralize observer queries and credit floor ownership without moving deposit or HOUSE updates. Preserve controller, acquisition, script budget and scheduler policy.

## Scope

- In scope: Centralize observer queries and credit floor ownership without moving deposit or HOUSE updates. Preserve controller, acquisition, script budget and scheduler policy.
- Out of scope: unrelated refactors not required for "Refactoring 07 stage 04 bind controller sight and credit floor policy".

## Plan

Centralize observer queries and credit floor ownership without moving deposit or HOUSE updates. Preserve controller, acquisition, script budget and scheduler policy. Follow stage 04 in docs/specs/refactoring-07.md and preserve both pinned contracts.

## Verify Steps

Run the per-stage gate in docs/specs/refactoring-07.md and its stage 04 exit cases. Require zero differences in native and Chromium campaign traces, pinned authority and replica observations and review performance for hot paths.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-29T11:21:37.307Z — VERIFY — ok

By: CODER

Note: Stage 04 passed 862 workspace tests, 74 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T11:21:36.854Z, excerpt_hash=sha256:d4b8b465ac91ee4ac044c4bdaf920685b9c9471837fa2da0e387f0de1a06b7d5

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291103-9PX1NY/blueprint/resolved-snapshot.json
- old_digest: 5d3d56e87fb25de6cfcde9fe9ca048ff6d76cddce6f96193ded50d4a48d36917
- current_digest: 5d3d56e87fb25de6cfcde9fe9ca048ff6d76cddce6f96193ded50d4a48d36917
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291103-9PX1NY

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612291103-9PX1NY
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

Command: docs/specs/refactoring-07.md per-stage gate and tools/campaign_parity/README.md against 624b6e8 and d899a38. Result: pass. Evidence: Stage 04 passed 862 workspace tests, 74 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations. 30450 visits 3210 polls. Alternating reference and candidate mean/p95/peak microseconds and misses at 16 then 20 ms: mean_us=775.27 p95_us=873 max_us=903 missed=0 mean_us=769.40 p95_us=866 max_us=4780 missed=0 mean_us=859.63 p95_us=891 max_us=1004 missed=0 mean_us=837.34 p95_us=881 max_us=961 missed=0 mean_us=836.03 p95_us=899 max_us=971 missed=0 mean_us=836.14 p95_us=896 max_us=1065 missed=0 mean_us=758.87 p95_us=795 max_us=892 missed=0 mean_us=845.14 p95_us=887 max_us=989 missed=0 mean_us=843.36 p95_us=882 max_us=1000 missed=0 mean_us=827.01 p95_us=884 max_us=1009 missed=0 mean_us=790.64 p95_us=863 max_us=988 missed=0 mean_us=820.10 p95_us=883 max_us=1158 missed=0 . Scope: Refinery deposits retain the HOUSE floor as tested by refinery_uses_retained_floor_until_the_next_house_visit. Transfer uses defense orientation. Campaign history and seat sight stay separate. Schedule, controller and budgets remain independently bound.
