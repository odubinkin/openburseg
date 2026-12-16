---
id: "202612160441-5RRVMF"
title: "Create a synthetic mission replay baseline"
result_summary: "add a synthetic replay baseline"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T04:41:43.251Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T04:45:16.017Z"
  updated_by: "CODER"
  note: "cargo test --offline --locked --lib synthetic_mission_replay -- --nocapture passed. Two 120-tick traces agree on gameplay, sound commands and twelve raster hashes. cargo test --offline --locked --lib presentation::live passed 75 tests with one local-asset test ignored. git diff --check passed. This short native replay does not establish long-run or browser timings."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T04:45:16.773Z"
  updated_by: "EVALUATOR"
  note: "add a synthetic replay baseline"
  evaluated_sha: "4f4ca1b6bd912d45a233fe37a7b49253009b18f0"
  blueprint_digest: "bbdc2d1f58f932555988457a4726f77b9204e1b079eccf2fb9544bd0a83394ad"
  evidence_refs:
    - ".agentplane/tasks/202612160441-5RRVMF/README.md"
    - ".agentplane/tasks/202612160441-5RRVMF/quality/20261216-044516773-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160441-5RRVMF/quality/20261216-044516773-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160441-5RRVMF/quality/20261216-044516773-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160441-5RRVMF/blueprint/resolved-snapshot.json"
    - "src/world/scheduler.rs"
    - "4f4ca1b6bd912d45a233fe37a7b49253009b18f0"
  findings:
    - "cargo test --offline --locked --lib synthetic_mission_replay -- --nocapture passed. Two 120-tick traces agree on gameplay, sound commands and twelve raster hashes. cargo test --offline --locked --lib presentation::live passed 75 tests with one local-asset test ignored. git diff --check passed. This short native replay does not establish long-run or browser timings."
commit:
  hash: "4f4ca1b6bd912d45a233fe37a7b49253009b18f0"
  message: "🧩 5RRVMF code: add a synthetic replay baseline"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: cargo test --offline --locked --lib synthetic_mission_replay -- --nocapture passed. Two 120-tick traces agree on gameplay, sound commands and twelve raster hashes. cargo test --offline --locked --lib presentation::live passed 75 tests with one local-asset test ignored. git diff --check passed. This short native replay does not establish long-run or browser timings."
events:
  -
    type: "status"
    at: "2026-12-16T04:41:46.559Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T04:45:16.017Z"
    author: "CODER"
    state: "ok"
    note: "cargo test --offline --locked --lib synthetic_mission_replay -- --nocapture passed. Two 120-tick traces agree on gameplay, sound commands and twelve raster hashes. cargo test --offline --locked --lib presentation::live passed 75 tests with one local-asset test ignored. git diff --check passed. This short native replay does not establish long-run or browser timings."
  -
    type: "status"
    at: "2026-12-16T04:45:19.785Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: cargo test --offline --locked --lib synthetic_mission_replay -- --nocapture passed. Two 120-tick traces agree on gameplay, sound commands and twelve raster hashes. cargo test --offline --locked --lib presentation::live passed 75 tests with one local-asset test ignored. git diff --check passed. This short native replay does not establish long-run or browser timings."
doc_version: 3
doc_updated_at: "2026-12-16T04:45:19.786Z"
doc_updated_by: "CODER"
description: "Add deterministic synthetic inputs and trace checkpoints, frame and audio observations, and a reusable measurement path."
sections:
  Summary: "Add deterministic synthetic inputs and trace checkpoints, frame and audio observations, and a reusable measurement path."
  Scope: "src/world/scheduler and synthetic fixtures. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Add deterministic synthetic inputs and trace checkpoints, frame and audio observations, and a reusable measurement path."
  Verify Steps: |-
    1. Run cargo test --offline --locked --lib synthetic_mission_replay. Check the acceptance behavior in Summary using synthetic data.
    2. Run git diff --check and review the scoped changes for extracted or ROM data.
  Verification: |-
    Pending implementation.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T04:45:16.017Z — VERIFY — ok

    By: CODER

    Note: cargo test --offline --locked --lib synthetic_mission_replay -- --nocapture passed. Two 120-tick traces agree on gameplay, sound commands and twelve raster hashes. cargo test --offline --locked --lib presentation::live passed 75 tests with one local-asset test ignored. git diff --check passed. This short native replay does not establish long-run or browser timings.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T04:45:15.760Z, excerpt_hash=sha256:8537e79d072306cd4c4838ffd5448f3bd2a57ea3c61d1a92e02d1dd305ff8439

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-5RRVMF/blueprint/resolved-snapshot.json
    - old_digest: bbdc2d1f58f932555988457a4726f77b9204e1b079eccf2fb9544bd0a83394ad
    - current_digest: bbdc2d1f58f932555988457a4726f77b9204e1b079eccf2fb9544bd0a83394ad
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160441-5RRVMF

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160441-5RRVMF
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
    Evidence: cargo test --offline --locked --lib synthetic_mission_replay -- --nocapture passed. Two 120-tick traces agree on gameplay, sound commands and twelve raster hashes. cargo test --offline --locked --lib presentation::live passed 75 tests with one local-asset test ignored. git diff --check passed. This short native replay does not establish long-run or browser timings.
    Scope: src/world/scheduler.rs, src/world/scheduler/replay_tests.rs, src/presentation/live/assets.rs
    No extracted or ROM data were added.
id_source: "generated"
---
## Summary

Add deterministic synthetic inputs and trace checkpoints, frame and audio observations, and a reusable measurement path.

## Scope

src/world/scheduler and synthetic fixtures. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Add deterministic synthetic inputs and trace checkpoints, frame and audio observations, and a reusable measurement path.

## Verify Steps

1. Run cargo test --offline --locked --lib synthetic_mission_replay. Check the acceptance behavior in Summary using synthetic data.
2. Run git diff --check and review the scoped changes for extracted or ROM data.

## Verification

Pending implementation.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T04:45:16.017Z — VERIFY — ok

By: CODER

Note: cargo test --offline --locked --lib synthetic_mission_replay -- --nocapture passed. Two 120-tick traces agree on gameplay, sound commands and twelve raster hashes. cargo test --offline --locked --lib presentation::live passed 75 tests with one local-asset test ignored. git diff --check passed. This short native replay does not establish long-run or browser timings.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T04:45:15.760Z, excerpt_hash=sha256:8537e79d072306cd4c4838ffd5448f3bd2a57ea3c61d1a92e02d1dd305ff8439

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-5RRVMF/blueprint/resolved-snapshot.json
- old_digest: bbdc2d1f58f932555988457a4726f77b9204e1b079eccf2fb9544bd0a83394ad
- current_digest: bbdc2d1f58f932555988457a4726f77b9204e1b079eccf2fb9544bd0a83394ad
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160441-5RRVMF

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160441-5RRVMF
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
Evidence: cargo test --offline --locked --lib synthetic_mission_replay -- --nocapture passed. Two 120-tick traces agree on gameplay, sound commands and twelve raster hashes. cargo test --offline --locked --lib presentation::live passed 75 tests with one local-asset test ignored. git diff --check passed. This short native replay does not establish long-run or browser timings.
Scope: src/world/scheduler.rs, src/world/scheduler/replay_tests.rs, src/presentation/live/assets.rs
No extracted or ROM data were added.
