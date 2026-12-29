---
id: "202612290625-W1CWFF"
title: "Preserve the network title menu in the campaign specification"
result_summary: "Retained the current multiplayer entry in the specification"
status: "DONE"
priority: "med"
owner: "DOCS"
revision: 9
origin:
  system: "manual"
depends_on: []
tags:
  - "docs"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-29T06:25:23.638Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-29T06:25:53.651Z"
  updated_by: "DOCS"
  note: "S1 and delivery steps preserve the menu. All 39 links resolve. Routing, doctor and diff checks passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-29T06:25:54.887Z"
  updated_by: "EVALUATOR"
  note: "The existing menu is preserved without weakening solo parity."
  evaluated_sha: "efe811faaf10f802e45008b0d970fb0a01ba0265"
  blueprint_digest: "f75f60df48ceb5528adfb7543840a48bd9537a732ac56fc3012a0eb40b651b02"
  evidence_refs:
    - ".agentplane/tasks/202612290625-W1CWFF/README.md"
    - ".agentplane/tasks/202612290625-W1CWFF/quality/20261229-062554887-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612290625-W1CWFF/quality/20261229-062554887-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612290625-W1CWFF/quality/20261229-062554887-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612290625-W1CWFF/blueprint/resolved-snapshot.json"
    - "docs/specs/refactoring-06.md"
    - "ap doctor"
    - "node .agentplane/policy/check-routing.mjs"
  findings:
    - "Menu restoration and separate entry point removed."
commit:
  hash: "efe811faaf10f802e45008b0d970fb0a01ba0265"
  message: "📝 W1CWFF docs: preserve multiplayer menu and define solo comparison boundary"
comments:
  -
    author: "DOCS"
    body: "Start: Retain the current menu and clarify the campaign comparison boundary."
  -
    author: "DOCS"
    body: "Verified: Existing title menu preserved and campaign comparison scope clarified."
events:
  -
    type: "status"
    at: "2026-12-29T06:25:24.259Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: Retain the current menu and clarify the campaign comparison boundary."
  -
    type: "verify"
    at: "2026-12-29T06:25:53.651Z"
    author: "DOCS"
    state: "ok"
    note: "S1 and delivery steps preserve the menu. All 39 links resolve. Routing, doctor and diff checks passed."
  -
    type: "status"
    at: "2026-12-29T06:26:02.731Z"
    author: "DOCS"
    from: "DOING"
    to: "DONE"
    note: "Verified: Existing title menu preserved and campaign comparison scope clarified."
doc_version: 3
doc_updated_at: "2026-12-29T06:26:02.734Z"
doc_updated_by: "DOCS"
description: "Update refactoring-06.md to retain the current main menu and require exact main parity for the single-player campaign."
sections:
  Summary: |-
    Preserve the network title menu in the campaign specification

    Update refactoring-06.md to retain the current main menu and require exact main parity for the single-player campaign.
  Scope: |-
    - In scope: Update refactoring-06.md to retain the current main menu and require exact main parity for the single-player campaign.
    - Out of scope: unrelated refactors not required for "Preserve the network title menu in the campaign specification".
  Plan: "Preserve network menu, update S1 and acceptance gates, check links and documentation."
  Verify Steps: "Check S1 and steps 01-02 for preserved menu and exact campaign parity. Validate links, git diff --check, node .agentplane/policy/check-routing.mjs and ap doctor."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-29T06:25:53.651Z — VERIFY — ok

    By: DOCS

    Note: S1 and delivery steps preserve the menu. All 39 links resolve. Routing, doctor and diff checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T06:25:50.445Z, excerpt_hash=sha256:31248d4b33cc447efed3a1309498f518d29bc7da8bfe8df3e07afb965d597a68

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290625-W1CWFF/blueprint/resolved-snapshot.json
    - old_digest: f75f60df48ceb5528adfb7543840a48bd9537a732ac56fc3012a0eb40b651b02
    - current_digest: f75f60df48ceb5528adfb7543840a48bd9537a732ac56fc3012a0eb40b651b02
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612290625-W1CWFF

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612290625-W1CWFF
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
  Findings: |-
    Command: git diff --check
    Result: pass
    Evidence: S1 preserves the existing menu and steps 01-02 retain campaign parity.
    Command: node .agentplane/policy/check-routing.mjs
    Result: pass
    Evidence: policy routing OK.
    Command: ap doctor
    Result: pass
    Evidence: no errors or warnings.
    Scope: docs/specs/refactoring-06.md
    Links: all 39 relative targets exist.
id_source: "generated"
---
## Summary

Preserve the network title menu in the campaign specification

Update refactoring-06.md to retain the current main menu and require exact main parity for the single-player campaign.

## Scope

- In scope: Update refactoring-06.md to retain the current main menu and require exact main parity for the single-player campaign.
- Out of scope: unrelated refactors not required for "Preserve the network title menu in the campaign specification".

## Plan

Preserve network menu, update S1 and acceptance gates, check links and documentation.

## Verify Steps

Check S1 and steps 01-02 for preserved menu and exact campaign parity. Validate links, git diff --check, node .agentplane/policy/check-routing.mjs and ap doctor.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-29T06:25:53.651Z — VERIFY — ok

By: DOCS

Note: S1 and delivery steps preserve the menu. All 39 links resolve. Routing, doctor and diff checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T06:25:50.445Z, excerpt_hash=sha256:31248d4b33cc447efed3a1309498f518d29bc7da8bfe8df3e07afb965d597a68

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290625-W1CWFF/blueprint/resolved-snapshot.json
- old_digest: f75f60df48ceb5528adfb7543840a48bd9537a732ac56fc3012a0eb40b651b02
- current_digest: f75f60df48ceb5528adfb7543840a48bd9537a732ac56fc3012a0eb40b651b02
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612290625-W1CWFF

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612290625-W1CWFF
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

Command: git diff --check
Result: pass
Evidence: S1 preserves the existing menu and steps 01-02 retain campaign parity.
Command: node .agentplane/policy/check-routing.mjs
Result: pass
Evidence: policy routing OK.
Command: ap doctor
Result: pass
Evidence: no errors or warnings.
Scope: docs/specs/refactoring-06.md
Links: all 39 relative targets exist.
