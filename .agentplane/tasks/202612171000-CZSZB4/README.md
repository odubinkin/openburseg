---
id: "202612171000-CZSZB4"
title: "Refactoring 05.3 — Audit final Extended composition and layer costs"
result_summary: "Final Extended composition and distinct work counters audited"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 7
origin:
  system: "manual"
depends_on:
  - "202612171000-F3TX9S"
tags:
  - "code"
verify:
  - "cargo run --locked --release --features graphical,test-support --example render_audit"
  - "cargo test --locked --features graphical,test-support --example render_audit"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T10:11:07.770Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T10:16:47.781Z"
  updated_by: "CODER"
  note: "All audit unit tests passed. The Apple M1 release audit completed 40 final-picture comparisons, checked ten UI and world overlay roles, and detected ten fault cases. A credits publication changed pixels with zero indexed world or world filter work."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T10:16:48.617Z"
  updated_by: "EVALUATOR"
  note: "Final Extended rendering and audit use one composition entry. The independent expectations verified both regions and located the injected layer faults."
  evaluated_sha: "a6a1c93e6aeae85404a623c83ba33d70003cf0ea"
  blueprint_digest: "e0c4041c5a34f5312ab2c3245a030b5ca5f72d825b52c434eb6db69f465f37c1"
  evidence_refs:
    - ".agentplane/tasks/202612171000-CZSZB4/README.md"
    - ".agentplane/tasks/202612171000-CZSZB4/quality/20261217-101648617-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612171000-CZSZB4/quality/20261217-101648617-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612171000-CZSZB4/quality/20261217-101648617-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612171000-CZSZB4/blueprint/resolved-snapshot.json"
    - "examples/render_audit/composition.rs"
    - "src/bin/host/renderer/battle.rs"
  findings:
    - "Exact HUD bytes and aligned world are compared, with either adjacent source sample allowed only at an exact 2x world midpoint. The display-stripe diagnostic will exercise the actual output shader with the display effects feature."
commit:
  hash: "a6a1c93e6aeae85404a623c83ba33d70003cf0ea"
  message: "✨ CZSZB4 code: audit the final Extended GPU composition"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: the release audit checked both regions through the shared composition and detected role mutations."
events:
  -
    type: "status"
    at: "2026-12-17T10:11:08.491Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-17T10:16:47.781Z"
    author: "CODER"
    state: "ok"
    note: "All audit unit tests passed. The Apple M1 release audit completed 40 final-picture comparisons, checked ten UI and world overlay roles, and detected ten fault cases. A credits publication changed pixels with zero indexed world or world filter work."
  -
    type: "status"
    at: "2026-12-17T10:16:51.936Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: the release audit checked both regions through the shared composition and detected role mutations."
doc_version: 3
doc_updated_at: "2026-12-17T10:16:51.937Z"
doc_updated_by: "CODER"
description: "Drive the actual final composition in a test target. Add independent expected pixels, role coverage and diagnostic fault cases using authored patterns, and distinguish world work from HUD composition counters."
sections:
  Summary: "Drive the actual final composition in a test target. Add independent expected pixels, role coverage and diagnostic fault cases using authored patterns, and distinguish world work from HUD composition counters."
  Scope: "Shared presentation entry and renderer metrics, synthetic final-composition oracles and workload reporting. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material."
  Plan: "Drive the actual final composition in a test target. Add independent expected pixels, role coverage and diagnostic fault cases using authored patterns, and distinguish world work from HUD composition counters."
  Verify Steps: |-
    - `cargo test --locked --features graphical,test-support --example render_audit`
    - `cargo run --locked --release --features graphical,test-support --example render_audit`
  Verification: |-
    Pending execution and recorded evidence.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T10:16:47.781Z — VERIFY — ok

    By: CODER

    Note: All audit unit tests passed. The Apple M1 release audit completed 40 final-picture comparisons, checked ten UI and world overlay roles, and detected ten fault cases. A credits publication changed pixels with zero indexed world or world filter work.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T10:11:08.491Z, excerpt_hash=sha256:cc33a199c4ff6df5c960fe47fad56c5cc020ce47b83aae92100648575aa3381f

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171000-CZSZB4/blueprint/resolved-snapshot.json
    - old_digest: e0c4041c5a34f5312ab2c3245a030b5ca5f72d825b52c434eb6db69f465f37c1
    - current_digest: e0c4041c5a34f5312ab2c3245a030b5ca5f72d825b52c434eb6db69f465f37c1
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171000-CZSZB4

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612171000-CZSZB4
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

Drive the actual final composition in a test target. Add independent expected pixels, role coverage and diagnostic fault cases using authored patterns, and distinguish world work from HUD composition counters.

## Scope

Shared presentation entry and renderer metrics, synthetic final-composition oracles and workload reporting. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material.

## Plan

Drive the actual final composition in a test target. Add independent expected pixels, role coverage and diagnostic fault cases using authored patterns, and distinguish world work from HUD composition counters.

## Verify Steps

- `cargo test --locked --features graphical,test-support --example render_audit`
- `cargo run --locked --release --features graphical,test-support --example render_audit`

## Verification

Pending execution and recorded evidence.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T10:16:47.781Z — VERIFY — ok

By: CODER

Note: All audit unit tests passed. The Apple M1 release audit completed 40 final-picture comparisons, checked ten UI and world overlay roles, and detected ten fault cases. A credits publication changed pixels with zero indexed world or world filter work.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T10:11:08.491Z, excerpt_hash=sha256:cc33a199c4ff6df5c960fe47fad56c5cc020ce47b83aae92100648575aa3381f

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171000-CZSZB4/blueprint/resolved-snapshot.json
- old_digest: e0c4041c5a34f5312ab2c3245a030b5ca5f72d825b52c434eb6db69f465f37c1
- current_digest: e0c4041c5a34f5312ab2c3245a030b5ca5f72d825b52c434eb6db69f465f37c1
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171000-CZSZB4

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612171000-CZSZB4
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
