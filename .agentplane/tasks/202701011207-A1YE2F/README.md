---
id: "202701011207-A1YE2F"
title: "Restore smooth multiplayer building placement and correct camera shake drift"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 4
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2027-01-01T12:07:40.018Z"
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
    body: "Start: Reproduce repeated impact drift and restore continuous grid placement using the approved local plan."
events:
  -
    type: "status"
    at: "2027-01-01T12:07:47.130Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Reproduce repeated impact drift and restore continuous grid placement using the approved local plan."
doc_version: 3
doc_updated_at: "2027-01-01T12:07:47.130Z"
doc_updated_by: "CODER"
description: "Restore campaign-style continuous placement motion, correct persistent multiplayer shake displacement and verify overlapping impacts and alignment."
sections:
  Summary: "Restore smooth building placement and prevent persistent multiplayer camera displacement."
  Scope: "Local seat camera effects, placement projection and regression tests. Preserve game rules and network protocol."
  Plan: "Reproduce overlapping impacts and intermediate movement. Restore continuous motion and keep camera shake independent from grid placement. Run offline regression checks."
  Verify Steps: |-
    1. Run cargo test --offline --features graphical --bin openburseg shake to check overlapping impact recovery.
    2. Run cargo test --offline --lib placement to verify smooth motion and placement targeting.
    3. Run cargo fmt --all -- --check and git diff --check to verify formatting.
  Verification: "Pending offline regression checks."
  Rollback Plan: "Revert the scoped code commit and rerun placement tests."
  Findings: "The last projection change replaces intermediate cursor pixels with the selected cell origin."
id_source: "generated"
---
## Summary

Restore smooth building placement and prevent persistent multiplayer camera displacement.

## Scope

Local seat camera effects, placement projection and regression tests. Preserve game rules and network protocol.

## Plan

Reproduce overlapping impacts and intermediate movement. Restore continuous motion and keep camera shake independent from grid placement. Run offline regression checks.

## Verify Steps

1. Run cargo test --offline --features graphical --bin openburseg shake to check overlapping impact recovery.
2. Run cargo test --offline --lib placement to verify smooth motion and placement targeting.
3. Run cargo fmt --all -- --check and git diff --check to verify formatting.

## Verification

Pending offline regression checks.

## Rollback Plan

Revert the scoped code commit and rerun placement tests.

## Findings

The last projection change replaces intermediate cursor pixels with the selected cell origin.
