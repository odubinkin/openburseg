---
id: "202612291033-ZQNJW2"
title: "Refactoring 07 stage 02 share facility card decisions"
result_summary: "resolve production cards and ready structures across campaign and seats"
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
  updated_at: "2026-12-29T10:33:37.341Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-29T10:51:25.105Z"
  updated_by: "CODER"
  note: "Stage 02 passed 859 workspace tests, 73 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-29T10:51:26.857Z"
  updated_by: "EVALUATOR"
  note: "Stage 02 passed 859 workspace tests, 73 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
  evaluated_sha: "78f73ad2becb15328f573e1bca70305eef8cbd8c"
  blueprint_digest: "c2c08c0af935a37f3ef6373de0487891f6ff0cfb66aa9d2f1e292af062ffa2e8"
  evidence_refs:
    - ".agentplane/tasks/202612291033-ZQNJW2/README.md"
    - ".agentplane/tasks/202612291033-ZQNJW2/quality/20261229-105126857-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612291033-ZQNJW2/quality/20261229-105126857-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612291033-ZQNJW2/quality/20261229-105126857-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612291033-ZQNJW2/blueprint/resolved-snapshot.json"
  findings:
    - "FacilityAction, ready_structure and Weapon::ability share panel and execution rules. All nine house and seat positions refuse a destroyed producer after preview. Fixed the test projection to use actual room settings. No scheduled hot loop changed."
commit:
  hash: "78f73ad2becb15328f573e1bca70305eef8cbd8c"
  message: "🔧 ZQNJW2 code: resolve production cards and ready structures across campaign and seats"
comments:
  -
    author: "CODER"
    body: "Start: Share signed card interpretation, products, repair and cancellation, upgrade, placement and palace targeting across campaign, projected panel and authoritative execution. Preserve repeat gates and caller owned feedback."
  -
    author: "CODER"
    body: "Verified: Stage 02 passed 859 workspace tests, 73 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
events:
  -
    type: "status"
    at: "2026-12-29T10:33:38.016Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Share signed card interpretation, products, repair and cancellation, upgrade, placement and palace targeting across campaign, projected panel and authoritative execution. Preserve repeat gates and caller owned feedback."
  -
    type: "verify"
    at: "2026-12-29T10:51:25.105Z"
    author: "CODER"
    state: "ok"
    note: "Stage 02 passed 859 workspace tests, 73 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
  -
    type: "status"
    at: "2026-12-29T10:51:27.771Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Stage 02 passed 859 workspace tests, 73 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations."
doc_version: 3
doc_updated_at: "2026-12-29T10:51:27.772Z"
doc_updated_by: "CODER"
description: "Share signed card interpretation, products, repair and cancellation, upgrade, placement and palace targeting across campaign, projected panel and authoritative execution. Preserve repeat gates and caller owned feedback."
sections:
  Summary: |-
    Refactoring 07 stage 02 share facility card decisions

    Share signed card interpretation, products, repair and cancellation, upgrade, placement and palace targeting across campaign, projected panel and authoritative execution. Preserve repeat gates and caller owned feedback.
  Scope: |-
    - In scope: Share signed card interpretation, products, repair and cancellation, upgrade, placement and palace targeting across campaign, projected panel and authoritative execution. Preserve repeat gates and caller owned feedback.
    - Out of scope: unrelated refactors not required for "Refactoring 07 stage 02 share facility card decisions".
  Plan: "Share signed card interpretation, products, repair and cancellation, upgrade, placement and palace targeting across campaign, projected panel and authoritative execution. Preserve repeat gates and caller owned feedback. Follow stage 02 in docs/specs/refactoring-07.md and preserve both pinned contracts."
  Verify Steps: "Run the per-stage gate in docs/specs/refactoring-07.md and its stage 02 exit cases. Require zero differences in native and Chromium campaign traces, pinned authority and replica observations and review performance for hot paths."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-29T10:51:25.105Z — VERIFY — ok

    By: CODER

    Note: Stage 02 passed 859 workspace tests, 73 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T10:51:24.677Z, excerpt_hash=sha256:b8f9a55a240bc53028eebf0d6be350ac67686fa89043f1470f1fcbe43d87a758

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291033-ZQNJW2/blueprint/resolved-snapshot.json
    - old_digest: c2c08c0af935a37f3ef6373de0487891f6ff0cfb66aa9d2f1e292af062ffa2e8
    - current_digest: c2c08c0af935a37f3ef6373de0487891f6ff0cfb66aa9d2f1e292af062ffa2e8
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291033-ZQNJW2

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612291033-ZQNJW2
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
  Findings: "Command: docs/specs/refactoring-07.md per-stage gate and tools/campaign_parity/README.md against 624b6e8 and d899a38. Result: pass. Evidence: Stage 02 passed 859 workspace tests, 73 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations. 30450 visits 3210 polls. Scope: FacilityAction, ready_structure and Weapon::ability share panel and execution rules. All nine house and seat positions refuse a destroyed producer after preview. Fixed the test projection to use actual room settings. No scheduled hot loop changed."
id_source: "generated"
---
## Summary

Refactoring 07 stage 02 share facility card decisions

Share signed card interpretation, products, repair and cancellation, upgrade, placement and palace targeting across campaign, projected panel and authoritative execution. Preserve repeat gates and caller owned feedback.

## Scope

- In scope: Share signed card interpretation, products, repair and cancellation, upgrade, placement and palace targeting across campaign, projected panel and authoritative execution. Preserve repeat gates and caller owned feedback.
- Out of scope: unrelated refactors not required for "Refactoring 07 stage 02 share facility card decisions".

## Plan

Share signed card interpretation, products, repair and cancellation, upgrade, placement and palace targeting across campaign, projected panel and authoritative execution. Preserve repeat gates and caller owned feedback. Follow stage 02 in docs/specs/refactoring-07.md and preserve both pinned contracts.

## Verify Steps

Run the per-stage gate in docs/specs/refactoring-07.md and its stage 02 exit cases. Require zero differences in native and Chromium campaign traces, pinned authority and replica observations and review performance for hot paths.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-29T10:51:25.105Z — VERIFY — ok

By: CODER

Note: Stage 02 passed 859 workspace tests, 73 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T10:51:24.677Z, excerpt_hash=sha256:b8f9a55a240bc53028eebf0d6be350ac67686fa89043f1470f1fcbe43d87a758

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291033-ZQNJW2/blueprint/resolved-snapshot.json
- old_digest: c2c08c0af935a37f3ef6373de0487891f6ff0cfb66aa9d2f1e292af062ffa2e8
- current_digest: c2c08c0af935a37f3ef6373de0487891f6ff0cfb66aa9d2f1e292af062ffa2e8
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291033-ZQNJW2

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612291033-ZQNJW2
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

Command: docs/specs/refactoring-07.md per-stage gate and tools/campaign_parity/README.md against 624b6e8 and d899a38. Result: pass. Evidence: Stage 02 passed 859 workspace tests, 73 seat tests including ignored, 1456 native comparisons, 336 Chromium ticks, wire vectors, 151 host states and 453 seat observations. 30450 visits 3210 polls. Scope: FacilityAction, ready_structure and Weapon::ability share panel and execution rules. All nine house and seat positions refuse a destroyed producer after preview. Fixed the test projection to use actual room settings. No scheduled hot loop changed.
