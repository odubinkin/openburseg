---
id: "202612231231-9DMEWR"
title: "Adjust title menu and multiplayer campaign maps, starts and upgrades"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 11
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "cargo test --offline"
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T12:31:51.664Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T12:40:02.197Z"
  updated_by: "CODER"
  note: "812 default tests passed, 3 graphical startup checks and 4 installed-asset campaign and preview checks passed. Synthetic tests verify terrain, Quads and upgrades. Diff clean."
  attempts: 0
commit: null
comments:
  -
    author: "CODER"
    body: "Start: Implement approved title and multiplayer changes with solo regression coverage."
events:
  -
    type: "status"
    at: "2026-12-23T12:31:52.300Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement approved title and multiplayer changes with solo regression coverage."
  -
    type: "verify"
    at: "2026-12-23T12:40:02.197Z"
    author: "CODER"
    state: "ok"
    note: "812 default tests passed, 3 graphical startup checks and 4 installed-asset campaign and preview checks passed. Synthetic tests verify terrain, Quads and upgrades. Diff clean."
doc_version: 3
doc_updated_at: "2026-12-23T12:40:02.251Z"
doc_updated_by: "CODER"
description: "Shift the title menu up one row. Use campaign terrain and a yard with three quads per seat, and enable manual upgrades in multiplayer only. Preserve solo gameplay."
sections:
  Summary: "Title layout and multiplayer setup and progression."
  Scope: "Title UI, network terrain and roster, building upgrades, related tests. Preserve solo rules."
  Plan: "Move title rows and cursor up one stride. Source multiplayer terrain from campaign maps, place a yard and three Quads per seat, and expose upgrades from level zero. Test solo isolation."
  Verify Steps: "Run cargo test --offline for title, network setup, upgrades and solo regression coverage. Run git diff --check for whitespace."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T12:40:02.197Z — VERIFY — ok

    By: CODER

    Note: 812 default tests passed, 3 graphical startup checks and 4 installed-asset campaign and preview checks passed. Synthetic tests verify terrain, Quads and upgrades. Diff clean.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T12:39:55.940Z, excerpt_hash=sha256:fd5782604f7db7327f7bcec38661347c1d30af3a1ff5cdab1337f93ade844a90

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231231-9DMEWR/blueprint/resolved-snapshot.json
    - old_digest: cfa4bd00d33fd80100c472975ec723a8183ee0ae85fe68dd25f78848f08c7e2e
    - current_digest: cfa4bd00d33fd80100c472975ec723a8183ee0ae85fe68dd25f78848f08c7e2e
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231231-9DMEWR

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612231231-9DMEWR
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped implementation commit."
  Findings: |-
    Command: cargo test --offline
    Result: pass
    Evidence: 812 passed, 54 ignored, zero failures. Initial failures from legacy starting units were fixed with synthetic setup.
    Scope: menu rows and input, map selection, all rosters, upgrade chains and solo regression suite.

    Command: cargo test --offline --features graphical --bin openburseg startup
    Result: pass
    Evidence: 3 passed, 9 ignored.
    Scope: graphical startup integration.

    Command: cargo test --offline --lib -- --ignored stock_world_rosters_and_reserve_links native_campaign_harvest_victory_and_reload native_gameplay_chain_atreides_first_mission_return stock_preview_rasters_match_engine_ground_rendering
    Result: pass
    Evidence: 4 passed. Local-only multiplayer smoke also confirmed both terrain layouts after moving a blocked spawn.
    Scope: local asset loading, campaign economy, rosters and title preview. No assets or extracted scenario bytes included in changes.

    Command: git diff --check
    Result: pass
    Evidence: no whitespace errors.
    Scope: scoped changes including the updated multiplayer instructions.
id_source: "generated"
---
## Summary

Title layout and multiplayer setup and progression.

## Scope

Title UI, network terrain and roster, building upgrades, related tests. Preserve solo rules.

## Plan

Move title rows and cursor up one stride. Source multiplayer terrain from campaign maps, place a yard and three Quads per seat, and expose upgrades from level zero. Test solo isolation.

## Verify Steps

Run cargo test --offline for title, network setup, upgrades and solo regression coverage. Run git diff --check for whitespace.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T12:40:02.197Z — VERIFY — ok

By: CODER

Note: 812 default tests passed, 3 graphical startup checks and 4 installed-asset campaign and preview checks passed. Synthetic tests verify terrain, Quads and upgrades. Diff clean.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T12:39:55.940Z, excerpt_hash=sha256:fd5782604f7db7327f7bcec38661347c1d30af3a1ff5cdab1337f93ade844a90

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231231-9DMEWR/blueprint/resolved-snapshot.json
- old_digest: cfa4bd00d33fd80100c472975ec723a8183ee0ae85fe68dd25f78848f08c7e2e
- current_digest: cfa4bd00d33fd80100c472975ec723a8183ee0ae85fe68dd25f78848f08c7e2e
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231231-9DMEWR

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612231231-9DMEWR
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped implementation commit.

## Findings

Command: cargo test --offline
Result: pass
Evidence: 812 passed, 54 ignored, zero failures. Initial failures from legacy starting units were fixed with synthetic setup.
Scope: menu rows and input, map selection, all rosters, upgrade chains and solo regression suite.

Command: cargo test --offline --features graphical --bin openburseg startup
Result: pass
Evidence: 3 passed, 9 ignored.
Scope: graphical startup integration.

Command: cargo test --offline --lib -- --ignored stock_world_rosters_and_reserve_links native_campaign_harvest_victory_and_reload native_gameplay_chain_atreides_first_mission_return stock_preview_rasters_match_engine_ground_rendering
Result: pass
Evidence: 4 passed. Local-only multiplayer smoke also confirmed both terrain layouts after moving a blocked spawn.
Scope: local asset loading, campaign economy, rosters and title preview. No assets or extracted scenario bytes included in changes.

Command: git diff --check
Result: pass
Evidence: no whitespace errors.
Scope: scoped changes including the updated multiplayer instructions.
