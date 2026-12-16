---
id: "202612160441-XKPA8P"
title: "Avoid copying in-memory assets at startup"
result_summary: "borrow asset payloads during decoding"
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
  updated_at: "2026-12-16T04:52:47.318Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T04:54:48.886Z"
  updated_by: "CODER"
  note: "cargo test --offline --locked --lib assets and cargo test --offline --locked --workspace passed. A synthetic test verifies the decoded view points to the original allocation, owned reads remain independent, and path and size validation remain active. Eager startup validation remains in place. cargo run --offline --locked -p openburseg-source-check and git diff --check passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T04:54:49.630Z"
  updated_by: "EVALUATOR"
  note: "borrow asset payloads during decoding"
  evaluated_sha: "1295c5612248e30b7b7dee931d01722aae50fcc1"
  blueprint_digest: "0e3b7eefd0defce574eca89e22ba4ad5fe38523217e67bace895017a5880c419"
  evidence_refs:
    - ".agentplane/tasks/202612160441-XKPA8P/README.md"
    - ".agentplane/tasks/202612160441-XKPA8P/quality/20261216-045449630-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160441-XKPA8P/quality/20261216-045449630-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160441-XKPA8P/quality/20261216-045449630-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160441-XKPA8P/blueprint/resolved-snapshot.json"
    - "src/assets.rs"
    - "1295c5612248e30b7b7dee931d01722aae50fcc1"
  findings:
    - "cargo test --offline --locked --lib assets and cargo test --offline --locked --workspace passed. A synthetic test verifies the decoded view points to the original allocation, owned reads remain independent, and path and size validation remain active. Eager startup validation remains in place. cargo run --offline --locked -p openburseg-source-check and git diff --check passed."
commit:
  hash: "1295c5612248e30b7b7dee931d01722aae50fcc1"
  message: "🧩 XKPA8P code: borrow asset payloads during decoding"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: cargo test --offline --locked --lib assets and cargo test --offline --locked --workspace passed. A synthetic test verifies the decoded view points to the original allocation, owned reads remain independent, and path and size validation remain active. Eager startup validation remains in place. cargo run --offline --locked -p openburseg-source-check and git diff --check passed."
events:
  -
    type: "status"
    at: "2026-12-16T04:52:47.960Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T04:54:48.886Z"
    author: "CODER"
    state: "ok"
    note: "cargo test --offline --locked --lib assets and cargo test --offline --locked --workspace passed. A synthetic test verifies the decoded view points to the original allocation, owned reads remain independent, and path and size validation remain active. Eager startup validation remains in place. cargo run --offline --locked -p openburseg-source-check and git diff --check passed."
  -
    type: "status"
    at: "2026-12-16T04:54:52.662Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: cargo test --offline --locked --lib assets and cargo test --offline --locked --workspace passed. A synthetic test verifies the decoded view points to the original allocation, owned reads remain independent, and path and size validation remain active. Eager startup validation remains in place. cargo run --offline --locked -p openburseg-source-check and git diff --check passed."
doc_version: 3
doc_updated_at: "2026-12-16T04:54:52.662Z"
doc_updated_by: "CODER"
description: "Borrow memory pack payloads and keep eager validation and diagnostics."
sections:
  Summary: "Borrow memory pack payloads and keep eager validation and diagnostics."
  Scope: "src/assets.rs and asset decoding callers. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Borrow memory pack payloads and keep eager validation and diagnostics."
  Verify Steps: |-
    1. Run cargo test --offline --locked --lib assets; cargo test --offline --locked --workspace. Check the acceptance behavior in Summary using synthetic data.
    2. Run git diff --check and review the scoped changes for extracted or ROM data.
  Verification: |-
    Pending implementation.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T04:54:48.886Z — VERIFY — ok

    By: CODER

    Note: cargo test --offline --locked --lib assets and cargo test --offline --locked --workspace passed. A synthetic test verifies the decoded view points to the original allocation, owned reads remain independent, and path and size validation remain active. Eager startup validation remains in place. cargo run --offline --locked -p openburseg-source-check and git diff --check passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T04:54:48.620Z, excerpt_hash=sha256:7998a2244fd3ec66cfa430b4f8d9a8abf5bf843ad345eba2181157d737fb1663

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-XKPA8P/blueprint/resolved-snapshot.json
    - old_digest: 0e3b7eefd0defce574eca89e22ba4ad5fe38523217e67bace895017a5880c419
    - current_digest: 0e3b7eefd0defce574eca89e22ba4ad5fe38523217e67bace895017a5880c419
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160441-XKPA8P

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160441-XKPA8P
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
    Evidence: cargo test --offline --locked --lib assets and cargo test --offline --locked --workspace passed. A synthetic test verifies the decoded view points to the original allocation, owned reads remain independent, and path and size validation remain active. Eager startup validation remains in place. cargo run --offline --locked -p openburseg-source-check and git diff --check passed.
    Scope: src/assets.rs, src/audio.rs, src/audio/maps.rs, src/battlefield.rs, src/campaign.rs, src/campaign/briefing/art.rs, src/catalog/panel.rs, src/mission.rs, src/mission/tests.rs, src/presentation/live/assets.rs, src/screens.rs, src/tutorial.rs, src/world/geometry.rs, src/world/radar.rs, src/world/rules.rs
    No extracted or ROM data were added.
id_source: "generated"
---
## Summary

Borrow memory pack payloads and keep eager validation and diagnostics.

## Scope

src/assets.rs and asset decoding callers. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Borrow memory pack payloads and keep eager validation and diagnostics.

## Verify Steps

1. Run cargo test --offline --locked --lib assets; cargo test --offline --locked --workspace. Check the acceptance behavior in Summary using synthetic data.
2. Run git diff --check and review the scoped changes for extracted or ROM data.

## Verification

Pending implementation.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T04:54:48.886Z — VERIFY — ok

By: CODER

Note: cargo test --offline --locked --lib assets and cargo test --offline --locked --workspace passed. A synthetic test verifies the decoded view points to the original allocation, owned reads remain independent, and path and size validation remain active. Eager startup validation remains in place. cargo run --offline --locked -p openburseg-source-check and git diff --check passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T04:54:48.620Z, excerpt_hash=sha256:7998a2244fd3ec66cfa430b4f8d9a8abf5bf843ad345eba2181157d737fb1663

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-XKPA8P/blueprint/resolved-snapshot.json
- old_digest: 0e3b7eefd0defce574eca89e22ba4ad5fe38523217e67bace895017a5880c419
- current_digest: 0e3b7eefd0defce574eca89e22ba4ad5fe38523217e67bace895017a5880c419
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160441-XKPA8P

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160441-XKPA8P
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
Evidence: cargo test --offline --locked --lib assets and cargo test --offline --locked --workspace passed. A synthetic test verifies the decoded view points to the original allocation, owned reads remain independent, and path and size validation remain active. Eager startup validation remains in place. cargo run --offline --locked -p openburseg-source-check and git diff --check passed.
Scope: src/assets.rs, src/audio.rs, src/audio/maps.rs, src/battlefield.rs, src/campaign.rs, src/campaign/briefing/art.rs, src/catalog/panel.rs, src/mission.rs, src/mission/tests.rs, src/presentation/live/assets.rs, src/screens.rs, src/tutorial.rs, src/world/geometry.rs, src/world/radar.rs, src/world/rules.rs
No extracted or ROM data were added.
