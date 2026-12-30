---
id: "202612300556-0VA2KE"
title: "Preserve multiplayer box selection over the minimap"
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
  updated_at: "2026-12-30T05:56:56.025Z"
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
    body: "Start: Share minimap pointer routing with campaign and cover selection releases in graphical tests."
events:
  -
    type: "status"
    at: "2026-12-30T05:56:56.603Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Share minimap pointer routing with campaign and cover selection releases in graphical tests."
doc_version: 3
doc_updated_at: "2026-12-30T05:56:56.603Z"
doc_updated_by: "CODER"
description: "Share the campaign pointer behavior when releasing a battlefield selection over radar and test normal minimap input."
sections:
  Summary: |-
    Preserve multiplayer box selection over the minimap

    Share the campaign pointer behavior when releasing a battlefield selection over radar and test normal minimap input.
  Scope: |-
    - In scope: Share the campaign pointer behavior when releasing a battlefield selection over radar and test normal minimap input.
    - Out of scope: unrelated refactors not required for "Preserve multiplayer box selection over the minimap".
  Plan: "Share campaign pointer masking between campaign and multiplayer. Keep radar clicks and inactive input masked, retain drag releases over radar, and add pointer regression coverage."
  Verify Steps: "Run cargo test --offline --features graphical --bin openburseg pointer, cargo check --offline --features graphical --bin openburseg for native and wasm32-unknown-unknown, and git diff --check. Verify battlefield drag release over radar and normal radar presses."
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

Preserve multiplayer box selection over the minimap

Share the campaign pointer behavior when releasing a battlefield selection over radar and test normal minimap input.

## Scope

- In scope: Share the campaign pointer behavior when releasing a battlefield selection over radar and test normal minimap input.
- Out of scope: unrelated refactors not required for "Preserve multiplayer box selection over the minimap".

## Plan

Share campaign pointer masking between campaign and multiplayer. Keep radar clicks and inactive input masked, retain drag releases over radar, and add pointer regression coverage.

## Verify Steps

Run cargo test --offline --features graphical --bin openburseg pointer, cargo check --offline --features graphical --bin openburseg for native and wasm32-unknown-unknown, and git diff --check. Verify battlefield drag release over radar and normal radar presses.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
