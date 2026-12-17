---
id: "202612171438-AYDH5X"
title: "Fix battlefield mouse gestures and bump version to 0.3.1"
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
  updated_at: "2026-12-17T14:38:48.822Z"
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
    body: "Start: continue direct-mode task in current checkout."
events:
  -
    type: "status"
    at: "2026-12-17T14:38:53.365Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T14:38:53.365Z"
doc_updated_by: "CODER"
description: "Complete box selection over the radar, preserve radar click navigation and add viewport dragging, anchor inward Extended zoom under the pointer, and bump the local application version to 0.3.1."
sections:
  Summary: "Complete Modern battlefield selection through the radar overlay, add radar viewport dragging, and zoom toward the cursor. Set the local application version to 0.3.1."
  Scope: "Battlefield host pointer routing and camera navigation, live projection geometry, focused regression tests, and Cargo application version metadata."
  Plan: "Capture battlefield selection through release; preserve radar clicks and drag the radar viewport from a fixed grab offset; anchor inward zoom using the displayed projection; then bump the application crate to version 0.3.1 and run the local checks."
  Verify Steps: |-
    1. `cargo test --offline --locked -p openburseg --features graphical --bin openburseg --lib` covers release over the radar, radar click and drag, and inward zoom geometry.
    2. `cargo check --offline --locked -p openburseg --features graphical --bin openburseg` compiles the live graphical input path.
    3. `cargo run --offline --locked -p openburseg-source-check` validates repository Rust source quality.
    4. `cargo pkgid --offline --locked -p openburseg` reports the local application version 0.3.1.
  Verification: "Pending implementation."
  Rollback Plan: "Revert the task's local implementation and Cargo version changes."
  Findings: "No findings yet."
id_source: "generated"
---
## Summary

Complete Modern battlefield selection through the radar overlay, add radar viewport dragging, and zoom toward the cursor. Set the local application version to 0.3.1.

## Scope

Battlefield host pointer routing and camera navigation, live projection geometry, focused regression tests, and Cargo application version metadata.

## Plan

Capture battlefield selection through release; preserve radar clicks and drag the radar viewport from a fixed grab offset; anchor inward zoom using the displayed projection; then bump the application crate to version 0.3.1 and run the local checks.

## Verify Steps

1. `cargo test --offline --locked -p openburseg --features graphical --bin openburseg --lib` covers release over the radar, radar click and drag, and inward zoom geometry.
2. `cargo check --offline --locked -p openburseg --features graphical --bin openburseg` compiles the live graphical input path.
3. `cargo run --offline --locked -p openburseg-source-check` validates repository Rust source quality.
4. `cargo pkgid --offline --locked -p openburseg` reports the local application version 0.3.1.

## Verification

Pending implementation.

## Rollback Plan

Revert the task's local implementation and Cargo version changes.

## Findings

No findings yet.
