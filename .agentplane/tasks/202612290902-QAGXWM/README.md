---
id: "202612290902-QAGXWM"
title: "Refactoring 07 stage 00 independent campaign and seat baselines"
result_summary: "Established independent campaign and seat baselines."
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
  updated_at: "2026-12-29T09:02:17.272Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-29T09:37:07.296Z"
  updated_by: "CODER"
  note: "Stage 00 passed 1456 native comparisons, 336 Chromium ticks, order vectors, 453 seat observations, 12 release runs and two accelerated tests."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-29T09:37:19.466Z"
  updated_by: "EVALUATOR"
  note: "Pinned reference and candidate matched across native, Chromium, authority and replica comparisons with both speeds under budget."
  evaluated_sha: "60ea7ddd279647be83ad7b0f4d67f7924164e4fe"
  blueprint_digest: "9de26881e2509a7e9d52354b478276d5d41665a152b502a464ee475005eec1b8"
  evidence_refs:
    - ".agentplane/tasks/202612290902-QAGXWM/README.md"
    - ".agentplane/tasks/202612290902-QAGXWM/quality/20261229-093719466-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612290902-QAGXWM/quality/20261229-093719466-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612290902-QAGXWM/quality/20261229-093719466-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612290902-QAGXWM/blueprint/resolved-snapshot.json"
  findings:
    - "No runtime changes. All four injected differences detected. Authored roster identity is fixed for this fixture."
commit:
  hash: "60ea7ddd279647be83ad7b0f4d67f7924164e4fe"
  message: "🧪 QAGXWM code: compare pinned campaign and replicated seat traces and measure both speeds"
comments:
  -
    author: "CODER"
    body: "Start: Reproduce fixed campaign references and compare authored authority streams and performance offline."
  -
    author: "CODER"
    body: "Verified: Pinned references and candidate matched across native, Chromium, authority and replica comparisons at both speeds."
events:
  -
    type: "status"
    at: "2026-12-29T09:02:17.737Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Reproduce fixed campaign references and compare authored authority streams and performance offline."
  -
    type: "verify"
    at: "2026-12-29T09:37:07.296Z"
    author: "CODER"
    state: "ok"
    note: "Stage 00 passed 1456 native comparisons, 336 Chromium ticks, order vectors, 453 seat observations, 12 release runs and two accelerated tests."
  -
    type: "status"
    at: "2026-12-29T09:37:25.341Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Pinned references and candidate matched across native, Chromium, authority and replica comparisons at both speeds."
doc_version: 3
doc_updated_at: "2026-12-29T09:37:25.343Z"
doc_updated_by: "CODER"
description: "Establish pinned offline comparisons, negative controls and alternating load profiles per docs/specs/refactoring-07.md stage 00."
sections:
  Summary: |-
    Refactoring 07 stage 00 independent campaign and seat baselines

    Establish pinned offline comparisons, negative controls and alternating load profiles per docs/specs/refactoring-07.md stage 00.
  Scope: |-
    - In scope: Establish pinned offline comparisons, negative controls and alternating load profiles per docs/specs/refactoring-07.md stage 00.
    - Out of scope: unrelated refactors not required for "Refactoring 07 stage 00 independent campaign and seat baselines".
  Plan: "Reproduce campaign pins, add seat and speed probes in disposable builds, run the stage 00 gate and document results before changing gameplay."
  Verify Steps: "Run the entire per-stage gate in docs/specs/refactoring-07.md including accelerated profiles. Require nonempty tests, exact native and Chromium campaign parity, independent host and replica traces, four detected negative controls and six alternating release measurements per speed against d899a38."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-29T09:37:07.296Z — VERIFY — ok

    By: CODER

    Note: Stage 00 passed 1456 native comparisons, 336 Chromium ticks, order vectors, 453 seat observations, 12 release runs and two accelerated tests.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T09:37:06.857Z, excerpt_hash=sha256:5f6fac90f7c780944398293432759ff7f1bca72600bc107be845903949cabcc1

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290902-QAGXWM/blueprint/resolved-snapshot.json
    - old_digest: 9de26881e2509a7e9d52354b478276d5d41665a152b502a464ee475005eec1b8
    - current_digest: 9de26881e2509a7e9d52354b478276d5d41665a152b502a464ee475005eec1b8
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612290902-QAGXWM

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612290902-QAGXWM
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
  Findings: "Command: docs/specs/refactoring-07.md per-stage gate and tools/campaign_parity/README.md with seats.py --repeat. Result: pass. Evidence: main 624b6e8, network d899a38, tip d70b632. Pinned runner via disposable snapshot override and candidate both matched main. 30450 visits, 3210 polls, 151 authority states, 9 receipts, all four controls detected. Replay 8, network 68/71, workspace 857, graphical and provenance passed. Scope: offline test tools only. Load mean/p95/peak microseconds alternating pinned and working at 16 ms 1421/1782/3090 1295/1635/1957 1220/1500/1987 1196/1450/2500 1062/1234/1529 1010/1131/1439 and 20 ms 1022/1194/1833 1030/1227/1748 1227/1508/1996 1184/1441/1860 1078/1218/1455 1174/1362/1901. All 660 per seat, zero rejects or misses. Hook required code scope, corrected after doctor."
id_source: "generated"
---
## Summary

Refactoring 07 stage 00 independent campaign and seat baselines

Establish pinned offline comparisons, negative controls and alternating load profiles per docs/specs/refactoring-07.md stage 00.

## Scope

- In scope: Establish pinned offline comparisons, negative controls and alternating load profiles per docs/specs/refactoring-07.md stage 00.
- Out of scope: unrelated refactors not required for "Refactoring 07 stage 00 independent campaign and seat baselines".

## Plan

Reproduce campaign pins, add seat and speed probes in disposable builds, run the stage 00 gate and document results before changing gameplay.

## Verify Steps

Run the entire per-stage gate in docs/specs/refactoring-07.md including accelerated profiles. Require nonempty tests, exact native and Chromium campaign parity, independent host and replica traces, four detected negative controls and six alternating release measurements per speed against d899a38.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-29T09:37:07.296Z — VERIFY — ok

By: CODER

Note: Stage 00 passed 1456 native comparisons, 336 Chromium ticks, order vectors, 453 seat observations, 12 release runs and two accelerated tests.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T09:37:06.857Z, excerpt_hash=sha256:5f6fac90f7c780944398293432759ff7f1bca72600bc107be845903949cabcc1

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290902-QAGXWM/blueprint/resolved-snapshot.json
- old_digest: 9de26881e2509a7e9d52354b478276d5d41665a152b502a464ee475005eec1b8
- current_digest: 9de26881e2509a7e9d52354b478276d5d41665a152b502a464ee475005eec1b8
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612290902-QAGXWM

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612290902-QAGXWM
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

Command: docs/specs/refactoring-07.md per-stage gate and tools/campaign_parity/README.md with seats.py --repeat. Result: pass. Evidence: main 624b6e8, network d899a38, tip d70b632. Pinned runner via disposable snapshot override and candidate both matched main. 30450 visits, 3210 polls, 151 authority states, 9 receipts, all four controls detected. Replay 8, network 68/71, workspace 857, graphical and provenance passed. Scope: offline test tools only. Load mean/p95/peak microseconds alternating pinned and working at 16 ms 1421/1782/3090 1295/1635/1957 1220/1500/1987 1196/1450/2500 1062/1234/1529 1010/1131/1439 and 20 ms 1022/1194/1833 1030/1227/1748 1227/1508/1996 1184/1441/1860 1078/1218/1455 1174/1362/1901. All 660 per seat, zero rejects or misses. Hook required code scope, corrected after doctor.
