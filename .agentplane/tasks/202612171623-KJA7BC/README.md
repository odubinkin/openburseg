---
id: "202612171623-KJA7BC"
title: "Complete gamepad selection, pause, pan and DualShock zoom"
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
doc_updated_at: "2026-12-17T16:29:25.659Z"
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
  Findings: "The user confirmed single-step trigger operation on DualShock 4 and requested repeat on hold. Tap steps immediately. Holding repeats after 200 ms and then every 80 ms. Both triggers together cancel. Controller reports and timing were simulated in tests. No physical repeat test was performed."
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

The user confirmed single-step trigger operation on DualShock 4 and requested repeat on hold. Tap steps immediately. Holding repeats after 200 ms and then every 80 ms. Both triggers together cancel. Controller reports and timing were simulated in tests. No physical repeat test was performed.
