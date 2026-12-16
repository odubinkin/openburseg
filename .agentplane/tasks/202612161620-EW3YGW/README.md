---
id: "202612161620-EW3YGW"
title: "Autosave the start of the next campaign mission after victory"
result_summary: "Autosaved and restored the next campaign mission after victory"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
blueprint_request: "code.direct"
verify:
  - "cargo run --offline --locked -p openburseg-source-check"
  - "cargo test --offline --locked -p openburseg --features graphical --bin openburseg"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T16:23:17.751Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T16:31:56.127Z"
  updated_by: "CODER"
  note: "Passed 32 host tests, two codec tests, the opt-in deployment test, WASM compilation and source check."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T16:33:14.226Z"
  updated_by: "EVALUATOR"
  note: "Campaign checkpoints open the next briefing and preserve the manual save format."
  evaluated_sha: "b0980a31d95a046fc9f05cf223f810d94b225708"
  blueprint_digest: "ec0d729ba10539cbcc48004cbcbeff5e45879e1ff6079d3a7e7fb39d266b02d7"
  evidence_refs:
    - ".agentplane/tasks/202612161620-EW3YGW/README.md"
    - ".agentplane/tasks/202612161620-EW3YGW/quality/20261216-163314226-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161620-EW3YGW/quality/20261216-163314226-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161620-EW3YGW/quality/20261216-163314226-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161620-EW3YGW/blueprint/resolved-snapshot.json"
    - "2c271b4e12f2216df92a3213b0a6b515706ff24c"
    - "target/EW3YGW-host.log"
    - "target/EW3YGW-deploy.log"
    - "target/EW3YGW-codec.log"
  findings:
    - "A checkpoint was stored on victory, defeat and finale left storage unchanged, and loading a checkpoint deployed the next mission."
commit:
  hash: "b0980a31d95a046fc9f05cf223f810d94b225708"
  message: "🧩 EW3YGW task: record campaign autosave verification"
comments:
  -
    author: "CODER"
    body: "Start: Record the next mission after a campaign victory and restore its briefing through normal load flows."
  -
    author: "CODER"
    body: "Verified: Next mission checkpoints were saved on victory and loaded through briefing into stage 2. Scoped implementation commit 2c271b4e12f2."
events:
  -
    type: "status"
    at: "2026-12-16T16:24:44.083Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Record the next mission after a campaign victory and restore its briefing through normal load flows."
  -
    type: "verify"
    at: "2026-12-16T16:31:56.127Z"
    author: "CODER"
    state: "ok"
    note: "Passed 32 host tests, two codec tests, the opt-in deployment test, WASM compilation and source check."
  -
    type: "status"
    at: "2026-12-16T16:33:23.702Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Next mission checkpoints were saved on victory and loaded through briefing into stage 2. Scoped implementation commit 2c271b4e12f2."
doc_version: 3
doc_updated_at: "2026-12-16T16:33:23.702Z"
doc_updated_by: "CODER"
description: "Save the next campaign mission at its starting state after each victory that advances to another mission, and verify that the normal load flow restores that state."
sections:
  Summary: "Create a next-mission checkpoint on campaign victory and load it through Continue or Load Game."
  Scope: "Campaign result handoff, save encoding and inspection, host restoration, targeted tests, and player instructions. The version bump follows this task."
  Plan: "On victory, persist a checkpoint that opens the next mission briefing for the same house through the existing load and continue screens. Preserve paused saves and avoid autosaves after losses or final campaign victories."
  Verify Steps: |-
    1. Run `cargo test --offline --locked -p openburseg --features graphical --bin openburseg` and `cargo test --offline --locked -p openburseg --lib save::tests`. Cover the result transition, one saved checkpoint, next-mission load, defeat, final victory, and paused-save compatibility.
    2. Run `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown` to check the browser host.
    3. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check`.
  Verification: |-
    Pending.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T16:31:56.127Z — VERIFY — ok

    By: CODER

    Note: Passed 32 host tests, two codec tests, the opt-in deployment test, WASM compilation and source check.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T16:31:55.840Z, excerpt_hash=sha256:a1777266a81f4a23bdeeb23bc5fc45185502dee9bcae137da047fb0a1d3c2f9a

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161620-EW3YGW/blueprint/resolved-snapshot.json
    - old_digest: ec0d729ba10539cbcc48004cbcbeff5e45879e1ff6079d3a7e7fb39d266b02d7
    - current_digest: ec0d729ba10539cbcc48004cbcbeff5e45879e1ff6079d3a7e7fb39d266b02d7
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161620-EW3YGW

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161620-EW3YGW
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the autosave commit."
  Findings: |-
    Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg
    Result: pass
    Evidence: 32 passed. Stage 1 victory writes one stage 2 checkpoint. Defeat and final victory do not write a checkpoint.
    Scope: native host, live mission result and save restoration.

    Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg loading_a_checkpoint_deploys_the_next_mission -- --ignored
    Result: pass
    Evidence: The checkpoint opens the next briefing and normal deployment enters stage 2 with a running simulation.
    Scope: checkpoint load and deployment with existing local assets.

    Command: cargo test --offline --locked -p openburseg --lib save::tests
    Result: pass
    Evidence: Two save codec tests passed including the paused save round trip.
    Scope: legacy paused save compatibility.

    Command: cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
    Result: pass
    Evidence: The browser target compiled. Source checker and git diff --check passed.
    Scope: browser save route and repository checks.
id_source: "generated"
---
## Summary

Create a next-mission checkpoint on campaign victory and load it through Continue or Load Game.

## Scope

Campaign result handoff, save encoding and inspection, host restoration, targeted tests, and player instructions. The version bump follows this task.

## Plan

On victory, persist a checkpoint that opens the next mission briefing for the same house through the existing load and continue screens. Preserve paused saves and avoid autosaves after losses or final campaign victories.

## Verify Steps

1. Run `cargo test --offline --locked -p openburseg --features graphical --bin openburseg` and `cargo test --offline --locked -p openburseg --lib save::tests`. Cover the result transition, one saved checkpoint, next-mission load, defeat, final victory, and paused-save compatibility.
2. Run `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown` to check the browser host.
3. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check`.

## Verification

Pending.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T16:31:56.127Z — VERIFY — ok

By: CODER

Note: Passed 32 host tests, two codec tests, the opt-in deployment test, WASM compilation and source check.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T16:31:55.840Z, excerpt_hash=sha256:a1777266a81f4a23bdeeb23bc5fc45185502dee9bcae137da047fb0a1d3c2f9a

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161620-EW3YGW/blueprint/resolved-snapshot.json
- old_digest: ec0d729ba10539cbcc48004cbcbeff5e45879e1ff6079d3a7e7fb39d266b02d7
- current_digest: ec0d729ba10539cbcc48004cbcbeff5e45879e1ff6079d3a7e7fb39d266b02d7
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161620-EW3YGW

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161620-EW3YGW
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the autosave commit.

## Findings

Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg
Result: pass
Evidence: 32 passed. Stage 1 victory writes one stage 2 checkpoint. Defeat and final victory do not write a checkpoint.
Scope: native host, live mission result and save restoration.

Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg loading_a_checkpoint_deploys_the_next_mission -- --ignored
Result: pass
Evidence: The checkpoint opens the next briefing and normal deployment enters stage 2 with a running simulation.
Scope: checkpoint load and deployment with existing local assets.

Command: cargo test --offline --locked -p openburseg --lib save::tests
Result: pass
Evidence: Two save codec tests passed including the paused save round trip.
Scope: legacy paused save compatibility.

Command: cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
Result: pass
Evidence: The browser target compiled. Source checker and git diff --check passed.
Scope: browser save route and repository checks.
