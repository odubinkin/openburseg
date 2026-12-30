---
id: "202612231536-TPY610"
title: "Unify multiplayer orders, capacity, vision, combat and market with campaign rules"
result_summary: "Shared campaign orders, progression, vision and Starport rules across network seats"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 11
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T15:37:09.754Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T15:48:10.798Z"
  updated_by: "CODER"
  note: "Shared campaign orders, progression, vision and Starport rules across network seats"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-23T15:48:01.659Z"
  updated_by: "EVALUATOR"
  note: "Shared campaign rules verified across all houses, including stock progression and guest orders."
  evaluated_sha: "f6d02d1b5b233e6ec6e8b9f9579d46e274d8b3fd"
  blueprint_digest: "23c4c1ccde407090db27cf1bb40b2b8dcdd8ed37608d04061ac74af4094babbd"
  evidence_refs:
    - ".agentplane/tasks/202612231536-TPY610/README.md"
    - ".agentplane/tasks/202612231536-TPY610/quality/20261223-154801659-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612231536-TPY610/quality/20261223-154801659-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612231536-TPY610/quality/20261223-154801659-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612231536-TPY610/blueprint/resolved-snapshot.json"
    - "src/world/network_tests/parity.rs"
    - "cargo test --offline -p openburseg --lib"
    - "agentplane doctor"
    - "node .agentplane/policy/check-routing.mjs"
  findings:
    - "Private projections expose owner capacity without exposing hidden aircraft. Offline library and graphical checks pass at f6d02d1b5b23."
commit:
  hash: "f6d02d1b5b233e6ec6e8b9f9579d46e274d8b3fd"
  message: "🐛 TPY610 code: share campaign orders and progression across multiplayer seats"
comments:
  -
    author: "CODER"
    body: "Start: Apply approved multiplayer parity audit using common campaign logic."
  -
    author: "CODER"
    body: "Verified: Campaign and multiplayer orders, limits, combat, production and market regression tests passed."
events:
  -
    type: "status"
    at: "2026-12-23T15:37:10.385Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Apply approved multiplayer parity audit using common campaign logic."
  -
    type: "verify"
    at: "2026-12-23T15:47:55.231Z"
    author: "CODER"
    state: "ok"
    note: "Verified campaign parity across seats, stock gameplay regressions, owner visibility boundaries and graphical compilation at f6d02d1b5b23."
  -
    type: "verify"
    at: "2026-12-23T15:48:10.798Z"
    author: "CODER"
    state: "ok"
    note: "Shared campaign orders, progression, vision and Starport rules across network seats"
  -
    type: "status"
    at: "2026-12-23T15:48:10.890Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Campaign and multiplayer orders, limits, combat, production and market regression tests passed."
doc_version: 3
doc_updated_at: "2026-12-23T15:48:10.891Z"
doc_updated_by: "CODER"
description: "Apply the approved parity audit across campaign and multiplayer houses. Share gameplay paths, keep camera independence and fog isolation, cover host and guest regressions."
sections:
  Summary: "Unify gameplay rules across the campaign and network seats, preserving hidden information."
  Scope: "World controls, production and construction, visibility and combat, scheduler, Starport, skirmish, network view, protocol compatibility, bot and related tests. Keep camera-independent network simulation and local campaign saves."
  Plan: "Share facility orders, limits, campaign stage-nine production and upgrade rules, sight events, targeting and market. Preserve camera-independent network timing. Test campaign and multiple seats offline."
  Verify Steps: |-
    1. Run cargo test --offline -p openburseg --lib and require passing order, economy, sight, turret, market and technology regressions.
    2. Run cargo check --offline -p openburseg --features graphical and git diff --check. Inspect changes for hidden contact disclosure.
  Verification: |-
    Command: cargo test --offline -p openburseg --lib
    Result: pass (791 passed, 38 ignored). Focused runs passed for parity including ignored tests (28), ignored Starport (2) and palace (1). cargo check --offline -p openburseg --features graphical, rustfmt on changed files and git diff --check passed. Clippy completed with existing warnings.
    Evidence: f6d02d1b5b23 and src/world/network_tests/parity.rs
    Scope: Reviewed owner projections for hidden contacts. No live LAN test.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T15:47:55.231Z — VERIFY — ok

    By: CODER

    Note: Verified campaign parity across seats, stock gameplay regressions, owner visibility boundaries and graphical compilation at f6d02d1b5b23.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T15:47:54.966Z, excerpt_hash=sha256:edaf00203b8f4a21d0ca9611d768e11478c24318957ac690a285f6e49dee9584

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231536-TPY610/blueprint/resolved-snapshot.json
    - old_digest: 23c4c1ccde407090db27cf1bb40b2b8dcdd8ed37608d04061ac74af4094babbd
    - current_digest: 23c4c1ccde407090db27cf1bb40b2b8dcdd8ed37608d04061ac74af4094babbd
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231536-TPY610

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612231536-TPY610
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-23T15:48:10.798Z — VERIFY — ok

    By: CODER

    Note: Shared campaign orders, progression, vision and Starport rules across network seats
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T15:47:55.283Z, excerpt_hash=sha256:edaf00203b8f4a21d0ca9611d768e11478c24318957ac690a285f6e49dee9584

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231536-TPY610/blueprint/resolved-snapshot.json
    - old_digest: 23c4c1ccde407090db27cf1bb40b2b8dcdd8ed37608d04061ac74af4094babbd
    - current_digest: 23c4c1ccde407090db27cf1bb40b2b8dcdd8ed37608d04061ac74af4094babbd
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231536-TPY610

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612231536-TPY610 --result verified-202612231536-TPY610 --commit 00a2ce906cf459a2e785f0485c00ee55ddfeaa42
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped implementation commit together on all peers."
  Findings: "Campaign stage nine progression reaches siege tanks for all three houses. Owner quotas and facility metadata stay private. Missile launches reveal the firing position to the shooter and direct target only. Camera-independent script budgets and Fremen placement remain. Network schema 4 and rules 5 require updated peers and invalidate older network replays."
id_source: "generated"
---
## Summary

Unify gameplay rules across the campaign and network seats, preserving hidden information.

## Scope

World controls, production and construction, visibility and combat, scheduler, Starport, skirmish, network view, protocol compatibility, bot and related tests. Keep camera-independent network simulation and local campaign saves.

## Plan

Share facility orders, limits, campaign stage-nine production and upgrade rules, sight events, targeting and market. Preserve camera-independent network timing. Test campaign and multiple seats offline.

## Verify Steps

1. Run cargo test --offline -p openburseg --lib and require passing order, economy, sight, turret, market and technology regressions.
2. Run cargo check --offline -p openburseg --features graphical and git diff --check. Inspect changes for hidden contact disclosure.

## Verification

Command: cargo test --offline -p openburseg --lib
Result: pass (791 passed, 38 ignored). Focused runs passed for parity including ignored tests (28), ignored Starport (2) and palace (1). cargo check --offline -p openburseg --features graphical, rustfmt on changed files and git diff --check passed. Clippy completed with existing warnings.
Evidence: f6d02d1b5b23 and src/world/network_tests/parity.rs
Scope: Reviewed owner projections for hidden contacts. No live LAN test.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T15:47:55.231Z — VERIFY — ok

By: CODER

Note: Verified campaign parity across seats, stock gameplay regressions, owner visibility boundaries and graphical compilation at f6d02d1b5b23.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T15:47:54.966Z, excerpt_hash=sha256:edaf00203b8f4a21d0ca9611d768e11478c24318957ac690a285f6e49dee9584

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231536-TPY610/blueprint/resolved-snapshot.json
- old_digest: 23c4c1ccde407090db27cf1bb40b2b8dcdd8ed37608d04061ac74af4094babbd
- current_digest: 23c4c1ccde407090db27cf1bb40b2b8dcdd8ed37608d04061ac74af4094babbd
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231536-TPY610

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612231536-TPY610
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-23T15:48:10.798Z — VERIFY — ok

By: CODER

Note: Shared campaign orders, progression, vision and Starport rules across network seats
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T15:47:55.283Z, excerpt_hash=sha256:edaf00203b8f4a21d0ca9611d768e11478c24318957ac690a285f6e49dee9584

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231536-TPY610/blueprint/resolved-snapshot.json
- old_digest: 23c4c1ccde407090db27cf1bb40b2b8dcdd8ed37608d04061ac74af4094babbd
- current_digest: 23c4c1ccde407090db27cf1bb40b2b8dcdd8ed37608d04061ac74af4094babbd
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231536-TPY610

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612231536-TPY610 --result verified-202612231536-TPY610 --commit 00a2ce906cf459a2e785f0485c00ee55ddfeaa42
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped implementation commit together on all peers.

## Findings

Campaign stage nine progression reaches siege tanks for all three houses. Owner quotas and facility metadata stay private. Missile launches reveal the firing position to the shooter and direct target only. Camera-independent script budgets and Fremen placement remain. Network schema 4 and rules 5 require updated peers and invalidate older network replays.
