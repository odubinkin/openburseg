---
id: "202612290937-N16TVN"
title: "Refactoring 07 stage 01 resolve unit orders and group clicks"
result_summary: "share contextual order classification and match campaign repair bay orders"
status: "DONE"
priority: "med"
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
  updated_at: "2026-12-29T09:37:46.318Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-29T10:33:17.335Z"
  updated_by: "CODER"
  note: "Stage 01 passed 858 workspace tests, 72 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-29T10:33:20.055Z"
  updated_by: "EVALUATOR"
  note: "Stage 01 passed 858 workspace tests, 72 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
  evaluated_sha: "e12a9493a8283f176ac8f351cdcda1c7e362df23"
  blueprint_digest: "a3f897f3c847420661d1da82df8bb4ec1070a1d8e713cf9bfe1453ba73123b27"
  evidence_refs:
    - ".agentplane/tasks/202612290937-N16TVN/README.md"
    - ".agentplane/tasks/202612290937-N16TVN/quality/20261229-103320055-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612290937-N16TVN/quality/20261229-103320055-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612290937-N16TVN/quality/20261229-103320055-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612290937-N16TVN/blueprint/resolved-snapshot.json"
  findings:
    - "MouseGroup and contextual_command share classification. Both mixed permutations and both repair entrants tested. Approved divergence from d899a38 at tick 0 input 1, seed [7,7,7], Atreides unit 0 at (8,14) clicks own non-admitting repair bay (8,10) with own fire enabled. Seat previously selected the bay. It now keeps focus and submits OwnBuilding for AreaGuard as on 624b6e8. See non_admitted_infantry_clicks_friendly_repair_bay. First source check required a return description, fixed before full rerun."
commit:
  hash: "e12a9493a8283f176ac8f351cdcda1c7e362df23"
  message: "🔧 N16TVN code: share contextual order classification and match campaign repair bay orders"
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
  -
    author: "CODER"
    body: "Verified: Stage 01 passed 858 workspace tests, 72 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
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
  -
    type: "verify"
    at: "2026-12-29T10:33:17.335Z"
    author: "CODER"
    state: "ok"
    note: "Stage 01 passed 858 workspace tests, 72 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
  -
    type: "status"
    at: "2026-12-29T10:33:21.301Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Stage 01 passed 858 workspace tests, 72 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
doc_version: 3
doc_updated_at: "2026-12-29T10:33:21.302Z"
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

    ### 2026-12-29T10:33:17.335Z — VERIFY — ok

    By: CODER

    Note: Stage 01 passed 858 workspace tests, 72 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T10:33:16.837Z, excerpt_hash=sha256:d97eab71b4519c2d946868cf68480e215bcb8e0f9792bdc1207656eee0024bb6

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
  Findings: "Command: docs/specs/refactoring-07.md per-stage gate and tools/campaign_parity/README.md against 624b6e8 and d899a38. Result: pass. Evidence: Stage 01 passed 858 workspace tests, 72 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations. 30450 visits 3210 polls. Alternating reference and candidate mean/p95/peak microseconds and misses at 16 then 20 ms: mean_us=932.79 p95_us=1023 max_us=1150 missed=0 mean_us=789.80 p95_us=891 max_us=977 missed=0 mean_us=989.20 p95_us=1068 max_us=1607 missed=0 mean_us=1130.65 p95_us=1195 max_us=1389 missed=0 mean_us=1054.08 p95_us=1170 max_us=1323 missed=0 mean_us=1123.26 p95_us=1215 max_us=1394 missed=0 mean_us=1123.45 p95_us=1214 max_us=1642 missed=0 mean_us=1121.18 p95_us=1197 max_us=1290 missed=0 mean_us=991.04 p95_us=1056 max_us=1138 missed=0 mean_us=1086.52 p95_us=1230 max_us=3456 missed=0 mean_us=1098.76 p95_us=1190 max_us=1344 missed=0 mean_us=990.72 p95_us=1050 max_us=1272 missed=0 . Scope: MouseGroup and contextual_command share classification. Both mixed permutations and both repair entrants tested. Approved divergence from d899a38 at tick 0 input 1, seed [7,7,7], Atreides unit 0 at (8,14) clicks own non-admitting repair bay (8,10) with own fire enabled. Seat previously selected the bay. It now keeps focus and submits OwnBuilding for AreaGuard as on 624b6e8. See non_admitted_infantry_clicks_friendly_repair_bay. First source check required a return description, fixed before full rerun."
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

### 2026-12-29T10:33:17.335Z — VERIFY — ok

By: CODER

Note: Stage 01 passed 858 workspace tests, 72 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T10:33:16.837Z, excerpt_hash=sha256:d97eab71b4519c2d946868cf68480e215bcb8e0f9792bdc1207656eee0024bb6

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

Command: docs/specs/refactoring-07.md per-stage gate and tools/campaign_parity/README.md against 624b6e8 and d899a38. Result: pass. Evidence: Stage 01 passed 858 workspace tests, 72 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations. 30450 visits 3210 polls. Alternating reference and candidate mean/p95/peak microseconds and misses at 16 then 20 ms: mean_us=932.79 p95_us=1023 max_us=1150 missed=0 mean_us=789.80 p95_us=891 max_us=977 missed=0 mean_us=989.20 p95_us=1068 max_us=1607 missed=0 mean_us=1130.65 p95_us=1195 max_us=1389 missed=0 mean_us=1054.08 p95_us=1170 max_us=1323 missed=0 mean_us=1123.26 p95_us=1215 max_us=1394 missed=0 mean_us=1123.45 p95_us=1214 max_us=1642 missed=0 mean_us=1121.18 p95_us=1197 max_us=1290 missed=0 mean_us=991.04 p95_us=1056 max_us=1138 missed=0 mean_us=1086.52 p95_us=1230 max_us=3456 missed=0 mean_us=1098.76 p95_us=1190 max_us=1344 missed=0 mean_us=990.72 p95_us=1050 max_us=1272 missed=0 . Scope: MouseGroup and contextual_command share classification. Both mixed permutations and both repair entrants tested. Approved divergence from d899a38 at tick 0 input 1, seed [7,7,7], Atreides unit 0 at (8,14) clicks own non-admitting repair bay (8,10) with own fire enabled. Seat previously selected the bay. It now keeps focus and submits OwnBuilding for AreaGuard as on 624b6e8. See non_admitted_infantry_clicks_friendly_repair_bay. First source check required a return description, fixed before full rerun.
