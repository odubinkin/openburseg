---
id: "202612171623-KJA7BC"
title: "Complete gamepad selection, pause, pan and DualShock zoom"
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
  updated_at: "2026-12-17T16:23:50.106Z"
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
    body: "Start: Complete gamepad controls and handle DualShock 4 analog triggers on macOS."
events:
  -
    type: "status"
    at: "2026-12-17T16:23:50.712Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Complete gamepad controls and handle DualShock 4 analog triggers on macOS."
doc_version: 3
doc_updated_at: "2026-12-17T16:23:50.712Z"
doc_updated_by: "CODER"
description: "Fix macOS DualShock 4 triggers, support Modern A-drag selection, Start pause and right stick scrolling, and update both Controls references with printable labels."
sections:
  Summary: "Complete the requested gamepad controls and fix unreadable help text."
  Scope: "Native and web input, Modern selection, zoom, navigation, pause, reference pages and tests."
  Plan: "Implement all five approved controller and help changes, test selection, pan, Start, triggers, build both targets and commit locally."
  Verify Steps: |-
    - cargo test --locked -p openburseg --features graphical --bin openburseg
    - cargo test --locked -p openburseg --lib pause::
    - cargo build --locked -p openburseg --features graphical --bin openburseg
    - cargo build --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
    - node --test web/gamepad.test.cjs
    - cargo run --locked --target-dir target/source-check -p openburseg-source-check
    - git diff --check
  Verification: "Pending host tests, native and web builds."
  Rollback Plan: "Revert the controller implementation commit."
  Findings: "The reported controller is a DualShock 4 on macOS."
id_source: "generated"
---
## Summary

Complete the requested gamepad controls and fix unreadable help text.

## Scope

Native and web input, Modern selection, zoom, navigation, pause, reference pages and tests.

## Plan

Implement all five approved controller and help changes, test selection, pan, Start, triggers, build both targets and commit locally.

## Verify Steps

- cargo test --locked -p openburseg --features graphical --bin openburseg
- cargo test --locked -p openburseg --lib pause::
- cargo build --locked -p openburseg --features graphical --bin openburseg
- cargo build --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
- node --test web/gamepad.test.cjs
- cargo run --locked --target-dir target/source-check -p openburseg-source-check
- git diff --check

## Verification

Pending host tests, native and web builds.

## Rollback Plan

Revert the controller implementation commit.

## Findings

The reported controller is a DualShock 4 on macOS.
