---
id: "202612291137-YGJPJX"
title: "Refactoring 07 stage 06 introduce read-only battlefield queries"
result_summary: "read campaign cards, placement and radar from immutable queries"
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
  updated_at: "2026-12-29T11:37:37.059Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-29T11:40:47.701Z"
  updated_by: "CODER"
  note: "Stage 06 passed 205 targeted Rust tests, source inventory and graphical checks. User requested one final integrated gate at 08."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-29T11:40:48.812Z"
  updated_by: "EVALUATOR"
  note: "Stage 06 passed 205 targeted Rust tests, source inventory and graphical checks. User requested one final integrated gate at 08."
  evaluated_sha: "868fdb2b6a5ffa03cad7b6c8cb1b2fa6a95bcfe2"
  blueprint_digest: "8f5fe0fc811a14a8478b0107643f00b08e48722f4a6edfa813734ff62987a21b"
  evidence_refs:
    - ".agentplane/tasks/202612291137-YGJPJX/README.md"
    - ".agentplane/tasks/202612291137-YGJPJX/quality/20261229-114048812-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612291137-YGJPJX/quality/20261229-114048812-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612291137-YGJPJX/quality/20261229-114048812-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612291137-YGJPJX/blueprint/resolved-snapshot.json"
  findings:
    - "Compared original and new signed cards and radar ownership, placement corners, capacity, repeated serialized world bytes and sounds. Source documentation corrected and targeted checks rerun. Full comparison deferred to 08 by user."
commit:
  hash: "868fdb2b6a5ffa03cad7b6c8cb1b2fa6a95bcfe2"
  message: "🔧 YGJPJX code: read campaign cards, placement and radar from immutable queries"
comments:
  -
    author: "CODER"
    body: "Start: Introduce immutable panel, capacity, placement, cursor and radar facts backed by campaign state. Compare repeated reads to the previous renderer inputs and serialized state."
  -
    author: "CODER"
    body: "Verified: Stage 06 passed 205 targeted Rust tests, source inventory and graphical checks. User requested one final integrated gate at 08."
events:
  -
    type: "status"
    at: "2026-12-29T11:37:38.874Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Introduce immutable panel, capacity, placement, cursor and radar facts backed by campaign state. Compare repeated reads to the previous renderer inputs and serialized state."
  -
    type: "verify"
    at: "2026-12-29T11:40:47.701Z"
    author: "CODER"
    state: "ok"
    note: "Stage 06 passed 205 targeted Rust tests, source inventory and graphical checks. User requested one final integrated gate at 08."
  -
    type: "status"
    at: "2026-12-29T11:40:49.368Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Stage 06 passed 205 targeted Rust tests, source inventory and graphical checks. User requested one final integrated gate at 08."
doc_version: 3
doc_updated_at: "2026-12-29T11:40:49.369Z"
doc_updated_by: "CODER"
description: "Introduce immutable panel, capacity, placement, cursor and radar facts backed by campaign state. Compare repeated reads to the previous renderer inputs and serialized state."
sections:
  Summary: |-
    Refactoring 07 stage 06 introduce read-only battlefield queries

    Introduce immutable panel, capacity, placement, cursor and radar facts backed by campaign state. Compare repeated reads to the previous renderer inputs and serialized state.
  Scope: |-
    - In scope: Introduce immutable panel, capacity, placement, cursor and radar facts backed by campaign state. Compare repeated reads to the previous renderer inputs and serialized state.
    - Out of scope: unrelated refactors not required for "Refactoring 07 stage 06 introduce read-only battlefield queries".
  Plan: "Introduce immutable panel, capacity, placement, cursor and radar facts backed by campaign state. Compare repeated reads to the previous renderer inputs and serialized state. Follow stage 06 in docs/specs/refactoring-07.md and preserve both pinned contracts."
  Verify Steps: "User revised verification after stage 05. Run focused Rust tests for stage 06 including network, presentation and read-only query equivalence plus source inventory and graphical checks. Full campaign and network gates deferred to stage 08."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-29T11:40:47.701Z — VERIFY — ok

    By: CODER

    Note: Stage 06 passed 205 targeted Rust tests, source inventory and graphical checks. User requested one final integrated gate at 08.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T11:40:47.429Z, excerpt_hash=sha256:68c2947a65476b3c8394103b0e584ae38b73e379df1f4f2b40ea095be89a30b8

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291137-YGJPJX/blueprint/resolved-snapshot.json
    - old_digest: 8f5fe0fc811a14a8478b0107643f00b08e48722f4a6edfa813734ff62987a21b
    - current_digest: 8f5fe0fc811a14a8478b0107643f00b08e48722f4a6edfa813734ff62987a21b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291137-YGJPJX

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612291137-YGJPJX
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
  Findings: "Command: cargo test --locked -p openburseg --lib -- --include-ignored world::network_tests presentation::live world::control scheduler::replay_tests and cargo check --locked -p openburseg --features graphical --bin openburseg. Result: pass. Evidence: Stage 06 passed 205 targeted Rust tests, source inventory and graphical checks. User requested one final integrated gate at 08. Focused checks recorded locally. No independent parity claim for this intermediate revision.. Scope: Compared original and new signed cards and radar ownership, placement corners, capacity, repeated serialized world bytes and sounds. Source documentation corrected and targeted checks rerun. Full comparison deferred to 08 by user."
id_source: "generated"
---
## Summary

Refactoring 07 stage 06 introduce read-only battlefield queries

Introduce immutable panel, capacity, placement, cursor and radar facts backed by campaign state. Compare repeated reads to the previous renderer inputs and serialized state.

## Scope

- In scope: Introduce immutable panel, capacity, placement, cursor and radar facts backed by campaign state. Compare repeated reads to the previous renderer inputs and serialized state.
- Out of scope: unrelated refactors not required for "Refactoring 07 stage 06 introduce read-only battlefield queries".

## Plan

Introduce immutable panel, capacity, placement, cursor and radar facts backed by campaign state. Compare repeated reads to the previous renderer inputs and serialized state. Follow stage 06 in docs/specs/refactoring-07.md and preserve both pinned contracts.

## Verify Steps

User revised verification after stage 05. Run focused Rust tests for stage 06 including network, presentation and read-only query equivalence plus source inventory and graphical checks. Full campaign and network gates deferred to stage 08.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-29T11:40:47.701Z — VERIFY — ok

By: CODER

Note: Stage 06 passed 205 targeted Rust tests, source inventory and graphical checks. User requested one final integrated gate at 08.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T11:40:47.429Z, excerpt_hash=sha256:68c2947a65476b3c8394103b0e584ae38b73e379df1f4f2b40ea095be89a30b8

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291137-YGJPJX/blueprint/resolved-snapshot.json
- old_digest: 8f5fe0fc811a14a8478b0107643f00b08e48722f4a6edfa813734ff62987a21b
- current_digest: 8f5fe0fc811a14a8478b0107643f00b08e48722f4a6edfa813734ff62987a21b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291137-YGJPJX

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612291137-YGJPJX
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

Command: cargo test --locked -p openburseg --lib -- --include-ignored world::network_tests presentation::live world::control scheduler::replay_tests and cargo check --locked -p openburseg --features graphical --bin openburseg. Result: pass. Evidence: Stage 06 passed 205 targeted Rust tests, source inventory and graphical checks. User requested one final integrated gate at 08. Focused checks recorded locally. No independent parity claim for this intermediate revision.. Scope: Compared original and new signed cards and radar ownership, placement corners, capacity, repeated serialized world bytes and sounds. Source documentation corrected and targeted checks rerun. Full comparison deferred to 08 by user.
