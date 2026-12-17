---
id: "202612171654-PPGA5E"
title: "Show the battlefield cursor until mouse box selection begins"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 6
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T16:55:14.766Z"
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
    body: "Start: Restore battlefield cursor and synchronize arrow visibility with mouse rectangle selection."
events:
  -
    type: "status"
    at: "2026-12-17T16:55:15.375Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Restore battlefield cursor and synchronize arrow visibility with mouse rectangle selection."
doc_version: 3
doc_updated_at: "2026-12-17T16:58:04.751Z"
doc_updated_by: "CODER"
description: "Restore the game cursor for Modern mouse input in Classic and Extended, show the arrow during a real box drag and restore the cursor on release or cancellation."
sections:
  Summary: "Show the ordinary game cursor over the battlefield until a mouse selection rectangle is active."
  Scope: "Mouse gesture state, battlefield cursor presentation, Classic and Extended rendering and tests. Preserve other cursor modes."
  Plan: "Restore normal mouse frame cursor, switch to arrow only during a selection box, test immediate return on release or cancel and build desktop and browser targets."
  Verify Steps: |-
    - cargo test --locked -p openburseg --features graphical --bin openburseg
    - cargo test --locked -p openburseg --lib presentation::live
    - cargo build --locked -p openburseg --features graphical --bin openburseg
    - cargo build --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
    - cargo run --locked --target-dir target/source-check -p openburseg-source-check
    - git diff --check
  Verification: "Pending presentation and host checks."
  Rollback Plan: "Revert the mouse cursor implementation commit."
  Findings: "Initial host test compilation found a test module name collision. Qualify the host pointer helper and repeat the test suite."
id_source: "generated"
---
## Summary

Show the ordinary game cursor over the battlefield until a mouse selection rectangle is active.

## Scope

Mouse gesture state, battlefield cursor presentation, Classic and Extended rendering and tests. Preserve other cursor modes.

## Plan

Restore normal mouse frame cursor, switch to arrow only during a selection box, test immediate return on release or cancel and build desktop and browser targets.

## Verify Steps

- cargo test --locked -p openburseg --features graphical --bin openburseg
- cargo test --locked -p openburseg --lib presentation::live
- cargo build --locked -p openburseg --features graphical --bin openburseg
- cargo build --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
- cargo run --locked --target-dir target/source-check -p openburseg-source-check
- git diff --check

## Verification

Pending presentation and host checks.

## Rollback Plan

Revert the mouse cursor implementation commit.

## Findings

Initial host test compilation found a test module name collision. Qualify the host pointer helper and repeat the test suite.
