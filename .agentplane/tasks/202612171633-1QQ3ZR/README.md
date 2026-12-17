---
id: "202612171633-1QQ3ZR"
title: "Smooth gamepad zoom at render cadence"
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
  updated_at: "2026-12-17T16:33:37.583Z"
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
    body: "Start: Implement continuous trigger zoom with fractional projection and frame-rate tests."
events:
  -
    type: "status"
    at: "2026-12-17T16:33:38.198Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement continuous trigger zoom with fractional projection and frame-rate tests."
doc_version: 3
doc_updated_at: "2026-12-17T16:33:38.198Z"
doc_updated_by: "CODER"
description: "Interpolate a short L2/R2 tap and continuously zoom on hold at the current sustained speed. Preserve keyboard and wheel behavior and test multiple render rates."
sections:
  Summary: "Smooth gamepad zoom in Extended view."
  Scope: "Trigger input, renderer zoom calculation and tests. Preserve keyboard and wheel steps."
  Plan: "Replace held trigger repeats with smooth per-frame zoom. Keep single taps, limits, keyboard and mouse behavior. Test and build both targets."
  Verify Steps: |-
    - cargo test --locked -p openburseg --features graphical --bin openburseg
    - cargo build --locked -p openburseg --features graphical --bin openburseg
    - cargo build --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
    - cargo run --locked --target-dir target/source-check -p openburseg-source-check
    - git diff --check
  Verification: "Pending tests and builds."
  Rollback Plan: "Revert the smooth zoom implementation commit."
  Findings: "Use simulated input at 30, 60 and 120 frames per second."
id_source: "generated"
---
## Summary

Smooth gamepad zoom in Extended view.

## Scope

Trigger input, renderer zoom calculation and tests. Preserve keyboard and wheel steps.

## Plan

Replace held trigger repeats with smooth per-frame zoom. Keep single taps, limits, keyboard and mouse behavior. Test and build both targets.

## Verify Steps

- cargo test --locked -p openburseg --features graphical --bin openburseg
- cargo build --locked -p openburseg --features graphical --bin openburseg
- cargo build --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
- cargo run --locked --target-dir target/source-check -p openburseg-source-check
- git diff --check

## Verification

Pending tests and builds.

## Rollback Plan

Revert the smooth zoom implementation commit.

## Findings

Use simulated input at 30, 60 and 120 frames per second.
