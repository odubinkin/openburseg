---
id: "202612231219-FV5EF2"
title: "Restore campaign orders and audio for every multiplayer seat"
result_summary: "Restore player orders and per-seat audio for all seven audited paths"
status: "DONE"
priority: "high"
owner: "CODER"
revision: 13
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T12:20:05.017Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T12:26:49.158Z"
  updated_by: "CODER"
  note: "Restore player orders and per-seat audio for all seven audited paths"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-23T12:26:40.814Z"
  updated_by: "EVALUATOR"
  note: "All seven audited discrepancies covered by synthetic parity checks."
  evaluated_sha: "a8122f58c44bd8d60d6c1eed59d54653ec1daf53"
  blueprint_digest: "4d6b838963de7927feb3f10e3302efe0067d17cc2b57be5318d34f66b4e538bc"
  evidence_refs:
    - ".agentplane/tasks/202612231219-FV5EF2/README.md"
    - ".agentplane/tasks/202612231219-FV5EF2/quality/20261223-122640814-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612231219-FV5EF2/quality/20261223-122640814-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612231219-FV5EF2/quality/20261223-122640814-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612231219-FV5EF2/blueprint/resolved-snapshot.json"
    - "src/world/network_tests/parity.rs"
    - "docs/specs/multiplayer-orders-and-audio.md"
  findings:
    - "Campaign orders remain distinct and seat audio respects owner, visibility and cooldowns."
commit:
  hash: "a8122f58c44bd8d60d6c1eed59d54653ec1daf53"
  message: "🎮 FV5EF2 code: share player orders and route campaign audio to multiplayer seats"
comments:
  -
    author: "CODER"
    body: "Start: Restore seven campaign paths and validate player symmetry using synthetic fixtures."
  -
    author: "CODER"
    body: "Blocked: The synthetic campaign control lacks a human house, so it cannot exercise the expected base warning. Restore the fixture precondition and rerun the same suite."
  -
    author: "CODER"
    body: "Start: Supply the missing human flag in the synthetic control and rerun unchanged verification."
  -
    author: "CODER"
    body: "Verified: Restore player orders and per-seat audio for all seven audited paths. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-23T12:20:05.423Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Restore seven campaign paths and validate player symmetry using synthetic fixtures."
  -
    type: "status"
    at: "2026-12-23T12:25:20.306Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: The synthetic campaign control lacks a human house, so it cannot exercise the expected base warning. Restore the fixture precondition and rerun the same suite."
  -
    type: "status"
    at: "2026-12-23T12:25:24.395Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: Supply the missing human flag in the synthetic control and rerun unchanged verification."
  -
    type: "verify"
    at: "2026-12-23T12:26:40.531Z"
    author: "CODER"
    state: "ok"
    note: "869 passed and 109 ignored. Desktop, WebAssembly, formatting and staged asset checks passed."
  -
    type: "verify"
    at: "2026-12-23T12:26:49.158Z"
    author: "CODER"
    state: "ok"
    note: "Restore player orders and per-seat audio for all seven audited paths"
  -
    type: "status"
    at: "2026-12-23T12:26:49.249Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Restore player orders and per-seat audio for all seven audited paths. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-23T12:26:49.250Z"
doc_updated_by: "CODER"
description: "Document and correct seven audited discrepancies across combat, routing, projectile orders, base attacks, destruction, contact and delivery. Preserve campaign behavior and use synthetic fixtures without extracted data."
sections:
  Summary: |-
    Restore campaign orders and audio for every multiplayer seat

    Document and correct seven audited discrepancies across combat, routing, projectile orders, base attacks, destruction, contact and delivery. Preserve campaign behavior and use synthetic fixtures without extracted data.
  Scope: |-
    - In scope: Document and correct seven audited discrepancies across combat, routing, projectile orders, base attacks, destruction, contact and delivery. Preserve campaign behavior and use synthetic fixtures without extracted data.
    - Out of scope: unrelated refactors not required for "Restore campaign orders and audio for every multiplayer seat".
  Plan: "Write docs/specs plan. Reuse manual ownership and shared simulation behavior for retaliation, blocked movement and projectile initialization. Deliver owner and visible observer audio for attacks, destruction, contacts and cargo. Update rules and specs, add synthetic parity checks and run offline verification."
  Verify Steps: "Exercise all seven paths with synthetic data and both seat orders. Run cargo test --offline --lib --bins and cargo test --offline --features graphical --bin openburseg. Run cargo check --offline --features graphical --bin openburseg on native and wasm32-unknown-unknown, cargo fmt --check and git diff --cached --check. Review staged changes for asset hygiene."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T12:26:40.531Z — VERIFY — ok

    By: CODER

    Note: 869 passed and 109 ignored. Desktop, WebAssembly, formatting and staged asset checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T12:26:40.256Z, excerpt_hash=sha256:5c9e2ce5cb36aa8e22c35271c56dcc3fe1e0e01b70920de3690e5dcca7af2031

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231219-FV5EF2/blueprint/resolved-snapshot.json
    - old_digest: 4d6b838963de7927feb3f10e3302efe0067d17cc2b57be5318d34f66b4e538bc
    - current_digest: 4d6b838963de7927feb3f10e3302efe0067d17cc2b57be5318d34f66b4e538bc
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231219-FV5EF2

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612231219-FV5EF2
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-23T12:26:49.158Z — VERIFY — ok

    By: CODER

    Note: Restore player orders and per-seat audio for all seven audited paths
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T12:26:40.581Z, excerpt_hash=sha256:5c9e2ce5cb36aa8e22c35271c56dcc3fe1e0e01b70920de3690e5dcca7af2031

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231219-FV5EF2/blueprint/resolved-snapshot.json
    - old_digest: 4d6b838963de7927feb3f10e3302efe0067d17cc2b57be5318d34f66b4e538bc
    - current_digest: 4d6b838963de7927feb3f10e3302efe0067d17cc2b57be5318d34f66b4e538bc
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231219-FV5EF2

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612231219-FV5EF2 --result verified-202612231219-FV5EF2 --commit f948c846998dd23893d13efffd187fb3167c273a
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
    Result: fail
    Evidence: First campaign control used an actor-only fixture with no human house, suppressing the expected base warning.
    Scope: Set human in the synthetic control only and repeat the complete suite.

    Command: cargo test --offline --lib --bins
    Result: pass
    Evidence: 801 passed, 46 ignored. Swapped seats, blocked routes, manual retaliation, projectile orders, private and repeated base warnings, visible destruction, hostile and allied contact, carryall and refinery exit all passed. Campaign control preserved local voices and distinct AI orders.
    Scope: Synthetic fixtures. The delivery test positions the carrier at its destination before the unload and refinery callbacks. No live multiplayer session or audio hardware check.

    Command: cargo test --offline --features graphical --bin openburseg
    Result: pass
    Evidence: 68 passed, 63 ignored.
    Scope: Graphical client tests.

    Command: cargo check --offline --features graphical --bin openburseg
    Result: pass
    Evidence: Finished with pre-existing rustls deprecation warning.
    Scope: Desktop client.

    Command: cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
    Result: pass
    Evidence: Finished successfully.
    Scope: WebAssembly client.

    Command: cargo fmt --check
    Result: pass
    Evidence: No formatting changes required.
    Scope: Workspace Rust code.

    Command: git diff --cached --check
    Result: pass
    Evidence: No whitespace issues.
    Scope: Staged implementation and specs.

    Command: git diff --cached --numstat
    Result: pass
    Evidence: 17 text paths reviewed. No embedded ROM bytes or extracted resources.
    Scope: Implementation with synthetic tests, rules 4 and schema 3.
id_source: "generated"
---
## Summary

Restore campaign orders and audio for every multiplayer seat

Document and correct seven audited discrepancies across combat, routing, projectile orders, base attacks, destruction, contact and delivery. Preserve campaign behavior and use synthetic fixtures without extracted data.

## Scope

- In scope: Document and correct seven audited discrepancies across combat, routing, projectile orders, base attacks, destruction, contact and delivery. Preserve campaign behavior and use synthetic fixtures without extracted data.
- Out of scope: unrelated refactors not required for "Restore campaign orders and audio for every multiplayer seat".

## Plan

Write docs/specs plan. Reuse manual ownership and shared simulation behavior for retaliation, blocked movement and projectile initialization. Deliver owner and visible observer audio for attacks, destruction, contacts and cargo. Update rules and specs, add synthetic parity checks and run offline verification.

## Verify Steps

Exercise all seven paths with synthetic data and both seat orders. Run cargo test --offline --lib --bins and cargo test --offline --features graphical --bin openburseg. Run cargo check --offline --features graphical --bin openburseg on native and wasm32-unknown-unknown, cargo fmt --check and git diff --cached --check. Review staged changes for asset hygiene.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T12:26:40.531Z — VERIFY — ok

By: CODER

Note: 869 passed and 109 ignored. Desktop, WebAssembly, formatting and staged asset checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T12:26:40.256Z, excerpt_hash=sha256:5c9e2ce5cb36aa8e22c35271c56dcc3fe1e0e01b70920de3690e5dcca7af2031

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231219-FV5EF2/blueprint/resolved-snapshot.json
- old_digest: 4d6b838963de7927feb3f10e3302efe0067d17cc2b57be5318d34f66b4e538bc
- current_digest: 4d6b838963de7927feb3f10e3302efe0067d17cc2b57be5318d34f66b4e538bc
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231219-FV5EF2

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612231219-FV5EF2
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-23T12:26:49.158Z — VERIFY — ok

By: CODER

Note: Restore player orders and per-seat audio for all seven audited paths
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T12:26:40.581Z, excerpt_hash=sha256:5c9e2ce5cb36aa8e22c35271c56dcc3fe1e0e01b70920de3690e5dcca7af2031

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231219-FV5EF2/blueprint/resolved-snapshot.json
- old_digest: 4d6b838963de7927feb3f10e3302efe0067d17cc2b57be5318d34f66b4e538bc
- current_digest: 4d6b838963de7927feb3f10e3302efe0067d17cc2b57be5318d34f66b4e538bc
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231219-FV5EF2

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612231219-FV5EF2 --result verified-202612231219-FV5EF2 --commit f948c846998dd23893d13efffd187fb3167c273a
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
Result: fail
Evidence: First campaign control used an actor-only fixture with no human house, suppressing the expected base warning.
Scope: Set human in the synthetic control only and repeat the complete suite.

Command: cargo test --offline --lib --bins
Result: pass
Evidence: 801 passed, 46 ignored. Swapped seats, blocked routes, manual retaliation, projectile orders, private and repeated base warnings, visible destruction, hostile and allied contact, carryall and refinery exit all passed. Campaign control preserved local voices and distinct AI orders.
Scope: Synthetic fixtures. The delivery test positions the carrier at its destination before the unload and refinery callbacks. No live multiplayer session or audio hardware check.

Command: cargo test --offline --features graphical --bin openburseg
Result: pass
Evidence: 68 passed, 63 ignored.
Scope: Graphical client tests.

Command: cargo check --offline --features graphical --bin openburseg
Result: pass
Evidence: Finished with pre-existing rustls deprecation warning.
Scope: Desktop client.

Command: cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
Result: pass
Evidence: Finished successfully.
Scope: WebAssembly client.

Command: cargo fmt --check
Result: pass
Evidence: No formatting changes required.
Scope: Workspace Rust code.

Command: git diff --cached --check
Result: pass
Evidence: No whitespace issues.
Scope: Staged implementation and specs.

Command: git diff --cached --numstat
Result: pass
Evidence: 17 text paths reviewed. No embedded ROM bytes or extracted resources.
Scope: Implementation with synthetic tests, rules 4 and schema 3.
