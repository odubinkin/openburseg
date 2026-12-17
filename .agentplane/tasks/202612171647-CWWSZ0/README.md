---
id: "202612171647-CWWSZ0"
title: "Protect gamepad orders from residual stick movement"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 7
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T16:47:57.701Z"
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
    body: "Start: Distinguish residual stick motion from intentional gamepad selection and verify orders."
events:
  -
    type: "status"
    at: "2026-12-17T16:47:58.306Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Distinguish residual stick motion from intentional gamepad selection and verify orders."
doc_version: 3
doc_updated_at: "2026-12-17T16:50:02.129Z"
doc_updated_by: "CODER"
description: "Preserve the A press target for selected units during the first 150 ms of stick motion. Require continued movement for a selection box and preserve cancellation."
sections:
  Summary: "Prevent accidental group reselection when giving an order while releasing the stick."
  Scope: "Modern gamepad and mouse orders, selection preview and host tests. The user also requested protection against small mouse drags during the same input fix."
  Plan: "Protect orders for 150 ms on A during stick travel. Keep the original target and require movement after the grace period to draw a rectangle. Verify selection and cancellation."
  Verify Steps: |-
    - cargo test --locked -p openburseg --features graphical --bin openburseg
    - cargo check --locked -p openburseg --features graphical --bin openburseg
    - cargo check --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
    - cargo run --locked --target-dir target/source-check -p openburseg-source-check
    - git diff --check
  Verification: "Pending tests and compile checks."
  Rollback Plan: "Revert the gesture fix commit."
  Findings: "Initial host run passed both order tests but the preview test dragged horizontally and produced a zero-height outline. Verify the rectangle preview with diagonal movement."
id_source: "generated"
---
## Summary

Prevent accidental group reselection when giving an order while releasing the stick.

## Scope

Modern gamepad and mouse orders, selection preview and host tests. The user also requested protection against small mouse drags during the same input fix.

## Plan

Protect orders for 150 ms on A during stick travel. Keep the original target and require movement after the grace period to draw a rectangle. Verify selection and cancellation.

## Verify Steps

- cargo test --locked -p openburseg --features graphical --bin openburseg
- cargo check --locked -p openburseg --features graphical --bin openburseg
- cargo check --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
- cargo run --locked --target-dir target/source-check -p openburseg-source-check
- git diff --check

## Verification

Pending tests and compile checks.

## Rollback Plan

Revert the gesture fix commit.

## Findings

Initial host run passed both order tests but the preview test dragged horizontally and produced a zero-height outline. Verify the rectangle preview with diagonal movement.
