---
id: "202612171000-RYJBFE"
title: "Refactoring 05.4 — Filter transparent HUD groups on the GPU"
result_summary: "Assembled transparent HUD groups with bounded filtered storage"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 7
origin:
  system: "manual"
depends_on:
  - "202612171000-CZSZB4"
tags:
  - "code"
verify:
  - "cargo run --locked --release --features graphical,test-support --example render_audit"
  - "cargo test --locked --features graphical,test-support --example render_audit"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T10:16:55.273Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T10:24:44.007Z"
  updated_by: "CODER"
  note: "Audit unit tests and the Apple M1 release audit passed. 160 final-picture comparisons include both regions, both sampling modes and every fade. Cache, alpha and injected allocation fallback checks passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T10:24:44.874Z"
  updated_by: "EVALUATOR"
  note: "The assembled HUD uses bounded GPU color targets with alpha-aware reconstruction and source-over composition. Reviewed the cached and forced pictures and direct recovery."
  evaluated_sha: "0dac1ac76da549bde518693190daecd54cae6baa"
  blueprint_digest: "a02c284f08f630538f465ffcdf530408e3771c86f79ed4b3831ac21e39ca9727"
  evidence_refs:
    - ".agentplane/tasks/202612171000-RYJBFE/README.md"
    - ".agentplane/tasks/202612171000-RYJBFE/quality/20261217-102444874-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612171000-RYJBFE/quality/20261217-102444874-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612171000-RYJBFE/quality/20261217-102444874-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612171000-RYJBFE/blueprint/resolved-snapshot.json"
    - "examples/render_audit/composition.rs"
    - "src/bin/host/renderer/hud.rs"
  findings:
    - "An isolated credits change rebuilt one group with zero world rebuilds or filters. Idle and UI-only changes reused the groups. The release fixture verified independently sampled holes, seams and both sampling modes."
commit:
  hash: "0dac1ac76da549bde518693190daecd54cae6baa"
  message: "✨ RYJBFE code: resolve and filter transparent GPU HUD groups"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: filtered HUD, alpha coverage, selective cache updates and direct fallback passed on Apple M1."
events:
  -
    type: "status"
    at: "2026-12-17T10:16:56.093Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-17T10:24:44.007Z"
    author: "CODER"
    state: "ok"
    note: "Audit unit tests and the Apple M1 release audit passed. 160 final-picture comparisons include both regions, both sampling modes and every fade. Cache, alpha and injected allocation fallback checks passed."
  -
    type: "status"
    at: "2026-12-17T10:24:48.203Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: filtered HUD, alpha coverage, selective cache updates and direct fallback passed on Apple M1."
doc_version: 3
doc_updated_at: "2026-12-17T10:24:48.203Z"
doc_updated_by: "CODER"
description: "Resolve accepted HUD groups independently of placement with transparent coverage, shared backing limits, invalidation, effects, and fallback. Integrate group pixel verification and transfer checks."
sections:
  Summary: "Resolve accepted HUD groups independently of placement with transparent coverage, shared backing limits, invalidation, effects, and fallback. Integrate group pixel verification and transfer checks."
  Scope: "Renderer HUD groups, palette resolve, layer filters, metrics, and composition audit. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material."
  Plan: "Resolve accepted HUD groups independently of placement with transparent coverage, shared backing limits, invalidation, effects, and fallback. Integrate group pixel verification and transfer checks."
  Verify Steps: |-
    - `cargo test --locked --features graphical,test-support --example render_audit`
    - `cargo run --locked --release --features graphical,test-support --example render_audit`
  Verification: |-
    Pending execution and recorded evidence.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T10:24:44.007Z — VERIFY — ok

    By: CODER

    Note: Audit unit tests and the Apple M1 release audit passed. 160 final-picture comparisons include both regions, both sampling modes and every fade. Cache, alpha and injected allocation fallback checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T10:16:56.093Z, excerpt_hash=sha256:cc33a199c4ff6df5c960fe47fad56c5cc020ce47b83aae92100648575aa3381f

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171000-RYJBFE/blueprint/resolved-snapshot.json
    - old_digest: a02c284f08f630538f465ffcdf530408e3771c86f79ed4b3831ac21e39ca9727
    - current_digest: a02c284f08f630538f465ffcdf530408e3771c86f79ed4b3831ac21e39ca9727
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171000-RYJBFE

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612171000-RYJBFE
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert this task's implementation commit if its review gate fails. Keep independent prerequisites and their regression coverage."
  Findings: "Pending implementation review."
id_source: "generated"
---
## Summary

Resolve accepted HUD groups independently of placement with transparent coverage, shared backing limits, invalidation, effects, and fallback. Integrate group pixel verification and transfer checks.

## Scope

Renderer HUD groups, palette resolve, layer filters, metrics, and composition audit. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material.

## Plan

Resolve accepted HUD groups independently of placement with transparent coverage, shared backing limits, invalidation, effects, and fallback. Integrate group pixel verification and transfer checks.

## Verify Steps

- `cargo test --locked --features graphical,test-support --example render_audit`
- `cargo run --locked --release --features graphical,test-support --example render_audit`

## Verification

Pending execution and recorded evidence.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T10:24:44.007Z — VERIFY — ok

By: CODER

Note: Audit unit tests and the Apple M1 release audit passed. 160 final-picture comparisons include both regions, both sampling modes and every fade. Cache, alpha and injected allocation fallback checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T10:16:56.093Z, excerpt_hash=sha256:cc33a199c4ff6df5c960fe47fad56c5cc020ce47b83aae92100648575aa3381f

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171000-RYJBFE/blueprint/resolved-snapshot.json
- old_digest: a02c284f08f630538f465ffcdf530408e3771c86f79ed4b3831ac21e39ca9727
- current_digest: a02c284f08f630538f465ffcdf530408e3771c86f79ed4b3831ac21e39ca9727
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171000-RYJBFE

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612171000-RYJBFE
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert this task's implementation commit if its review gate fails. Keep independent prerequisites and their regression coverage.

## Findings

Pending implementation review.
