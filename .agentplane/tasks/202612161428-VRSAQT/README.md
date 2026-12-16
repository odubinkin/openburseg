---
id: "202612161428-VRSAQT"
title: "Select dated mission saves by house and stage"
result_summary: "browse dated mission saves with mouse and keyboard"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on:
  - "202612161428-FRTHBB"
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T14:37:52.647Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T14:39:21.068Z"
  updated_by: "CODER"
  note: "729 tests passed, 100 ignored by default. Checked pagination, selected IDs and UTC dates. Reviewed the implementation and synthetic data."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T14:39:21.577Z"
  updated_by: "EVALUATOR"
  note: "browse dated mission saves with mouse and keyboard"
  evaluated_sha: "dc841146693cd8305c596e8536429c93e944a7d0"
  blueprint_digest: "8ba03d4e43fd0bedc9673871cc056d846b966616e1e1cfefd9029ba2c1bcfe82"
  evidence_refs:
    - ".agentplane/tasks/202612161428-VRSAQT/README.md"
    - ".agentplane/tasks/202612161428-VRSAQT/quality/20261216-143921577-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161428-VRSAQT/quality/20261216-143921577-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161428-VRSAQT/quality/20261216-143921577-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161428-VRSAQT/blueprint/resolved-snapshot.json"
    - "dc841146693cd8305c596e8536429c93e944a7d0"
    - "cargo test --offline --locked -p openburseg --features graphical"
  findings:
    - "729 tests passed, 100 ignored by default. Checked pagination, selected IDs and UTC dates. No embedded game resources in the scoped diff."
commit:
  hash: "dc841146693cd8305c596e8536429c93e944a7d0"
  message: "✨ VRSAQT code: browse dated mission saves with mouse and keyboard"
comments:
  -
    author: "CODER"
    body: "Start: Browse and restore individual saves with house, stage and short date and time"
  -
    author: "CODER"
    body: "Verified: browse dated mission saves with mouse and keyboard. 729 tests passed, 100 ignored by default. Checked pagination, selected IDs and UTC dates."
events:
  -
    type: "status"
    at: "2026-12-16T14:37:53.038Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Browse and restore individual saves with house, stage and short date and time"
  -
    type: "verify"
    at: "2026-12-16T14:39:21.068Z"
    author: "CODER"
    state: "ok"
    note: "729 tests passed, 100 ignored by default. Checked pagination, selected IDs and UTC dates. Reviewed the implementation and synthetic data."
  -
    type: "status"
    at: "2026-12-16T14:39:22.228Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: browse dated mission saves with mouse and keyboard. 729 tests passed, 100 ignored by default. Checked pagination, selected IDs and UTC dates."
doc_version: 3
doc_updated_at: "2026-12-16T14:39:22.229Z"
doc_updated_by: "CODER"
description: "Select dated mission saves by house and stage in the saves branch, without publication or embedded game data."
sections:
  Summary: "Browse and restore individual saves with house, stage and short date and time"
  Scope: "Local saves branch, application and synthetic tests only. No ROM data."
  Plan: "Browse and restore individual saves with house, stage and short date and time"
  Verify Steps: |-
    1. Run `cargo test --offline --locked -p openburseg --features graphical` and check for regressions.
    2. Review changes for this acceptance criterion: Browse and restore individual saves with house, stage and short date and time. Check that no game data was embedded.
  Verification: |-
    Command: cargo test --offline --locked -p openburseg --features graphical
    Result: pass
    Evidence: 729 tests passed, 100 ignored by default. Checked pagination, selected IDs and UTC dates.
    Scope: browse dated mission saves with mouse and keyboard. Reviewed scoped changes for embedded ROM or resource data.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T14:39:21.068Z — VERIFY — ok

    By: CODER

    Note: 729 tests passed, 100 ignored by default. Checked pagination, selected IDs and UTC dates. Reviewed the implementation and synthetic data.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T14:39:20.814Z, excerpt_hash=sha256:33d647d2f40b465bb87e15a44e0161f9ce46d685b54f584bb827a06efa1f02ac

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161428-VRSAQT/blueprint/resolved-snapshot.json
    - old_digest: 8ba03d4e43fd0bedc9673871cc056d846b966616e1e1cfefd9029ba2c1bcfe82
    - current_digest: 8ba03d4e43fd0bedc9673871cc056d846b966616e1e1cfefd9029ba2c1bcfe82
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161428-VRSAQT

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161428-VRSAQT
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped commit."
  Findings: "No issues identified during planning."
id_source: "generated"
---
## Summary

Browse and restore individual saves with house, stage and short date and time

## Scope

Local saves branch, application and synthetic tests only. No ROM data.

## Plan

Browse and restore individual saves with house, stage and short date and time

## Verify Steps

1. Run `cargo test --offline --locked -p openburseg --features graphical` and check for regressions.
2. Review changes for this acceptance criterion: Browse and restore individual saves with house, stage and short date and time. Check that no game data was embedded.

## Verification

Command: cargo test --offline --locked -p openburseg --features graphical
Result: pass
Evidence: 729 tests passed, 100 ignored by default. Checked pagination, selected IDs and UTC dates.
Scope: browse dated mission saves with mouse and keyboard. Reviewed scoped changes for embedded ROM or resource data.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T14:39:21.068Z — VERIFY — ok

By: CODER

Note: 729 tests passed, 100 ignored by default. Checked pagination, selected IDs and UTC dates. Reviewed the implementation and synthetic data.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T14:39:20.814Z, excerpt_hash=sha256:33d647d2f40b465bb87e15a44e0161f9ce46d685b54f584bb827a06efa1f02ac

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161428-VRSAQT/blueprint/resolved-snapshot.json
- old_digest: 8ba03d4e43fd0bedc9673871cc056d846b966616e1e1cfefd9029ba2c1bcfe82
- current_digest: 8ba03d4e43fd0bedc9673871cc056d846b966616e1e1cfefd9029ba2c1bcfe82
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161428-VRSAQT

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161428-VRSAQT
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped commit.

## Findings

No issues identified during planning.
