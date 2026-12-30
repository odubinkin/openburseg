---
id: "202612231154-48J7K6"
title: "Deliver each refinery harvester and keep explored multiplayer cells visible"
result_summary: "Deliver additional harvesters and preserve explored visibility"
status: "DONE"
priority: "high"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T11:54:25.856Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T11:59:11.223Z"
  updated_by: "CODER"
  note: "Deliver additional harvesters and preserve explored visibility"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-23T11:59:03.874Z"
  updated_by: "EVALUATOR"
  note: "Shared refinery dispatch and persistent per-house exploration verified."
  evaluated_sha: "94e52f52fbbe9019415e80e2caf1e9b5e7eec215"
  blueprint_digest: "6ec9d9a84957670da68b450341f4398cfdda6730b1196e4b13202848ef570650"
  evidence_refs:
    - ".agentplane/tasks/202612231154-48J7K6/README.md"
    - ".agentplane/tasks/202612231154-48J7K6/quality/20261223-115903874-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612231154-48J7K6/quality/20261223-115903874-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612231154-48J7K6/quality/20261223-115903874-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612231154-48J7K6/blueprint/resolved-snapshot.json"
    - "src/world/network_tests/parity.rs"
    - "src/world/skirmish.rs"
  findings:
    - "Both seats receive the second harvester. Scout loss preserves live enemies until they leave explored territory."
commit:
  hash: "94e52f52fbbe9019415e80e2caf1e9b5e7eec215"
  message: "🎮 48J7K6 code: dispatch refinery harvesters and keep explored cells visible"
comments:
  -
    author: "CODER"
    body: "Start: Restore refinery delivery and the approved persistent explored-cell visibility rule."
  -
    author: "CODER"
    body: "Verified: Deliver additional harvesters and preserve explored visibility. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-23T11:54:26.247Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Restore refinery delivery and the approved persistent explored-cell visibility rule."
  -
    type: "verify"
    at: "2026-12-23T11:59:03.594Z"
    author: "CODER"
    state: "ok"
    note: "865 tests passed, 109 ignored. Native and wasm checks, formatting, staged scope and asset review passed."
  -
    type: "verify"
    at: "2026-12-23T11:59:11.223Z"
    author: "CODER"
    state: "ok"
    note: "Deliver additional harvesters and preserve explored visibility"
  -
    type: "status"
    at: "2026-12-23T11:59:11.309Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Deliver additional harvesters and preserve explored visibility. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-23T11:59:11.309Z"
doc_updated_by: "CODER"
description: "Share player placement and delivery with campaign. Persist per-house explored visibility for skirmish projection, combat and orders. Update specs and synthetic regressions without altering campaign rules."
sections:
  Summary: |-
    Deliver each refinery harvester and keep explored multiplayer cells visible

    Share player placement and delivery with campaign. Persist per-house explored visibility for skirmish projection, combat and orders. Update specs and synthetic regressions without altering campaign rules.
  Scope: |-
    - In scope: Share player placement and delivery with campaign. Persist per-house explored visibility for skirmish projection, combat and orders. Update specs and synthetic regressions without altering campaign rules.
    - Out of scope: unrelated refactors not required for "Deliver each refinery harvester and keep explored multiplayer cells visible".
  Plan: "Share campaign placement and initial harvester dispatch in world/control and skirmish. Accumulate exploration per house on the host and reuse the mask in network projection and gameplay. Update network rules and specs and synthetic tests. Preserve campaign behavior."
  Verify Steps: |-
    1. Exercise second refinery delivery and persistent sight after last scout loss with synthetic host, stream and snapshot tests. Confirm unexplored cells remain private.
    2. Run cargo test --offline --lib --bins and cargo test --offline --features graphical --bin openburseg.
    3. Run cargo check --offline --features graphical --bin openburseg for desktop and wasm32-unknown-unknown, cargo fmt --check and git diff --check. Review changed files for asset hygiene.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T11:59:03.594Z — VERIFY — ok

    By: CODER

    Note: 865 tests passed, 109 ignored. Native and wasm checks, formatting, staged scope and asset review passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T11:59:03.335Z, excerpt_hash=sha256:e25701efd137f2867ccd5ed04ee2ef54fcd5d7a738a0dde8e4084b16554ec445

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231154-48J7K6/blueprint/resolved-snapshot.json
    - old_digest: 6ec9d9a84957670da68b450341f4398cfdda6730b1196e4b13202848ef570650
    - current_digest: 6ec9d9a84957670da68b450341f4398cfdda6730b1196e4b13202848ef570650
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231154-48J7K6

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612231154-48J7K6
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-23T11:59:11.223Z — VERIFY — ok

    By: CODER

    Note: Deliver additional harvesters and preserve explored visibility
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T11:59:03.643Z, excerpt_hash=sha256:e25701efd137f2867ccd5ed04ee2ef54fcd5d7a738a0dde8e4084b16554ec445

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231154-48J7K6/blueprint/resolved-snapshot.json
    - old_digest: 6ec9d9a84957670da68b450341f4398cfdda6730b1196e4b13202848ef570650
    - current_digest: 6ec9d9a84957670da68b450341f4398cfdda6730b1196e4b13202848ef570650
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231154-48J7K6

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612231154-48J7K6 --result verified-202612231154-48J7K6 --commit e8f7904aa0139c527b2d001f2bfa9d74ce71558a
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    Command: cargo test --offline --lib --bins
    Result: pass
    Evidence: 797 passed, 46 ignored. The 11 parity tests cover second refinery dispatch for both seats, unload, post-death movement, snapshots, valid and stale attack targets.
    Scope: Synthetic fixtures advance the carryall to its destination before real unload. No live two-window match.

    Command: cargo test --offline --features graphical --bin openburseg
    Result: pass
    Evidence: 68 passed, 63 ignored.
    Scope: Graphical client tests.

    Command: cargo check --offline --features graphical --bin openburseg
    Result: pass
    Evidence: Native build checked with existing rustls deprecation warning.
    Scope: Desktop client.

    Command: cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
    Result: pass
    Evidence: Completed offline.
    Scope: Browser client.

    Command: cargo fmt --check && git diff --check
    Result: pass
    Evidence: No formatting or whitespace errors.
    Scope: Rust and specs.

    Command: git diff --cached --numstat
    Result: pass
    Evidence: Seven intended text files in 94e52f52fbbe, no embedded assets or ROM data.
    Scope: Staged source, tests and specs.
id_source: "generated"
---
## Summary

Deliver each refinery harvester and keep explored multiplayer cells visible

Share player placement and delivery with campaign. Persist per-house explored visibility for skirmish projection, combat and orders. Update specs and synthetic regressions without altering campaign rules.

## Scope

- In scope: Share player placement and delivery with campaign. Persist per-house explored visibility for skirmish projection, combat and orders. Update specs and synthetic regressions without altering campaign rules.
- Out of scope: unrelated refactors not required for "Deliver each refinery harvester and keep explored multiplayer cells visible".

## Plan

Share campaign placement and initial harvester dispatch in world/control and skirmish. Accumulate exploration per house on the host and reuse the mask in network projection and gameplay. Update network rules and specs and synthetic tests. Preserve campaign behavior.

## Verify Steps

1. Exercise second refinery delivery and persistent sight after last scout loss with synthetic host, stream and snapshot tests. Confirm unexplored cells remain private.
2. Run cargo test --offline --lib --bins and cargo test --offline --features graphical --bin openburseg.
3. Run cargo check --offline --features graphical --bin openburseg for desktop and wasm32-unknown-unknown, cargo fmt --check and git diff --check. Review changed files for asset hygiene.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T11:59:03.594Z — VERIFY — ok

By: CODER

Note: 865 tests passed, 109 ignored. Native and wasm checks, formatting, staged scope and asset review passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T11:59:03.335Z, excerpt_hash=sha256:e25701efd137f2867ccd5ed04ee2ef54fcd5d7a738a0dde8e4084b16554ec445

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231154-48J7K6/blueprint/resolved-snapshot.json
- old_digest: 6ec9d9a84957670da68b450341f4398cfdda6730b1196e4b13202848ef570650
- current_digest: 6ec9d9a84957670da68b450341f4398cfdda6730b1196e4b13202848ef570650
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231154-48J7K6

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612231154-48J7K6
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-23T11:59:11.223Z — VERIFY — ok

By: CODER

Note: Deliver additional harvesters and preserve explored visibility
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T11:59:03.643Z, excerpt_hash=sha256:e25701efd137f2867ccd5ed04ee2ef54fcd5d7a738a0dde8e4084b16554ec445

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231154-48J7K6/blueprint/resolved-snapshot.json
- old_digest: 6ec9d9a84957670da68b450341f4398cfdda6730b1196e4b13202848ef570650
- current_digest: 6ec9d9a84957670da68b450341f4398cfdda6730b1196e4b13202848ef570650
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231154-48J7K6

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612231154-48J7K6 --result verified-202612231154-48J7K6 --commit e8f7904aa0139c527b2d001f2bfa9d74ce71558a
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Command: cargo test --offline --lib --bins
Result: pass
Evidence: 797 passed, 46 ignored. The 11 parity tests cover second refinery dispatch for both seats, unload, post-death movement, snapshots, valid and stale attack targets.
Scope: Synthetic fixtures advance the carryall to its destination before real unload. No live two-window match.

Command: cargo test --offline --features graphical --bin openburseg
Result: pass
Evidence: 68 passed, 63 ignored.
Scope: Graphical client tests.

Command: cargo check --offline --features graphical --bin openburseg
Result: pass
Evidence: Native build checked with existing rustls deprecation warning.
Scope: Desktop client.

Command: cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
Result: pass
Evidence: Completed offline.
Scope: Browser client.

Command: cargo fmt --check && git diff --check
Result: pass
Evidence: No formatting or whitespace errors.
Scope: Rust and specs.

Command: git diff --cached --numstat
Result: pass
Evidence: Seven intended text files in 94e52f52fbbe, no embedded assets or ROM data.
Scope: Staged source, tests and specs.
