---
id: "202612160839-VCS9QH"
title: "Freeze the one-byte random range contract"
result_summary: "Pinned the one-byte wrapping range mapping before changing random searches."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on:
  - "202612160839-7293RT"
tags:
  - "code"
  - "refactoring-02"
verify:
  - "Exhaust all 16777216 inputs and verify one draw per call including singleton and full-span behavior. Require identical old-stream logical replay."
  - "python3 tools/test_coverage.py full --offline"
  - "python3 tools/test_coverage.py public --offline --browser"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T09:35:16.843Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T10:42:10.465Z"
  updated_by: "CODER"
  note: "Exhaustive 16,777,216 input comparison, degenerate and wrapping range draw accounting, native replay and Starport checks passed. Source checker, workspace, graphical host, ignored extractor, public browser and full local suite passed with 702 library and 81 host tests. The legacy generator and native checkpoints are unchanged."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T10:42:10.964Z"
  updated_by: "EVALUATOR"
  note: "Frozen wrapping byte ranges retain every old result and draw count."
  evaluated_sha: "511073f9e9a08c4bbe3da04edbfef28f96251bf0"
  blueprint_digest: "0e5573895378e7695f9b2eae8c74a54f61d613244aca70f66a5396eba3e25b6a"
  evidence_refs:
    - ".agentplane/tasks/202612160839-VCS9QH/README.md"
    - ".agentplane/tasks/202612160839-VCS9QH/quality/20261216-104210964-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160839-VCS9QH/quality/20261216-104210964-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160839-VCS9QH/quality/20261216-104210964-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160839-VCS9QH/blueprint/resolved-snapshot.json"
    - "511073f9e9a0; exhaustive and draw-accounting tests; native replay; full suite and browser smoke"
  findings:
    - "The independent exhaustive proof covers all byte and bound combinations. Production still samples one byte per range. No generator or search behavior changed in this revision."
commit:
  hash: "511073f9e9a08c4bbe3da04edbfef28f96251bf0"
  message: "🧩 VCS9QH code: pin the one-byte wrapping range contract"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: Exhaustive range results, single-byte draws, native replay and complete suites passed."
events:
  -
    type: "status"
    at: "2026-12-16T10:35:09.141Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T10:42:10.465Z"
    author: "CODER"
    state: "ok"
    note: "Exhaustive 16,777,216 input comparison, degenerate and wrapping range draw accounting, native replay and Starport checks passed. Source checker, workspace, graphical host, ignored extractor, public browser and full local suite passed with 702 library and 81 host tests. The legacy generator and native checkpoints are unchanged."
  -
    type: "status"
    at: "2026-12-16T10:42:13.798Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Exhaustive range results, single-byte draws, native replay and complete suites passed."
doc_version: 3
doc_updated_at: "2026-12-16T10:42:13.799Z"
doc_updated_by: "CODER"
description: "Compare the production mapping against the pre-change mask algorithm for every byte and bound combination, with complete draw accounting and no change to the legacy stream."
sections:
  Summary: |-
    Freeze the one-byte random range contract

    Compare the production mapping against the pre-change mask algorithm for every byte and bound combination, with complete draw accounting and no change to the legacy stream.
  Scope: |-
    - In scope: Compare the production mapping against the pre-change mask algorithm for every byte and bound combination, with complete draw accounting and no change to the legacy stream.
    - Out of scope: unrelated refactors not required for "Freeze the one-byte random range contract".
  Plan: "Share the pure range mapping with GameRandom::range and freeze its result using an independent old-algorithm oracle. Verify one byte per call and allow the later generator migration to change only the byte source."
  Verify Steps: |-
    1. Exhaust all 16777216 byte and bound combinations against the original mapping. Verify reversed bounds, singleton and full-span results and complete one-byte accounting.
    2. Run the native replay and exact pre-change stream fixtures. Verify the normal generator and call order are unchanged. Run the source checker, workspace, graphical host, ignored extractor, public browser and full local suites.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T10:42:10.465Z — VERIFY — ok

    By: CODER

    Note: Exhaustive 16,777,216 input comparison, degenerate and wrapping range draw accounting, native replay and Starport checks passed. Source checker, workspace, graphical host, ignored extractor, public browser and full local suite passed with 702 library and 81 host tests. The legacy generator and native checkpoints are unchanged.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T10:38:23.373Z, excerpt_hash=sha256:d3090223a3639aaf5c6cf00d0578fd3abb9a29ddc60082cd700ae532da87703a

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160839-VCS9QH/blueprint/resolved-snapshot.json
    - old_digest: 0e5573895378e7695f9b2eae8c74a54f61d613244aca70f66a5396eba3e25b6a
    - current_digest: 0e5573895378e7695f9b2eae8c74a54f61d613244aca70f66a5396eba3e25b6a
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160839-VCS9QH

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160839-VCS9QH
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
  Findings: "The exhaustive test compares each of 16,777,216 combinations against an independent residual-period formulation. A separate test advances a copied legacy stream by one byte per call and matches the complete resulting state for singleton, spanning, wrapping and ordinary ranges. Native checkpoints and the Starport suite passed with the legacy stream and its draw order intact. Only the pure range mapping moved into a named operation."
id_source: "generated"
---
## Summary

Freeze the one-byte random range contract

Compare the production mapping against the pre-change mask algorithm for every byte and bound combination, with complete draw accounting and no change to the legacy stream.

## Scope

- In scope: Compare the production mapping against the pre-change mask algorithm for every byte and bound combination, with complete draw accounting and no change to the legacy stream.
- Out of scope: unrelated refactors not required for "Freeze the one-byte random range contract".

## Plan

Share the pure range mapping with GameRandom::range and freeze its result using an independent old-algorithm oracle. Verify one byte per call and allow the later generator migration to change only the byte source.

## Verify Steps

1. Exhaust all 16777216 byte and bound combinations against the original mapping. Verify reversed bounds, singleton and full-span results and complete one-byte accounting.
2. Run the native replay and exact pre-change stream fixtures. Verify the normal generator and call order are unchanged. Run the source checker, workspace, graphical host, ignored extractor, public browser and full local suites.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T10:42:10.465Z — VERIFY — ok

By: CODER

Note: Exhaustive 16,777,216 input comparison, degenerate and wrapping range draw accounting, native replay and Starport checks passed. Source checker, workspace, graphical host, ignored extractor, public browser and full local suite passed with 702 library and 81 host tests. The legacy generator and native checkpoints are unchanged.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T10:38:23.373Z, excerpt_hash=sha256:d3090223a3639aaf5c6cf00d0578fd3abb9a29ddc60082cd700ae532da87703a

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160839-VCS9QH/blueprint/resolved-snapshot.json
- old_digest: 0e5573895378e7695f9b2eae8c74a54f61d613244aca70f66a5396eba3e25b6a
- current_digest: 0e5573895378e7695f9b2eae8c74a54f61d613244aca70f66a5396eba3e25b6a
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160839-VCS9QH

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160839-VCS9QH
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

The exhaustive test compares each of 16,777,216 combinations against an independent residual-period formulation. A separate test advances a copied legacy stream by one byte per call and matches the complete resulting state for singleton, spanning, wrapping and ordinary ranges. Native checkpoints and the Starport suite passed with the legacy stream and its draw order intact. Only the pure range mapping moved into a named operation.
