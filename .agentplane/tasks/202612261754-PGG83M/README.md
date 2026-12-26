---
id: "202612261754-PGG83M"
title: "Restore multiplayer aircraft visibility, starport orders and gamepad menus"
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
  updated_at: "2026-12-26T17:54:53.450Z"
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
    body: "Start: Trace campaign and multiplayer differences and implement approved regression fixes."
  -
    author: "CODER"
    body: "Blocked: Commit subject must use the code tag according to commit-msg validation."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
events:
  -
    type: "status"
    at: "2026-12-26T17:54:54.082Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Trace campaign and multiplayer differences and implement approved regression fixes."
  -
    type: "status"
    at: "2026-12-26T18:01:09.520Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Commit subject must use the code tag according to commit-msg validation."
  -
    type: "status"
    at: "2026-12-26T18:01:15.609Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-26T18:01:15.609Z"
doc_updated_by: "CODER"
description: "Align aircraft exploration and repeated starport deliveries with campaign, handle B and Start and results navigation, remove manual refresh buttons."
sections:
  Summary: |-
    Restore multiplayer aircraft visibility, starport orders and gamepad menus

    Align aircraft exploration and repeated starport deliveries with campaign, handle B and Start and results navigation, remove manual refresh buttons.
  Scope: |-
    - In scope: Align aircraft exploration and repeated starport deliveries with campaign, handle B and Start and results navigation, remove manual refresh buttons.
    - Out of scope: unrelated refactors not required for "Restore multiplayer aircraft visibility, starport orders and gamepad menus".
  Plan: "Compare campaign visibility and market delivery with multiplayer. Fix aircraft, repeated purchases and gamepad controls, remove both manual refresh buttons. Add regression tests and verify offline."
  Verify Steps: |-
    1. Run cargo test --offline for aircraft exploration, starport delivery and gamepad controls. Expect regression tests and existing suite to pass.
    2. Run git diff --check and review both menus for absence of manual refresh and preservation of automatic recovery.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    Command: cargo test --offline
    Result: pass
    Evidence: 826 passed including owner-only scouting and zero-radius transports.
    Scope: engine, network, extractor and integration tests.

    Command: cargo check --offline --features graphical --bin openburseg
    Result: pass
    Evidence: graphical client compiled.
    Scope: live host and guest controls.

    Command: cargo test --offline --features graphical --bin openburseg
    Result: pass
    Evidence: 76 passed including results menu focus.
    Scope: controller and display logic. No physical gamepad or live peer session exercised.

    Command: cargo test --offline --lib stock_guest_starport -- --ignored
    Result: pass
    Evidence: two separate purchases delivered on the normal timer, rejection during unloading with no debit, purchase accepted after departure.
    Scope: stock guest simulation and projected panel. Missing accepted cargo was not reproduced. Existing HUD bar uses replicated countdown.

    Command: git diff --check
    Result: pass
    Evidence: clean diff. Both manual refresh buttons removed. Automatic client requests retained.
    Scope: reviewed source changes. Stock aircraft both have zero table sight. Multiplayer ornithopters use a two-cell minimum based on launch visibility. Exact campaign equivalence is unconfirmed.

    Commit hook rejected multiplayer as a subject scope. Use the task tag code.
id_source: "generated"
---
## Summary

Restore multiplayer aircraft visibility, starport orders and gamepad menus

Align aircraft exploration and repeated starport deliveries with campaign, handle B and Start and results navigation, remove manual refresh buttons.

## Scope

- In scope: Align aircraft exploration and repeated starport deliveries with campaign, handle B and Start and results navigation, remove manual refresh buttons.
- Out of scope: unrelated refactors not required for "Restore multiplayer aircraft visibility, starport orders and gamepad menus".

## Plan

Compare campaign visibility and market delivery with multiplayer. Fix aircraft, repeated purchases and gamepad controls, remove both manual refresh buttons. Add regression tests and verify offline.

## Verify Steps

1. Run cargo test --offline for aircraft exploration, starport delivery and gamepad controls. Expect regression tests and existing suite to pass.
2. Run git diff --check and review both menus for absence of manual refresh and preservation of automatic recovery.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Command: cargo test --offline
Result: pass
Evidence: 826 passed including owner-only scouting and zero-radius transports.
Scope: engine, network, extractor and integration tests.

Command: cargo check --offline --features graphical --bin openburseg
Result: pass
Evidence: graphical client compiled.
Scope: live host and guest controls.

Command: cargo test --offline --features graphical --bin openburseg
Result: pass
Evidence: 76 passed including results menu focus.
Scope: controller and display logic. No physical gamepad or live peer session exercised.

Command: cargo test --offline --lib stock_guest_starport -- --ignored
Result: pass
Evidence: two separate purchases delivered on the normal timer, rejection during unloading with no debit, purchase accepted after departure.
Scope: stock guest simulation and projected panel. Missing accepted cargo was not reproduced. Existing HUD bar uses replicated countdown.

Command: git diff --check
Result: pass
Evidence: clean diff. Both manual refresh buttons removed. Automatic client requests retained.
Scope: reviewed source changes. Stock aircraft both have zero table sight. Multiplayer ornithopters use a two-cell minimum based on launch visibility. Exact campaign equivalence is unconfirmed.

Commit hook rejected multiplayer as a subject scope. Use the task tag code.
