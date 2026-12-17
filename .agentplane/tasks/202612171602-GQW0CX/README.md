---
id: "202612171602-GQW0CX"
title: "Smooth return to the main construction yard on H or Y"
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
  updated_at: "2026-12-17T16:02:31.668Z"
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
    body: "Start: Add H and Y camera movement with independent tests and glossary entries."
events:
  -
    type: "status"
    at: "2026-12-17T16:02:32.269Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Add H and Y camera movement with independent tests and glossary entries."
doc_version: 3
doc_updated_at: "2026-12-17T16:05:13.739Z"
doc_updated_by: "CODER"
description: "Pan the camera rapidly and smoothly to the player construction yard from gameplay, preserve selection, and list H and Y in Controls."
sections:
  Summary: "Return to base on H or gamepad Y with a short smooth pan."
  Scope: "Gameplay camera, native and browser input, control glossaries, documentation and tests."
  Plan: "Implement a quick smooth gameplay pan on H and Y, preserve selection, update both Controls pages, and verify native and browser behavior."
  Verify Steps: |-
    - cargo test --locked -p openburseg --features graphical --bin openburseg
    - cargo test --locked -p openburseg --lib pause::
    - cargo check --locked -p openburseg --features graphical --bin openburseg
    - cargo check --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
    - node --test web/gamepad.test.cjs
    - cargo run --locked --target-dir target/source-check -p openburseg-source-check
    - git diff --check
  Verification: "Pending camera and input checks."
  Rollback Plan: "Revert the return to base implementation commit."
  Findings: "Initial source check flagged the local TICKS constant without a summary. Add the duration comment and rerun the check."
id_source: "generated"
---
## Summary

Return to base on H or gamepad Y with a short smooth pan.

## Scope

Gameplay camera, native and browser input, control glossaries, documentation and tests.

## Plan

Implement a quick smooth gameplay pan on H and Y, preserve selection, update both Controls pages, and verify native and browser behavior.

## Verify Steps

- cargo test --locked -p openburseg --features graphical --bin openburseg
- cargo test --locked -p openburseg --lib pause::
- cargo check --locked -p openburseg --features graphical --bin openburseg
- cargo check --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
- node --test web/gamepad.test.cjs
- cargo run --locked --target-dir target/source-check -p openburseg-source-check
- git diff --check

## Verification

Pending camera and input checks.

## Rollback Plan

Revert the return to base implementation commit.

## Findings

Initial source check flagged the local TICKS constant without a summary. Add the duration comment and rerun the check.
