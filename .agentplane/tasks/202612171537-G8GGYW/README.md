---
id: "202612171537-G8GGYW"
title: "Support modern gamepads in native and web hosts"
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
  updated_at: "2026-12-17T15:37:47.963Z"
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
    body: "Start: Implement approved gamepad support on gamepad and verify native and web input."
events:
  -
    type: "status"
    at: "2026-12-17T15:37:48.558Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement approved gamepad support on gamepad and verify native and web input."
doc_version: 3
doc_updated_at: "2026-12-17T15:41:12.915Z"
doc_updated_by: "CODER"
description: "Route stick and D-pad through keyboard cursor and menu navigation, A/B through confirm and cancel, and triggers through map zoom."
sections:
  Summary: "Enable modern controllers in gameplay and menus."
  Scope: "Graphical host, web bindings, dependencies, build support, controls documentation and tests."
  Plan: "Add native and web input adapters, integrate keyboard-style cursor movement, menu navigation, A/B and trigger zoom, document controls and run declared tests."
  Verify Steps: |-
    - cargo test --locked -p openburseg --features graphical --bin openburseg
    - cargo check --locked -p openburseg --features graphical --bin openburseg
    - cargo check --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
    - node --test web/gamepad.test.cjs
    - git diff --check
  Verification: "Pending host and web checks."
  Rollback Plan: "Revert the gamepad implementation commit and restore the previous dependency lock."
  Findings: "Extra source-check found missing Rustdoc return descriptions in new helpers. Add the required descriptions and rerun before verification. Physical controller testing remains unverified."
id_source: "generated"
---
## Summary

Enable modern controllers in gameplay and menus.

## Scope

Graphical host, web bindings, dependencies, build support, controls documentation and tests.

## Plan

Add native and web input adapters, integrate keyboard-style cursor movement, menu navigation, A/B and trigger zoom, document controls and run declared tests.

## Verify Steps

- cargo test --locked -p openburseg --features graphical --bin openburseg
- cargo check --locked -p openburseg --features graphical --bin openburseg
- cargo check --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
- node --test web/gamepad.test.cjs
- git diff --check

## Verification

Pending host and web checks.

## Rollback Plan

Revert the gamepad implementation commit and restore the previous dependency lock.

## Findings

Extra source-check found missing Rustdoc return descriptions in new helpers. Add the required descriptions and rerun before verification. Physical controller testing remains unverified.
