---
id: "202612231012-J8D0ZQ"
title: "Restore multiplayer harvesting, repairs, shroud edges and combat visuals"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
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
  state: "pending"
  updated_at: null
  updated_by: null
  note: null
  attempts: 0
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
doc_version: 3
doc_updated_at: "2026-12-23T10:12:47.370Z"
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
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: ""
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
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
