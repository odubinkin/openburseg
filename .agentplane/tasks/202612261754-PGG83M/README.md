---
id: "202612261754-PGG83M"
title: "Restore multiplayer aircraft visibility, starport orders and gamepad menus"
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
events:
  -
    type: "status"
    at: "2026-12-26T17:54:54.082Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Trace campaign and multiplayer differences and implement approved regression fixes."
doc_version: 3
doc_updated_at: "2026-12-26T17:54:54.082Z"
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
  Findings: ""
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
