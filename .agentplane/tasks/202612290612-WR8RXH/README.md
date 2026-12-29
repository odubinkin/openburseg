---
id: "202612290612-WR8RXH"
title: "Detail campaign refactoring from concrete main differences"
result_summary: "Detailed zero-difference solo and network refactoring requirements"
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
  updated_at: "2026-12-29T06:13:01.989Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-29T06:18:47.536Z"
  updated_by: "DOCS"
  note: "Verified 41 links, 12 concrete sections, pinned solo behavior, forward-only ROM practice, routing, doctor and whitespace."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-29T06:18:48.116Z"
  updated_by: "EVALUATOR"
  note: "Specification maps observed main differences to implementation and acceptance cases."
  evaluated_sha: "1fe7dd0ddfbf49d2f1a819ef8810a851d0f96701"
  blueprint_digest: "0f19b0d281c34877708f277af11c6f42f50c565799555328ec5cb25996253e1d"
  evidence_refs:
    - ".agentplane/tasks/202612290612-WR8RXH/README.md"
    - ".agentplane/tasks/202612290612-WR8RXH/quality/20261229-061848116-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612290612-WR8RXH/quality/20261229-061848116-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612290612-WR8RXH/quality/20261229-061848116-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612290612-WR8RXH/blueprint/resolved-snapshot.json"
    - "docs/specs/refactoring-06.md"
    - "ap doctor"
    - "node .agentplane/policy/check-routing.mjs"
  findings:
    - "Separate zero-difference solo gate and network exceptions. Historical audit removed. Runtime parity remains a future implementation gate."
commit:
  hash: "1fe7dd0ddfbf49d2f1a819ef8810a851d0f96701"
  message: "📝 WR8RXH docs: specify main behavior fixes and shared campaign implementation steps"
comments:
  -
    author: "DOCS"
    body: "Start: Compare concrete rule changes and specify implementation slices."
  -
    author: "DOCS"
    body: "Verified: Compared pinned main and network, checked implementation cases and links, passed routing and doctor."
events:
  -
    type: "status"
    at: "2026-12-29T06:13:02.777Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: Compare concrete rule changes and specify implementation slices."
  -
    type: "verify"
    at: "2026-12-29T06:18:47.536Z"
    author: "DOCS"
    state: "ok"
    note: "Verified 41 links, 12 concrete sections, pinned solo behavior, forward-only ROM practice, routing, doctor and whitespace."
  -
    type: "status"
    at: "2026-12-29T06:18:51.276Z"
    author: "DOCS"
    from: "DOING"
    to: "DONE"
    note: "Verified: Compared pinned main and network, checked implementation cases and links, passed routing and doctor."
doc_version: 3
doc_updated_at: "2026-12-29T06:18:51.277Z"
doc_updated_by: "DOCS"
description: "Replace discovery and historical audit requirements with evidence-backed implementation work in docs/specs/refactoring-06.md"
sections:
  Summary: |-
    Detail campaign refactoring from concrete main differences

    Replace discovery and historical audit requirements with evidence-backed implementation work in docs/specs/refactoring-06.md
  Scope: |-
    - In scope: Replace discovery and historical audit requirements with evidence-backed implementation work in docs/specs/refactoring-06.md.
    - Out of scope: unrelated refactors not required for "Detail campaign refactoring from concrete main differences".
  Plan: "Compare main paths and current implementations, replace discovery with concrete fixes, keep forward-only ROM hygiene, check links and docs."
  Verify Steps: "Check main evidence and paired acceptance cases, remove retrospective audit and discovery tasks, verify relative links, run node .agentplane/policy/check-routing.mjs and ap doctor."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-29T06:18:47.536Z — VERIFY — ok

    By: DOCS

    Note: Verified 41 links, 12 concrete sections, pinned solo behavior, forward-only ROM practice, routing, doctor and whitespace.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T06:18:37.061Z, excerpt_hash=sha256:ccb6a91ebfdea2c99582704f004fb3cad4df67b831252d9f9ec84227b2ed3a36

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290612-WR8RXH/blueprint/resolved-snapshot.json
    - old_digest: 0f19b0d281c34877708f277af11c6f42f50c565799555328ec5cb25996253e1d
    - current_digest: 0f19b0d281c34877708f277af11c6f42f50c565799555328ec5cb25996253e1d
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612290612-WR8RXH

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612290612-WR8RXH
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
    Command: node .agentplane/policy/check-routing.mjs
    Result: pass
    Evidence: policy routing OK
    Command: ap doctor
    Result: pass
    Evidence: zero warnings and errors
    Command: git diff --check
    Result: pass
    Evidence: no whitespace errors. Checked main 624b6e8 against network source. S1-S4 and N1-N8 present. Static behavior comparison only. No claim of runtime parity.
    Scope: docs/specs/refactoring-06.md
    Links: 41 relative targets resolved including network.md and gameplay modules. Removed historical audit requirements.
id_source: "generated"
---
## Summary

Detail campaign refactoring from concrete main differences

Replace discovery and historical audit requirements with evidence-backed implementation work in docs/specs/refactoring-06.md

## Scope

- In scope: Replace discovery and historical audit requirements with evidence-backed implementation work in docs/specs/refactoring-06.md.
- Out of scope: unrelated refactors not required for "Detail campaign refactoring from concrete main differences".

## Plan

Compare main paths and current implementations, replace discovery with concrete fixes, keep forward-only ROM hygiene, check links and docs.

## Verify Steps

Check main evidence and paired acceptance cases, remove retrospective audit and discovery tasks, verify relative links, run node .agentplane/policy/check-routing.mjs and ap doctor.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-29T06:18:47.536Z — VERIFY — ok

By: DOCS

Note: Verified 41 links, 12 concrete sections, pinned solo behavior, forward-only ROM practice, routing, doctor and whitespace.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T06:18:37.061Z, excerpt_hash=sha256:ccb6a91ebfdea2c99582704f004fb3cad4df67b831252d9f9ec84227b2ed3a36

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290612-WR8RXH/blueprint/resolved-snapshot.json
- old_digest: 0f19b0d281c34877708f277af11c6f42f50c565799555328ec5cb25996253e1d
- current_digest: 0f19b0d281c34877708f277af11c6f42f50c565799555328ec5cb25996253e1d
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612290612-WR8RXH

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612290612-WR8RXH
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

Command: node .agentplane/policy/check-routing.mjs
Result: pass
Evidence: policy routing OK
Command: ap doctor
Result: pass
Evidence: zero warnings and errors
Command: git diff --check
Result: pass
Evidence: no whitespace errors. Checked main 624b6e8 against network source. S1-S4 and N1-N8 present. Static behavior comparison only. No claim of runtime parity.
Scope: docs/specs/refactoring-06.md
Links: 41 relative targets resolved including network.md and gameplay modules. Removed historical audit requirements.
