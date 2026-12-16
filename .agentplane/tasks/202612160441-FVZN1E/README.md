---
id: "202612160441-FVZN1E"
title: "Remove piece and congestion display limits"
result_summary: "remove sprite piece and screen band limits"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on:
  - "202612160441-7BN7BV"
  - "202612160441-E1SESV"
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T04:50:38.538Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T04:52:31.733Z"
  updated_by: "CODER"
  note: "cargo test --offline --locked --lib presentation::live passed 74 tests; world::scheduler passed 49. Crowded synthetic scenes emit beyond 80 pieces, preserve UI priority and let a previously skipped body complete its pulse. Repaints do not advance pulses. The pulse clock can now schedule sound for bodies beyond the old cutoff. The descriptor limits are tracked separately. cargo run --offline --locked -p openburseg-source-check and git diff --check passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T04:52:32.486Z"
  updated_by: "EVALUATOR"
  note: "remove sprite piece and screen band limits"
  evaluated_sha: "0d7448916387a4ae3ebb0efd75af1946c90ac84a"
  blueprint_digest: "d6f5f60872a8b19c0542127a2ea8bf7f2f6de8b3b7617be8258f2c9d07a63861"
  evidence_refs:
    - ".agentplane/tasks/202612160441-FVZN1E/README.md"
    - ".agentplane/tasks/202612160441-FVZN1E/quality/20261216-045232486-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160441-FVZN1E/quality/20261216-045232486-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160441-FVZN1E/quality/20261216-045232486-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160441-FVZN1E/blueprint/resolved-snapshot.json"
    - "src/presentation/live/descriptors.rs"
    - "0d7448916387a4ae3ebb0efd75af1946c90ac84a"
  findings:
    - "cargo test --offline --locked --lib presentation::live passed 74 tests; world::scheduler passed 49. Crowded synthetic scenes emit beyond 80 pieces, preserve UI priority and let a previously skipped body complete its pulse. Repaints do not advance pulses. The pulse clock can now schedule sound for bodies beyond the old cutoff. The descriptor limits are tracked separately. cargo run --offline --locked -p openburseg-source-check and git diff --check passed."
commit:
  hash: "0d7448916387a4ae3ebb0efd75af1946c90ac84a"
  message: "🧩 FVZN1E code: remove sprite piece and screen band limits"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: cargo test --offline --locked --lib presentation::live passed 74 tests; world::scheduler passed 49. Crowded synthetic scenes emit beyond 80 pieces, preserve UI priority and let a previously skipped body complete its pulse. Repaints do not advance pulses. The pulse clock can now schedule sound for bodies beyond the old cutoff. The descriptor limits are tracked separately. cargo run --offline --locked -p openburseg-source-check and git diff --check passed."
events:
  -
    type: "status"
    at: "2026-12-16T04:50:39.156Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T04:52:31.733Z"
    author: "CODER"
    state: "ok"
    note: "cargo test --offline --locked --lib presentation::live passed 74 tests; world::scheduler passed 49. Crowded synthetic scenes emit beyond 80 pieces, preserve UI priority and let a previously skipped body complete its pulse. Repaints do not advance pulses. The pulse clock can now schedule sound for bodies beyond the old cutoff. The descriptor limits are tracked separately. cargo run --offline --locked -p openburseg-source-check and git diff --check passed."
  -
    type: "status"
    at: "2026-12-16T04:52:35.544Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: cargo test --offline --locked --lib presentation::live passed 74 tests; world::scheduler passed 49. Crowded synthetic scenes emit beyond 80 pieces, preserve UI priority and let a previously skipped body complete its pulse. Repaints do not advance pulses. The pulse clock can now schedule sound for bodies beyond the old cutoff. The descriptor limits are tracked separately. cargo run --offline --locked -p openburseg-source-check and git diff --check passed."
doc_version: 3
doc_updated_at: "2026-12-16T04:52:35.545Z"
doc_updated_by: "CODER"
description: "Render beyond 80 pieces and eliminate hardware congestion suppression while preserving effects, pulses and UI priority."
sections:
  Summary: "Render beyond 80 pieces and eliminate hardware congestion suppression while preserving effects, pulses and UI priority."
  Scope: "src/presentation/live and tests. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Render beyond 80 pieces and eliminate hardware congestion suppression while preserving effects, pulses and UI priority."
  Verify Steps: |-
    1. Run cargo test --offline --locked --lib presentation::live. Check the acceptance behavior in Summary using synthetic data.
    2. Run git diff --check and review the scoped changes for extracted or ROM data.
  Verification: |-
    Pending implementation.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T04:52:31.733Z — VERIFY — ok

    By: CODER

    Note: cargo test --offline --locked --lib presentation::live passed 74 tests; world::scheduler passed 49. Crowded synthetic scenes emit beyond 80 pieces, preserve UI priority and let a previously skipped body complete its pulse. Repaints do not advance pulses. The pulse clock can now schedule sound for bodies beyond the old cutoff. The descriptor limits are tracked separately. cargo run --offline --locked -p openburseg-source-check and git diff --check passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T04:52:31.448Z, excerpt_hash=sha256:3cfe08db5d226ad41c30eb00237d4a1308f453289259d1705764e643f9e2e461

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-FVZN1E/blueprint/resolved-snapshot.json
    - old_digest: d6f5f60872a8b19c0542127a2ea8bf7f2f6de8b3b7617be8258f2c9d07a63861
    - current_digest: d6f5f60872a8b19c0542127a2ea8bf7f2f6de8b3b7617be8258f2c9d07a63861
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160441-FVZN1E

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160441-FVZN1E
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
    Evidence: cargo test --offline --locked --lib presentation::live passed 74 tests; world::scheduler passed 49. Crowded synthetic scenes emit beyond 80 pieces, preserve UI priority and let a previously skipped body complete its pulse. Repaints do not advance pulses. The pulse clock can now schedule sound for bodies beyond the old cutoff. The descriptor limits are tracked separately. cargo run --offline --locked -p openburseg-source-check and git diff --check passed.
    Scope: src/presentation/live/descriptors.rs, src/presentation/live/descriptors/tests.rs, src/presentation/live/frames.rs, src/presentation/live/frames/modal.rs, src/presentation/live/frames/tests.rs, src/presentation/live/modal.rs, src/presentation/live/projection.rs, src/world/scheduler/gameplay_tests/combat.rs
    No extracted or ROM data were added.
id_source: "generated"
---
## Summary

Render beyond 80 pieces and eliminate hardware congestion suppression while preserving effects, pulses and UI priority.

## Scope

src/presentation/live and tests. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Render beyond 80 pieces and eliminate hardware congestion suppression while preserving effects, pulses and UI priority.

## Verify Steps

1. Run cargo test --offline --locked --lib presentation::live. Check the acceptance behavior in Summary using synthetic data.
2. Run git diff --check and review the scoped changes for extracted or ROM data.

## Verification

Pending implementation.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T04:52:31.733Z — VERIFY — ok

By: CODER

Note: cargo test --offline --locked --lib presentation::live passed 74 tests; world::scheduler passed 49. Crowded synthetic scenes emit beyond 80 pieces, preserve UI priority and let a previously skipped body complete its pulse. Repaints do not advance pulses. The pulse clock can now schedule sound for bodies beyond the old cutoff. The descriptor limits are tracked separately. cargo run --offline --locked -p openburseg-source-check and git diff --check passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T04:52:31.448Z, excerpt_hash=sha256:3cfe08db5d226ad41c30eb00237d4a1308f453289259d1705764e643f9e2e461

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-FVZN1E/blueprint/resolved-snapshot.json
- old_digest: d6f5f60872a8b19c0542127a2ea8bf7f2f6de8b3b7617be8258f2c9d07a63861
- current_digest: d6f5f60872a8b19c0542127a2ea8bf7f2f6de8b3b7617be8258f2c9d07a63861
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160441-FVZN1E

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160441-FVZN1E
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
Evidence: cargo test --offline --locked --lib presentation::live passed 74 tests; world::scheduler passed 49. Crowded synthetic scenes emit beyond 80 pieces, preserve UI priority and let a previously skipped body complete its pulse. Repaints do not advance pulses. The pulse clock can now schedule sound for bodies beyond the old cutoff. The descriptor limits are tracked separately. cargo run --offline --locked -p openburseg-source-check and git diff --check passed.
Scope: src/presentation/live/descriptors.rs, src/presentation/live/descriptors/tests.rs, src/presentation/live/frames.rs, src/presentation/live/frames/modal.rs, src/presentation/live/frames/tests.rs, src/presentation/live/modal.rs, src/presentation/live/projection.rs, src/world/scheduler/gameplay_tests/combat.rs
No extracted or ROM data were added.
