---
id: "202612160441-AKSQJD"
title: "Eliminate nested team world snapshots"
result_summary: "avoid a nested team world snapshot"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on:
  - "202612160441-5RRVMF"
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T04:45:25.665Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T04:46:31.923Z"
  updated_by: "CODER"
  note: "cargo test --offline --locked --lib world::scheduler passed 49 tests (16 requiring local resources ignored). The generated TEAM wait fails at its callback, preserves the VM and RNG, and resumes without replaying fields. cargo test --offline --locked --lib world::teams passed 12 tests. git diff --check passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T04:46:32.663Z"
  updated_by: "EVALUATOR"
  note: "avoid a nested team world snapshot"
  evaluated_sha: "a10ae27b530ca5849dceec0ef7c57bd7aca6d25d"
  blueprint_digest: "c98ffa6ca3beebff39a1886a97c317abc0d3b1f4812fb4127ad4634112b43f26"
  evidence_refs:
    - ".agentplane/tasks/202612160441-AKSQJD/README.md"
    - ".agentplane/tasks/202612160441-AKSQJD/quality/20261216-044632663-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160441-AKSQJD/quality/20261216-044632663-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160441-AKSQJD/quality/20261216-044632663-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160441-AKSQJD/blueprint/resolved-snapshot.json"
    - "src/world/teams.rs"
    - "a10ae27b530ca5849dceec0ef7c57bd7aca6d25d"
  findings:
    - "cargo test --offline --locked --lib world::scheduler passed 49 tests (16 requiring local resources ignored). The generated TEAM wait fails at its callback, preserves the VM and RNG, and resumes without replaying fields. cargo test --offline --locked --lib world::teams passed 12 tests. git diff --check passed."
commit:
  hash: "a10ae27b530ca5849dceec0ef7c57bd7aca6d25d"
  message: "🧩 AKSQJD code: avoid a nested team world snapshot"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: cargo test --offline --locked --lib world::scheduler passed 49 tests (16 requiring local resources ignored). The generated TEAM wait fails at its callback, preserves the VM and RNG, and resumes without replaying fields. cargo test --offline --locked --lib world::teams passed 12 tests. git diff --check passed."
events:
  -
    type: "status"
    at: "2026-12-16T04:45:26.290Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T04:46:31.923Z"
    author: "CODER"
    state: "ok"
    note: "cargo test --offline --locked --lib world::scheduler passed 49 tests (16 requiring local resources ignored). The generated TEAM wait fails at its callback, preserves the VM and RNG, and resumes without replaying fields. cargo test --offline --locked --lib world::teams passed 12 tests. git diff --check passed."
  -
    type: "status"
    at: "2026-12-16T04:46:35.715Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: cargo test --offline --locked --lib world::scheduler passed 49 tests (16 requiring local resources ignored). The generated TEAM wait fails at its callback, preserves the VM and RNG, and resumes without replaying fields. cargo test --offline --locked --lib world::teams passed 12 tests. git diff --check passed."
doc_version: 3
doc_updated_at: "2026-12-16T04:46:35.715Z"
doc_updated_by: "CODER"
description: "Run team scripts inside the scheduler transaction while keeping the standalone transactional API and callback state exchange."
sections:
  Summary: "Run team scripts inside the scheduler transaction while keeping the standalone transactional API and callback state exchange."
  Scope: "src/world/teams.rs and src/world/scheduler. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Run team scripts inside the scheduler transaction while keeping the standalone transactional API and callback state exchange."
  Verify Steps: |-
    1. Run cargo test --offline --locked --lib world::scheduler; cargo test --offline --locked --lib world::teams. Check the acceptance behavior in Summary using synthetic data.
    2. Run git diff --check and review the scoped changes for extracted or ROM data.
  Verification: |-
    Pending implementation.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T04:46:31.923Z — VERIFY — ok

    By: CODER

    Note: cargo test --offline --locked --lib world::scheduler passed 49 tests (16 requiring local resources ignored). The generated TEAM wait fails at its callback, preserves the VM and RNG, and resumes without replaying fields. cargo test --offline --locked --lib world::teams passed 12 tests. git diff --check passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T04:46:31.640Z, excerpt_hash=sha256:a0a58d2efc8fb442d09456e127a08ef35f3a9ef4b47486110f4ba0b8fe47929d

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-AKSQJD/blueprint/resolved-snapshot.json
    - old_digest: c98ffa6ca3beebff39a1886a97c317abc0d3b1f4812fb4127ad4634112b43f26
    - current_digest: c98ffa6ca3beebff39a1886a97c317abc0d3b1f4812fb4127ad4634112b43f26
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160441-AKSQJD

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160441-AKSQJD
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the implementation commit for this task and rerun the affected verification."
  Findings: |-
    Result: pass
    Evidence: cargo test --offline --locked --lib world::scheduler passed 49 tests (16 requiring local resources ignored). The generated TEAM wait fails at its callback, preserves the VM and RNG, and resumes without replaying fields. cargo test --offline --locked --lib world::teams passed 12 tests. git diff --check passed.
    Scope: src/world/teams.rs, src/world/scheduler/frame.rs, src/world/scheduler/gameplay_tests/resumption.rs
    No extracted or ROM data were added.
id_source: "generated"
---
## Summary

Run team scripts inside the scheduler transaction while keeping the standalone transactional API and callback state exchange.

## Scope

src/world/teams.rs and src/world/scheduler. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Run team scripts inside the scheduler transaction while keeping the standalone transactional API and callback state exchange.

## Verify Steps

1. Run cargo test --offline --locked --lib world::scheduler; cargo test --offline --locked --lib world::teams. Check the acceptance behavior in Summary using synthetic data.
2. Run git diff --check and review the scoped changes for extracted or ROM data.

## Verification

Pending implementation.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T04:46:31.923Z — VERIFY — ok

By: CODER

Note: cargo test --offline --locked --lib world::scheduler passed 49 tests (16 requiring local resources ignored). The generated TEAM wait fails at its callback, preserves the VM and RNG, and resumes without replaying fields. cargo test --offline --locked --lib world::teams passed 12 tests. git diff --check passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T04:46:31.640Z, excerpt_hash=sha256:a0a58d2efc8fb442d09456e127a08ef35f3a9ef4b47486110f4ba0b8fe47929d

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-AKSQJD/blueprint/resolved-snapshot.json
- old_digest: c98ffa6ca3beebff39a1886a97c317abc0d3b1f4812fb4127ad4634112b43f26
- current_digest: c98ffa6ca3beebff39a1886a97c317abc0d3b1f4812fb4127ad4634112b43f26
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160441-AKSQJD

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160441-AKSQJD
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the implementation commit for this task and rerun the affected verification.

## Findings

Result: pass
Evidence: cargo test --offline --locked --lib world::scheduler passed 49 tests (16 requiring local resources ignored). The generated TEAM wait fails at its callback, preserves the VM and RNG, and resumes without replaying fields. cargo test --offline --locked --lib world::teams passed 12 tests. git diff --check passed.
Scope: src/world/teams.rs, src/world/scheduler/frame.rs, src/world/scheduler/gameplay_tests/resumption.rs
No extracted or ROM data were added.
