---
id: "202612291121-4EEPYB"
title: "Refactoring 07 stage 05 isolate battlefield space and feedback policy"
result_summary: "bind spatial exclusions and separate witness and target feedback"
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
  updated_at: "2026-12-29T11:21:53.832Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-29T11:37:13.157Z"
  updated_by: "CODER"
  note: "Stage 05 passed 863 workspace tests, 75 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-29T11:37:16.250Z"
  updated_by: "EVALUATOR"
  note: "Stage 05 passed 863 workspace tests, 75 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
  evaluated_sha: "dbf6f6ae378c1a4d5f3bdef46494a19e9c49d692"
  blueprint_digest: "338160a62c035dd72d1a7f7aae5065ce9abcc060ffc7d1c014f0420dce51801c"
  evidence_refs:
    - ".agentplane/tasks/202612291121-4EEPYB/README.md"
    - ".agentplane/tasks/202612291121-4EEPYB/quality/20261229-113716250-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612291121-4EEPYB/quality/20261229-113716250-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612291121-4EEPYB/quality/20261229-113716250-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612291121-4EEPYB/blueprint/resolved-snapshot.json"
  findings:
    - "Opposite cameras produce equal spawn, transport and simulation RNG. Witness membership uses the original footprint at emission. Off-map damage, Fremen sight and transient effects passed. User requested targeted checks until final integration."
commit:
  hash: "dbf6f6ae378c1a4d5f3bdef46494a19e9c49d692"
  message: "🔧 4EEPYB code: bind spatial exclusions and separate witness and target feedback"
comments:
  -
    author: "CODER"
    body: "Start: Separate spawn, impact and palace spatial decisions from simulation loops and route owner, witness and campaign effects without changing RNG or disclosure."
  -
    author: "CODER"
    body: "Verified: Stage 05 passed 863 workspace tests, 75 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
events:
  -
    type: "status"
    at: "2026-12-29T11:21:54.400Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Separate spawn, impact and palace spatial decisions from simulation loops and route owner, witness and campaign effects without changing RNG or disclosure."
  -
    type: "verify"
    at: "2026-12-29T11:37:13.157Z"
    author: "CODER"
    state: "ok"
    note: "Stage 05 passed 863 workspace tests, 75 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
  -
    type: "status"
    at: "2026-12-29T11:37:17.787Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Stage 05 passed 863 workspace tests, 75 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
doc_version: 3
doc_updated_at: "2026-12-29T11:37:17.789Z"
doc_updated_by: "CODER"
description: "Separate spawn, impact and palace spatial decisions from simulation loops and route owner, witness and campaign effects without changing RNG or disclosure."
sections:
  Summary: |-
    Refactoring 07 stage 05 isolate battlefield space and feedback policy

    Separate spawn, impact and palace spatial decisions from simulation loops and route owner, witness and campaign effects without changing RNG or disclosure.
  Scope: |-
    - In scope: Separate spawn, impact and palace spatial decisions from simulation loops and route owner, witness and campaign effects without changing RNG or disclosure.
    - Out of scope: unrelated refactors not required for "Refactoring 07 stage 05 isolate battlefield space and feedback policy".
  Plan: "Separate spawn, impact and palace spatial decisions from simulation loops and route owner, witness and campaign effects without changing RNG or disclosure. Follow stage 05 in docs/specs/refactoring-07.md and preserve both pinned contracts."
  Verify Steps: "Run the per-stage gate in docs/specs/refactoring-07.md and its stage 05 exit cases. Require zero differences in native and Chromium campaign traces, pinned authority and replica observations and review performance for hot paths."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-29T11:37:13.157Z — VERIFY — ok

    By: CODER

    Note: Stage 05 passed 863 workspace tests, 75 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T11:37:12.463Z, excerpt_hash=sha256:92ea63aa0da95b84e960ab862f26226faf10498cd75da7bb24ffc7c81a7dcab1

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291121-4EEPYB/blueprint/resolved-snapshot.json
    - old_digest: 338160a62c035dd72d1a7f7aae5065ce9abcc060ffc7d1c014f0420dce51801c
    - current_digest: 338160a62c035dd72d1a7f7aae5065ce9abcc060ffc7d1c014f0420dce51801c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291121-4EEPYB

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612291121-4EEPYB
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
  Findings: "Command: docs/specs/refactoring-07.md per-stage gate and tools/campaign_parity/README.md against 624b6e8 and d899a38. Result: pass. Evidence: Stage 05 passed 863 workspace tests, 75 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations. 30450 visits 3210 polls. Per user revision, already launched release measurements are supplemental and full qualification is required at stage 08.. Scope: Opposite cameras produce equal spawn, transport and simulation RNG. Witness membership uses the original footprint at emission. Off-map damage, Fremen sight and transient effects passed. User requested targeted checks until final integration."
id_source: "generated"
---
## Summary

Refactoring 07 stage 05 isolate battlefield space and feedback policy

Separate spawn, impact and palace spatial decisions from simulation loops and route owner, witness and campaign effects without changing RNG or disclosure.

## Scope

- In scope: Separate spawn, impact and palace spatial decisions from simulation loops and route owner, witness and campaign effects without changing RNG or disclosure.
- Out of scope: unrelated refactors not required for "Refactoring 07 stage 05 isolate battlefield space and feedback policy".

## Plan

Separate spawn, impact and palace spatial decisions from simulation loops and route owner, witness and campaign effects without changing RNG or disclosure. Follow stage 05 in docs/specs/refactoring-07.md and preserve both pinned contracts.

## Verify Steps

Run the per-stage gate in docs/specs/refactoring-07.md and its stage 05 exit cases. Require zero differences in native and Chromium campaign traces, pinned authority and replica observations and review performance for hot paths.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-29T11:37:13.157Z — VERIFY — ok

By: CODER

Note: Stage 05 passed 863 workspace tests, 75 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T11:37:12.463Z, excerpt_hash=sha256:92ea63aa0da95b84e960ab862f26226faf10498cd75da7bb24ffc7c81a7dcab1

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291121-4EEPYB/blueprint/resolved-snapshot.json
- old_digest: 338160a62c035dd72d1a7f7aae5065ce9abcc060ffc7d1c014f0420dce51801c
- current_digest: 338160a62c035dd72d1a7f7aae5065ce9abcc060ffc7d1c014f0420dce51801c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291121-4EEPYB

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612291121-4EEPYB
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

Command: docs/specs/refactoring-07.md per-stage gate and tools/campaign_parity/README.md against 624b6e8 and d899a38. Result: pass. Evidence: Stage 05 passed 863 workspace tests, 75 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations. 30450 visits 3210 polls. Per user revision, already launched release measurements are supplemental and full qualification is required at stage 08.. Scope: Opposite cameras produce equal spawn, transport and simulation RNG. Witness membership uses the original footprint at emission. Off-map damage, Fremen sight and transient effects passed. User requested targeted checks until final integration.
