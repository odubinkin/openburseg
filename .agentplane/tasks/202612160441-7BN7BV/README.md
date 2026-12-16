---
id: "202612160441-7BN7BV"
title: "Reuse unchanged battlefield raster and texture"
result_summary: "reuse unchanged battlefield pictures and pixel masks"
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
  updated_at: "2026-12-16T04:47:22.913Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T04:50:00.676Z"
  updated_by: "CODER"
  note: "cargo test --offline --locked --lib presentation::live passed 76 tests with one local-asset test ignored. The synthetic cache test checks 10 draws, changed pixels and an overwritten texture. cargo test --offline --locked -p openburseg --features graphical --bin openburseg passed 15 tests with 63 environment-dependent cases ignored. cargo run --offline --locked -p openburseg-source-check and git diff --check passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T04:50:01.427Z"
  updated_by: "EVALUATOR"
  note: "reuse unchanged battlefield pictures and pixel masks"
  evaluated_sha: "be234bc6942d83fc1d159dba316cb7cf98b702a7"
  blueprint_digest: "9b75f3c882c38b0318629fab0141c931bd7e05fe91d3e571d9cf48ef3f285033"
  evidence_refs:
    - ".agentplane/tasks/202612160441-7BN7BV/README.md"
    - ".agentplane/tasks/202612160441-7BN7BV/quality/20261216-045001427-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160441-7BN7BV/quality/20261216-045001427-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160441-7BN7BV/quality/20261216-045001427-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160441-7BN7BV/blueprint/resolved-snapshot.json"
    - "src/bin/host/gameplay.rs"
    - "be234bc6942d83fc1d159dba316cb7cf98b702a7"
  findings:
    - "cargo test --offline --locked --lib presentation::live passed 76 tests with one local-asset test ignored. The synthetic cache test checks 10 draws, changed pixels and an overwritten texture. cargo test --offline --locked -p openburseg --features graphical --bin openburseg passed 15 tests with 63 environment-dependent cases ignored. cargo run --offline --locked -p openburseg-source-check and git diff --check passed."
commit:
  hash: "be234bc6942d83fc1d159dba316cb7cf98b702a7"
  message: "🧩 7BN7BV code: reuse unchanged battlefield pictures and pixel masks"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: cargo test --offline --locked --lib presentation::live passed 76 tests with one local-asset test ignored. The synthetic cache test checks 10 draws, changed pixels and an overwritten texture. cargo test --offline --locked -p openburseg --features graphical --bin openburseg passed 15 tests with 63 environment-dependent cases ignored. cargo run --offline --locked -p openburseg-source-check and git diff --check passed."
events:
  -
    type: "status"
    at: "2026-12-16T04:47:23.541Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T04:50:00.676Z"
    author: "CODER"
    state: "ok"
    note: "cargo test --offline --locked --lib presentation::live passed 76 tests with one local-asset test ignored. The synthetic cache test checks 10 draws, changed pixels and an overwritten texture. cargo test --offline --locked -p openburseg --features graphical --bin openburseg passed 15 tests with 63 environment-dependent cases ignored. cargo run --offline --locked -p openburseg-source-check and git diff --check passed."
  -
    type: "status"
    at: "2026-12-16T04:50:04.486Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: cargo test --offline --locked --lib presentation::live passed 76 tests with one local-asset test ignored. The synthetic cache test checks 10 draws, changed pixels and an overwritten texture. cargo test --offline --locked -p openburseg --features graphical --bin openburseg passed 15 tests with 63 environment-dependent cases ignored. cargo run --offline --locked -p openburseg-source-check and git diff --check passed."
doc_version: 3
doc_updated_at: "2026-12-16T04:50:04.487Z"
doc_updated_by: "CODER"
description: "Reuse raster scratch and invalidate cached output when the actual displayed publication or texture changes."
sections:
  Summary: "Reuse raster scratch and invalidate cached output when the actual displayed publication or texture changes."
  Scope: "src/presentation/live and src/bin/host. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Reuse raster scratch and invalidate cached output when the actual displayed publication or texture changes."
  Verify Steps: |-
    1. Run cargo test --offline --locked --lib presentation::live; cargo test --offline --locked -p openburseg --features graphical --bin openburseg. Check the acceptance behavior in Summary using synthetic data.
    2. Run git diff --check and review the scoped changes for extracted or ROM data.
  Verification: |-
    Pending implementation.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T04:50:00.676Z — VERIFY — ok

    By: CODER

    Note: cargo test --offline --locked --lib presentation::live passed 76 tests with one local-asset test ignored. The synthetic cache test checks 10 draws, changed pixels and an overwritten texture. cargo test --offline --locked -p openburseg --features graphical --bin openburseg passed 15 tests with 63 environment-dependent cases ignored. cargo run --offline --locked -p openburseg-source-check and git diff --check passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T04:50:00.397Z, excerpt_hash=sha256:4a9d25136e02b71ae9829ff5b25106ed4be1ab37fc28befdacc865e71ca32640

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-7BN7BV/blueprint/resolved-snapshot.json
    - old_digest: 9b75f3c882c38b0318629fab0141c931bd7e05fe91d3e571d9cf48ef3f285033
    - current_digest: 9b75f3c882c38b0318629fab0141c931bd7e05fe91d3e571d9cf48ef3f285033
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160441-7BN7BV

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160441-7BN7BV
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
    Evidence: cargo test --offline --locked --lib presentation::live passed 76 tests with one local-asset test ignored. The synthetic cache test checks 10 draws, changed pixels and an overwritten texture. cargo test --offline --locked -p openburseg --features graphical --bin openburseg passed 15 tests with 63 environment-dependent cases ignored. cargo run --offline --locked -p openburseg-source-check and git diff --check passed.
    Scope: src/bin/host/gameplay.rs, src/bin/host/mod.rs, src/presentation/live.rs, src/presentation/live/frames.rs, src/presentation/live/render.rs, src/presentation/live/frames/tests.rs, src/presentation/live/frames/tests/paint_cache.rs
    No extracted or ROM data were added.
id_source: "generated"
---
## Summary

Reuse raster scratch and invalidate cached output when the actual displayed publication or texture changes.

## Scope

src/presentation/live and src/bin/host. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Reuse raster scratch and invalidate cached output when the actual displayed publication or texture changes.

## Verify Steps

1. Run cargo test --offline --locked --lib presentation::live; cargo test --offline --locked -p openburseg --features graphical --bin openburseg. Check the acceptance behavior in Summary using synthetic data.
2. Run git diff --check and review the scoped changes for extracted or ROM data.

## Verification

Pending implementation.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T04:50:00.676Z — VERIFY — ok

By: CODER

Note: cargo test --offline --locked --lib presentation::live passed 76 tests with one local-asset test ignored. The synthetic cache test checks 10 draws, changed pixels and an overwritten texture. cargo test --offline --locked -p openburseg --features graphical --bin openburseg passed 15 tests with 63 environment-dependent cases ignored. cargo run --offline --locked -p openburseg-source-check and git diff --check passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T04:50:00.397Z, excerpt_hash=sha256:4a9d25136e02b71ae9829ff5b25106ed4be1ab37fc28befdacc865e71ca32640

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-7BN7BV/blueprint/resolved-snapshot.json
- old_digest: 9b75f3c882c38b0318629fab0141c931bd7e05fe91d3e571d9cf48ef3f285033
- current_digest: 9b75f3c882c38b0318629fab0141c931bd7e05fe91d3e571d9cf48ef3f285033
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160441-7BN7BV

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160441-7BN7BV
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
Evidence: cargo test --offline --locked --lib presentation::live passed 76 tests with one local-asset test ignored. The synthetic cache test checks 10 draws, changed pixels and an overwritten texture. cargo test --offline --locked -p openburseg --features graphical --bin openburseg passed 15 tests with 63 environment-dependent cases ignored. cargo run --offline --locked -p openburseg-source-check and git diff --check passed.
Scope: src/bin/host/gameplay.rs, src/bin/host/mod.rs, src/presentation/live.rs, src/presentation/live/frames.rs, src/presentation/live/render.rs, src/presentation/live/frames/tests.rs, src/presentation/live/frames/tests/paint_cache.rs
No extracted or ROM data were added.
