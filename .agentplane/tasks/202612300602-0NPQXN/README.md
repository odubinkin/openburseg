---
id: "202612300602-0NPQXN"
title: "Align multiplayer controls with campaign input"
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
  updated_at: "2026-12-30T06:02:18.376Z"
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
    body: "Start: Align multiplayer control dispatch with campaign while retaining authoritative network orders."
events:
  -
    type: "status"
    at: "2026-12-30T06:02:18.764Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Align multiplayer control dispatch with campaign while retaining authoritative network orders."
doc_version: 3
doc_updated_at: "2026-12-30T06:02:18.764Z"
doc_updated_by: "CODER"
description: "Use campaign pointer and camera geometry, selection shortcuts, placement transitions, production input, zoom and menu shortcuts in multiplayer. Update controls documentation and tests."
sections:
  Summary: |-
    Align multiplayer controls with campaign input

    Use campaign pointer and camera geometry, selection shortcuts, placement transitions, production input, zoom and menu shortcuts in multiplayer. Update controls documentation and tests.
  Scope: |-
    - In scope: Use campaign pointer and camera geometry, selection shortcuts, placement transitions, production input, zoom and menu shortcuts in multiplayer. Update controls documentation and tests.
    - Out of scope: unrelated refactors not required for "Align multiplayer controls with campaign input".
  Plan: "Match campaign targeting, physical pointer ownership, focus guards and recall, placement and portrait transitions, production panel edges, zoom coverage and P menu. Keep multiplayer authority and live simulation. Share mechanisms, document and test."
  Verify Steps: "Run cargo test --offline --features graphical --bin openburseg pointer, cargo test --offline --lib network, cargo check --offline --features graphical --bin openburseg for native and wasm32-unknown-unknown and git diff --check. Cover pointer confirmation, panel and focus transitions."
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

Align multiplayer controls with campaign input

Use campaign pointer and camera geometry, selection shortcuts, placement transitions, production input, zoom and menu shortcuts in multiplayer. Update controls documentation and tests.

## Scope

- In scope: Use campaign pointer and camera geometry, selection shortcuts, placement transitions, production input, zoom and menu shortcuts in multiplayer. Update controls documentation and tests.
- Out of scope: unrelated refactors not required for "Align multiplayer controls with campaign input".

## Plan

Match campaign targeting, physical pointer ownership, focus guards and recall, placement and portrait transitions, production panel edges, zoom coverage and P menu. Keep multiplayer authority and live simulation. Share mechanisms, document and test.

## Verify Steps

Run cargo test --offline --features graphical --bin openburseg pointer, cargo test --offline --lib network, cargo check --offline --features graphical --bin openburseg for native and wasm32-unknown-unknown and git diff --check. Cover pointer confirmation, panel and focus transitions.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
