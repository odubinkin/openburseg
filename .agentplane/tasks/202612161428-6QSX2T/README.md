---
id: "202612161428-6QSX2T"
title: "Exit game from title and pause"
result_summary: "exit from both menus and validate settings modules"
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
  updated_at: "2026-12-16T14:39:26.314Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T14:43:11.839Z"
  updated_by: "CODER"
  note: "731 passed, 100 ignored by default. Source checker, browser bridge and title and pause exit tests passed. Reviewed the implementation and synthetic data."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T14:43:12.315Z"
  updated_by: "EVALUATOR"
  note: "exit from both menus and validate settings modules"
  evaluated_sha: "9df92932190084981f14ec5d20f129f22e86ffd5"
  blueprint_digest: "7064bc4400315b46988c89ef819b5447cd14d7ea06a62d454258af6489b4f53f"
  evidence_refs:
    - ".agentplane/tasks/202612161428-6QSX2T/README.md"
    - ".agentplane/tasks/202612161428-6QSX2T/quality/20261216-144312315-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161428-6QSX2T/quality/20261216-144312315-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161428-6QSX2T/quality/20261216-144312315-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161428-6QSX2T/blueprint/resolved-snapshot.json"
    - "9df92932190084981f14ec5d20f129f22e86ffd5"
    - "cargo test --offline --locked -p openburseg --features graphical"
  findings:
    - "731 passed, 100 ignored by default. Source checker, browser bridge and title and pause exit tests passed. No embedded game resources in the scoped diff."
commit:
  hash: "9df92932190084981f14ec5d20f129f22e86ffd5"
  message: "✨ 6QSX2T code: exit from both menus and validate settings modules"
comments:
  -
    author: "CODER"
    body: "Start: Exit through both menus on desktop and end gameplay on web"
  -
    author: "CODER"
    body: "Verified: exit from both menus and validate settings modules. 731 passed, 100 ignored by default. Source checker, browser bridge and title and pause exit tests passed."
events:
  -
    type: "status"
    at: "2026-12-16T14:39:26.700Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Exit through both menus on desktop and end gameplay on web"
  -
    type: "verify"
    at: "2026-12-16T14:43:11.839Z"
    author: "CODER"
    state: "ok"
    note: "731 passed, 100 ignored by default. Source checker, browser bridge and title and pause exit tests passed. Reviewed the implementation and synthetic data."
  -
    type: "status"
    at: "2026-12-16T14:43:12.857Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: exit from both menus and validate settings modules. 731 passed, 100 ignored by default. Source checker, browser bridge and title and pause exit tests passed."
doc_version: 3
doc_updated_at: "2026-12-16T14:43:12.857Z"
doc_updated_by: "CODER"
description: "Exit game from title and pause in the saves branch, without publication or embedded game data."
sections:
  Summary: "Exit through both menus on desktop and end gameplay on web"
  Scope: "Local saves branch, application and synthetic tests only. No ROM data."
  Plan: "Exit through both menus on desktop and end gameplay on web"
  Verify Steps: |-
    1. Run `cargo test --offline --locked -p openburseg --features graphical` and check for regressions.
    2. Review changes for this acceptance criterion: Exit through both menus on desktop and end gameplay on web. Check that no game data was embedded.
  Verification: |-
    Command: cargo test --offline --locked -p openburseg --features graphical
    Result: pass
    Evidence: 731 passed, 100 ignored by default. Source checker, browser bridge and title and pause exit tests passed.
    Scope: exit from both menus and validate settings modules. Reviewed scoped changes for embedded ROM or resource data.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T14:43:11.839Z — VERIFY — ok

    By: CODER

    Note: 731 passed, 100 ignored by default. Source checker, browser bridge and title and pause exit tests passed. Reviewed the implementation and synthetic data.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T14:43:11.578Z, excerpt_hash=sha256:e81baa24889629347a3315bfddc3901dbea01fad650f8f944be64865b4def3bd

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161428-6QSX2T/blueprint/resolved-snapshot.json
    - old_digest: 7064bc4400315b46988c89ef819b5447cd14d7ea06a62d454258af6489b4f53f
    - current_digest: 7064bc4400315b46988c89ef819b5447cd14d7ea06a62d454258af6489b4f53f
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161428-6QSX2T

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161428-6QSX2T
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

Exit through both menus on desktop and end gameplay on web

## Scope

Local saves branch, application and synthetic tests only. No ROM data.

## Plan

Exit through both menus on desktop and end gameplay on web

## Verify Steps

1. Run `cargo test --offline --locked -p openburseg --features graphical` and check for regressions.
2. Review changes for this acceptance criterion: Exit through both menus on desktop and end gameplay on web. Check that no game data was embedded.

## Verification

Command: cargo test --offline --locked -p openburseg --features graphical
Result: pass
Evidence: 731 passed, 100 ignored by default. Source checker, browser bridge and title and pause exit tests passed.
Scope: exit from both menus and validate settings modules. Reviewed scoped changes for embedded ROM or resource data.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T14:43:11.839Z — VERIFY — ok

By: CODER

Note: 731 passed, 100 ignored by default. Source checker, browser bridge and title and pause exit tests passed. Reviewed the implementation and synthetic data.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T14:43:11.578Z, excerpt_hash=sha256:e81baa24889629347a3315bfddc3901dbea01fad650f8f944be64865b4def3bd

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161428-6QSX2T/blueprint/resolved-snapshot.json
- old_digest: 7064bc4400315b46988c89ef819b5447cd14d7ea06a62d454258af6489b4f53f
- current_digest: 7064bc4400315b46988c89ef819b5447cd14d7ea06a62d454258af6489b4f53f
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161428-6QSX2T

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161428-6QSX2T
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
