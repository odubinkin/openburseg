---
id: "202612231012-J8D0ZQ"
title: "Restore multiplayer harvesting, repairs, shroud edges and combat visuals"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 8
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T10:12:46.978Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T10:21:01.346Z"
  updated_by: "CODER"
  note: "All six new visual regressions passed within 853 passing tests. Desktop and wasm graphical checks and formatting passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-23T10:21:01.637Z"
  updated_by: "EVALUATOR"
  note: "Verified campaign visual parity for the covered network cases and isolated off-map actors."
  evaluated_sha: "5e40101d1d45053138b417d51b667aec61f6d7d7"
  blueprint_digest: "d08423c8efaf4840a91b8deee74a68c03ee52f6f8fdb4576a343bb50664cb241"
  evidence_refs:
    - ".agentplane/tasks/202612231012-J8D0ZQ/README.md"
    - ".agentplane/tasks/202612231012-J8D0ZQ/quality/20261223-102101637-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612231012-J8D0ZQ/quality/20261223-102101637-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612231012-J8D0ZQ/quality/20261223-102101637-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612231012-J8D0ZQ/blueprint/resolved-snapshot.json"
    - "src/world/network_tests/visuals.rs"
    - "src/network/projection.rs"
  findings:
    - "Only authoritative clips produce explosions. A scout death remains visible to its owner without revealing nearby effects."
commit: null
comments:
  -
    author: "CODER"
    body: "Start: Investigate disappearing units and restore campaign effects, shroud and activity indicators on network seats."
events:
  -
    type: "status"
    at: "2026-12-23T10:12:47.370Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Investigate disappearing units and restore campaign effects, shroud and activity indicators on network seats."
  -
    type: "verify"
    at: "2026-12-23T10:21:01.346Z"
    author: "CODER"
    state: "ok"
    note: "All six new visual regressions passed within 853 passing tests. Desktop and wasm graphical checks and formatting passed."
doc_version: 3
doc_updated_at: "2026-12-23T10:21:01.396Z"
doc_updated_by: "CODER"
description: "Use campaign visual paths for network seats, trace battle removals and verify with offline regression tests."
sections:
  Summary: |-
    Restore multiplayer harvesting, repairs, shroud edges and combat visuals

    Use campaign visual paths for network seats, trace battle removals and verify with offline regression tests.
  Scope: |-
    - In scope: Use campaign visual paths for network seats, trace battle removals and verify with offline regression tests.
    - Out of scope: unrelated refactors not required for "Restore multiplayer harvesting, repairs, shroud edges and combat visuals".
  Plan: "Restore harvesting, repair indicators, campaign fog edges and combat presentation on filtered seats. Investigate disappearance using local simulations and test visibility and timing."
  Verify Steps: |-
    1. Run cargo test --offline --lib --bins and compare harvesting sprites, repair markers, shroud masks and visible combat effects against campaign behavior.
    2. Check desktop and wasm32-unknown-unknown clients using cargo check --offline --features graphical --bin openburseg.
    3. Run cargo fmt --check and git diff --check and inspect removal versus lost contact handling.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T10:21:01.346Z — VERIFY — ok

    By: CODER

    Note: All six new visual regressions passed within 853 passing tests. Desktop and wasm graphical checks and formatting passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T10:21:01.086Z, excerpt_hash=sha256:82548ff2e5030955d0276079256e7564605140d488f9c55272920184c6e13311

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231012-J8D0ZQ/blueprint/resolved-snapshot.json
    - old_digest: d08423c8efaf4840a91b8deee74a68c03ee52f6f8fdb4576a343bb50664cb241
    - current_digest: d08423c8efaf4840a91b8deee74a68c03ee52f6f8fdb4576a343bb50664cb241
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231012-J8D0ZQ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612231012-J8D0ZQ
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
  Findings: |-
    Command: cargo test --offline --lib --bins
    Result: pass
    Evidence: 785 passed, 46 ignored. Six new regressions in src/world/network_tests/visuals.rs. The last scout test compares position and host palette because replacement frames use palette zero.
    Scope: Starter harvesting, repair pulse timing, 16 campaign shroud masks, snapshot and delta effects, loss of sight, last scout and off-map roster isolation. LOST and REMOVED retire contacts. Only host clips trigger explosions.

    Command: cargo check --offline --features graphical --bin openburseg
    Result: pass
    Evidence: Finished dev profile. Existing relay rustls deprecation warning.
    Scope: Desktop graphical client.

    Command: cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
    Result: pass
    Evidence: Finished dev profile.
    Scope: Browser graphical client.

    Command: cargo test --offline --features graphical --bin openburseg
    Result: pass
    Evidence: 68 passed, 63 ignored.
    Scope: Graphical client tests. No live two-window match or original match replay. The exact cause of the reported disappearance is unconfirmed.

    Command: cargo fmt --check && git diff --check
    Result: pass
    Evidence: No diagnostics. git diff --cached --check also passed.
    Scope: Formatting and whitespace for implementation commit 5e40101d1d45.
id_source: "generated"
---
## Summary

Restore multiplayer harvesting, repairs, shroud edges and combat visuals

Use campaign visual paths for network seats, trace battle removals and verify with offline regression tests.

## Scope

- In scope: Use campaign visual paths for network seats, trace battle removals and verify with offline regression tests.
- Out of scope: unrelated refactors not required for "Restore multiplayer harvesting, repairs, shroud edges and combat visuals".

## Plan

Restore harvesting, repair indicators, campaign fog edges and combat presentation on filtered seats. Investigate disappearance using local simulations and test visibility and timing.

## Verify Steps

1. Run cargo test --offline --lib --bins and compare harvesting sprites, repair markers, shroud masks and visible combat effects against campaign behavior.
2. Check desktop and wasm32-unknown-unknown clients using cargo check --offline --features graphical --bin openburseg.
3. Run cargo fmt --check and git diff --check and inspect removal versus lost contact handling.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T10:21:01.346Z — VERIFY — ok

By: CODER

Note: All six new visual regressions passed within 853 passing tests. Desktop and wasm graphical checks and formatting passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T10:21:01.086Z, excerpt_hash=sha256:82548ff2e5030955d0276079256e7564605140d488f9c55272920184c6e13311

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231012-J8D0ZQ/blueprint/resolved-snapshot.json
- old_digest: d08423c8efaf4840a91b8deee74a68c03ee52f6f8fdb4576a343bb50664cb241
- current_digest: d08423c8efaf4840a91b8deee74a68c03ee52f6f8fdb4576a343bb50664cb241
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231012-J8D0ZQ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612231012-J8D0ZQ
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

Command: cargo test --offline --lib --bins
Result: pass
Evidence: 785 passed, 46 ignored. Six new regressions in src/world/network_tests/visuals.rs. The last scout test compares position and host palette because replacement frames use palette zero.
Scope: Starter harvesting, repair pulse timing, 16 campaign shroud masks, snapshot and delta effects, loss of sight, last scout and off-map roster isolation. LOST and REMOVED retire contacts. Only host clips trigger explosions.

Command: cargo check --offline --features graphical --bin openburseg
Result: pass
Evidence: Finished dev profile. Existing relay rustls deprecation warning.
Scope: Desktop graphical client.

Command: cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
Result: pass
Evidence: Finished dev profile.
Scope: Browser graphical client.

Command: cargo test --offline --features graphical --bin openburseg
Result: pass
Evidence: 68 passed, 63 ignored.
Scope: Graphical client tests. No live two-window match or original match replay. The exact cause of the reported disappearance is unconfirmed.

Command: cargo fmt --check && git diff --check
Result: pass
Evidence: No diagnostics. git diff --cached --check also passed.
Scope: Formatting and whitespace for implementation commit 5e40101d1d45.
