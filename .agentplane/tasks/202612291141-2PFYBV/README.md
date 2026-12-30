---
id: "202612291141-2PFYBV"
title: "Refactoring 07 stage 07 consume disclosed seat facts and bind identity"
result_summary: "use disclosed cards, contacts, capacity and radar for seat presentation"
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
  updated_at: "2026-12-29T11:41:02.954Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-29T11:47:38.673Z"
  updated_by: "CODER"
  note: "Stage 07 passed 207 targeted Rust tests, source inventory and graphical checks. User requested one final integrated gate at 08."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-29T11:47:40.051Z"
  updated_by: "EVALUATOR"
  note: "Stage 07 passed 207 targeted Rust tests, source inventory and graphical checks. User requested one final integrated gate at 08."
  evaluated_sha: "4d28b083630e487432fe2acd7080ecbd98a1a0bd"
  blueprint_digest: "092ea818ac2519d23c74dc3fd48a3881efb23bdf02cb48e7d881452989f44b24"
  evidence_refs:
    - ".agentplane/tasks/202612291141-2PFYBV/README.md"
    - ".agentplane/tasks/202612291141-2PFYBV/quality/20261229-114740051-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612291141-2PFYBV/quality/20261229-114740051-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612291141-2PFYBV/quality/20261229-114740051-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612291141-2PFYBV/blueprint/resolved-snapshot.json"
  findings:
    - "Tests cover stream replacement, capture, hidden health and identical frame and order output. The new observer runs separately during integrated load. The first hidden fixture lookup used an unregistered map slot and was corrected to assert invisibility on the roster actor."
commit:
  hash: "4d28b083630e487432fe2acd7080ecbd98a1a0bd"
  message: "🔧 2PFYBV code: use disclosed cards, contacts, capacity and radar for seat presentation"
comments:
  -
    author: "CODER"
    body: "Start: Read disclosed product masks, capacity, contacts, placement and radar inputs directly. Isolate display materialization, invalidate stale roster state, and test hidden state and identity changes."
  -
    author: "CODER"
    body: "Verified: Stage 07 passed 207 targeted Rust tests, source inventory and graphical checks. User requested one final integrated gate at 08."
events:
  -
    type: "status"
    at: "2026-12-29T11:41:03.343Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Read disclosed product masks, capacity, contacts, placement and radar inputs directly. Isolate display materialization, invalidate stale roster state, and test hidden state and identity changes."
  -
    type: "verify"
    at: "2026-12-29T11:47:38.673Z"
    author: "CODER"
    state: "ok"
    note: "Stage 07 passed 207 targeted Rust tests, source inventory and graphical checks. User requested one final integrated gate at 08."
  -
    type: "status"
    at: "2026-12-29T11:47:40.724Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Stage 07 passed 207 targeted Rust tests, source inventory and graphical checks. User requested one final integrated gate at 08."
doc_version: 3
doc_updated_at: "2026-12-29T11:47:40.725Z"
doc_updated_by: "CODER"
description: "Read disclosed product masks, capacity, contacts, placement and radar inputs directly. Isolate display materialization, invalidate stale roster state, and test hidden state and identity changes."
sections:
  Summary: |-
    Refactoring 07 stage 07 consume disclosed seat facts and bind identity

    Read disclosed product masks, capacity, contacts, placement and radar inputs directly. Isolate display materialization, invalidate stale roster state, and test hidden state and identity changes.
  Scope: |-
    - In scope: Read disclosed product masks, capacity, contacts, placement and radar inputs directly. Isolate display materialization, invalidate stale roster state, and test hidden state and identity changes.
    - Out of scope: unrelated refactors not required for "Refactoring 07 stage 07 consume disclosed seat facts and bind identity".
  Plan: "Read disclosed product masks, capacity, contacts, placement and radar inputs directly. Isolate display materialization, invalidate stale roster state, and test hidden state and identity changes. Follow stage 07 in docs/specs/refactoring-07.md and preserve both pinned contracts."
  Verify Steps: "User revised verification after stage 05. Run focused Rust tests for stage 07 including network, presentation and read-only query equivalence plus source inventory and graphical checks. Full campaign and network gates deferred to stage 08."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-29T11:47:38.673Z — VERIFY — ok

    By: CODER

    Note: Stage 07 passed 207 targeted Rust tests, source inventory and graphical checks. User requested one final integrated gate at 08.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T11:47:38.365Z, excerpt_hash=sha256:952cd27ff6a5bcb760e26907983abc5aa3328d246560aad0cea9b5464f9149b5

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291141-2PFYBV/blueprint/resolved-snapshot.json
    - old_digest: 092ea818ac2519d23c74dc3fd48a3881efb23bdf02cb48e7d881452989f44b24
    - current_digest: 092ea818ac2519d23c74dc3fd48a3881efb23bdf02cb48e7d881452989f44b24
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291141-2PFYBV

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612291141-2PFYBV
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
  Findings: "Command: cargo test --locked -p openburseg --lib -- --include-ignored world::network_tests presentation::live world::control scheduler::replay_tests and cargo check --locked -p openburseg --features graphical --bin openburseg. Result: pass. Evidence: Stage 07 passed 207 targeted Rust tests, source inventory and graphical checks. User requested one final integrated gate at 08. Focused checks recorded locally. No independent parity claim for this intermediate revision.. Scope: Tests cover stream replacement, capture, hidden health and identical frame and order output. The new observer runs separately during integrated load. The first hidden fixture lookup used an unregistered map slot and was corrected to assert invisibility on the roster actor."
id_source: "generated"
---
## Summary

Refactoring 07 stage 07 consume disclosed seat facts and bind identity

Read disclosed product masks, capacity, contacts, placement and radar inputs directly. Isolate display materialization, invalidate stale roster state, and test hidden state and identity changes.

## Scope

- In scope: Read disclosed product masks, capacity, contacts, placement and radar inputs directly. Isolate display materialization, invalidate stale roster state, and test hidden state and identity changes.
- Out of scope: unrelated refactors not required for "Refactoring 07 stage 07 consume disclosed seat facts and bind identity".

## Plan

Read disclosed product masks, capacity, contacts, placement and radar inputs directly. Isolate display materialization, invalidate stale roster state, and test hidden state and identity changes. Follow stage 07 in docs/specs/refactoring-07.md and preserve both pinned contracts.

## Verify Steps

User revised verification after stage 05. Run focused Rust tests for stage 07 including network, presentation and read-only query equivalence plus source inventory and graphical checks. Full campaign and network gates deferred to stage 08.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-29T11:47:38.673Z — VERIFY — ok

By: CODER

Note: Stage 07 passed 207 targeted Rust tests, source inventory and graphical checks. User requested one final integrated gate at 08.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T11:47:38.365Z, excerpt_hash=sha256:952cd27ff6a5bcb760e26907983abc5aa3328d246560aad0cea9b5464f9149b5

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291141-2PFYBV/blueprint/resolved-snapshot.json
- old_digest: 092ea818ac2519d23c74dc3fd48a3881efb23bdf02cb48e7d881452989f44b24
- current_digest: 092ea818ac2519d23c74dc3fd48a3881efb23bdf02cb48e7d881452989f44b24
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291141-2PFYBV

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612291141-2PFYBV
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

Command: cargo test --locked -p openburseg --lib -- --include-ignored world::network_tests presentation::live world::control scheduler::replay_tests and cargo check --locked -p openburseg --features graphical --bin openburseg. Result: pass. Evidence: Stage 07 passed 207 targeted Rust tests, source inventory and graphical checks. User requested one final integrated gate at 08. Focused checks recorded locally. No independent parity claim for this intermediate revision.. Scope: Tests cover stream replacement, capture, hidden health and identical frame and order output. The new observer runs separately during integrated load. The first hidden fixture lookup used an unregistered map slot and was corrected to assert invisibility on the roster actor.
