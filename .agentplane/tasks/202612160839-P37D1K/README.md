---
id: "202612160839-P37D1K"
title: "Isolate remaining world and campaign constraints"
result_summary: "Allocation-free field probe iteration, reused route storage and exact territory and marker publication boundaries"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 8
origin:
  system: "manual"
depends_on:
  - "202612160839-7293RT"
tags:
  - "code"
  - "refactoring-02"
verify:
  - "Run marker reuse, latches, deployment timing and output, animation boundaries, route order and exterior probes, and field edge and contact tests. Require fixed-stream replay equivalence."
  - "python3 tools/test_coverage.py full --offline"
  - "python3 tools/test_coverage.py public --offline --browser"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T09:54:59.257Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T11:14:58.726Z"
  updated_by: "CODER"
  note: "Source checker, locked workspace, graphical host, ignored extractor, public packaging and full native and Chromium suites passed (713 library and 81 graphical host tests). Authored deployment, marker reuse, ordered cell probes and animation thresholds passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T11:14:59.205Z"
  updated_by: "EVALUATOR"
  note: "Route and registration allocations were removed while preserving legacy publication and admission boundaries."
  evaluated_sha: "aeab75ab7ac06fea23f369831fa584c3611285b2"
  blueprint_digest: "a81ab4a0d8849494c14d740f5bcef4f225367b58ec7b7ced2635be34e71f7bb0"
  evidence_refs:
    - ".agentplane/tasks/202612160839-P37D1K/README.md"
    - ".agentplane/tasks/202612160839-P37D1K/quality/20261216-111459205-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160839-P37D1K/quality/20261216-111459205-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160839-P37D1K/quality/20261216-111459205-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160839-P37D1K/blueprint/resolved-snapshot.json"
    - "target/refactoring-02-legacy/full.log"
  findings:
    - "Authored tests preserve marker rules, map and zoom observations, world footprint order, animation admission, and the native reference. The existing WASM build and browser smoke pass."
commit:
  hash: "aeab75ab7ac06fea23f369831fa584c3611285b2"
  message: "🧩 P37D1K code: isolate redraw timing and retain world legacy rules"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: authored boundaries, native reference and the full native and browser suites passed."
events:
  -
    type: "status"
    at: "2026-12-16T11:06:09.643Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T11:14:58.726Z"
    author: "CODER"
    state: "ok"
    note: "Source checker, locked workspace, graphical host, ignored extractor, public packaging and full native and Chromium suites passed (713 library and 81 graphical host tests). Authored deployment, marker reuse, ordered cell probes and animation thresholds passed."
  -
    type: "status"
    at: "2026-12-16T11:15:09.391Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: authored boundaries, native reference and the full native and browser suites passed."
doc_version: 3
doc_updated_at: "2026-12-16T11:15:09.391Z"
doc_updated_by: "CODER"
description: "Extract marker refresh and transition rules, preserve animation admission and route limits, reuse route storage, profile detour alternatives, and remove temporary field registration snapshots where order remains exact. Keep visible choices subject to separate approval."
sections:
  Summary: |-
    Isolate remaining world and campaign constraints

    Extract marker refresh and transition rules, preserve animation admission and route limits, reuse route storage, profile detour alternatives, and remove temporary field registration snapshots where order remains exact. Keep visible choices subject to separate approval.
  Scope: |-
    - In scope: Extract marker refresh and transition rules, preserve animation admission and route limits, reuse route storage, profile detour alternatives, and remove temporary field registration snapshots where order remains exact. Keep visible choices subject to separate approval.
    - Out of scope: unrelated refactors not required for "Isolate remaining world and campaign constraints".
  Plan: "Separate marker, deployment, terrain admission, routing and field registration work into exact, separately measured changes. Keep the existing display transition rules and choose optional representations only with evidence."
  Verify Steps: |-
    1. Extract and test the marker refresh predicate, including released slots and retained latches. Compare alternate refresh behavior as a test-only option and keep the existing visual rule unless a separate change is approved.
    2. Verify deployment download observation counts, region overlap, partial redraw and zoom sampling. Preserve terrain admission at 162–164, timer ordering and replacement. Record evidence before any incremental counting change.
    3. Reuse route capacity and visit field footprints directly while preserving route limits, signed edges, sentinel and contact order. Profile any proposed alternative to the detour visited set.
    4. Run native reference, source checker, workspace, graphical host, public browser, ignored extractor and full local checks after the changes.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T11:14:58.726Z — VERIFY — ok

    By: CODER

    Note: Source checker, locked workspace, graphical host, ignored extractor, public packaging and full native and Chromium suites passed (713 library and 81 graphical host tests). Authored deployment, marker reuse, ordered cell probes and animation thresholds passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T11:06:09.643Z, excerpt_hash=sha256:4e6027f247854eb44e49a5578bc7d8e73fd366dd343fe515b3d9e4d1f0b97ac5

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160839-P37D1K/blueprint/resolved-snapshot.json
    - old_digest: a81ab4a0d8849494c14d740f5bcef4f225367b58ec7b7ced2635be34e71f7bb0
    - current_digest: a81ab4a0d8849494c14d740f5bcef4f225367b58ec7b7ced2635be34e71f7bb0
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160839-P37D1K

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160839-P37D1K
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
  Findings: ""
id_source: "generated"
---
## Summary

Isolate remaining world and campaign constraints

Extract marker refresh and transition rules, preserve animation admission and route limits, reuse route storage, profile detour alternatives, and remove temporary field registration snapshots where order remains exact. Keep visible choices subject to separate approval.

## Scope

- In scope: Extract marker refresh and transition rules, preserve animation admission and route limits, reuse route storage, profile detour alternatives, and remove temporary field registration snapshots where order remains exact. Keep visible choices subject to separate approval.
- Out of scope: unrelated refactors not required for "Isolate remaining world and campaign constraints".

## Plan

Separate marker, deployment, terrain admission, routing and field registration work into exact, separately measured changes. Keep the existing display transition rules and choose optional representations only with evidence.

## Verify Steps

1. Extract and test the marker refresh predicate, including released slots and retained latches. Compare alternate refresh behavior as a test-only option and keep the existing visual rule unless a separate change is approved.
2. Verify deployment download observation counts, region overlap, partial redraw and zoom sampling. Preserve terrain admission at 162–164, timer ordering and replacement. Record evidence before any incremental counting change.
3. Reuse route capacity and visit field footprints directly while preserving route limits, signed edges, sentinel and contact order. Profile any proposed alternative to the detour visited set.
4. Run native reference, source checker, workspace, graphical host, public browser, ignored extractor and full local checks after the changes.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T11:14:58.726Z — VERIFY — ok

By: CODER

Note: Source checker, locked workspace, graphical host, ignored extractor, public packaging and full native and Chromium suites passed (713 library and 81 graphical host tests). Authored deployment, marker reuse, ordered cell probes and animation thresholds passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T11:06:09.643Z, excerpt_hash=sha256:4e6027f247854eb44e49a5578bc7d8e73fd366dd343fe515b3d9e4d1f0b97ac5

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160839-P37D1K/blueprint/resolved-snapshot.json
- old_digest: a81ab4a0d8849494c14d740f5bcef4f225367b58ec7b7ced2635be34e71f7bb0
- current_digest: a81ab4a0d8849494c14d740f5bcef4f225367b58ec7b7ced2635be34e71f7bb0
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160839-P37D1K

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160839-P37D1K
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
