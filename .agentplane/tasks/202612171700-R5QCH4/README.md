---
id: "202612171700-R5QCH4"
title: "Cycle friendly buildings and units with gamepad bumpers"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
mutation_scope: "code"
verify:
  - "cargo build --locked -p openburseg --features graphical --bin openburseg"
  - "cargo build --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown"
  - "cargo run --locked --target-dir target/source-check -p openburseg-source-check"
  - "cargo test --locked -p openburseg --features graphical --bin openburseg"
  - "cargo test --locked -p openburseg --lib presentation::pause"
  - "git diff --check"
  - "node web/gamepad.test.cjs"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T17:00:30.043Z"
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
    body: "Start: Implement approved shoulder selection and smooth panning for native and web controllers."
events:
  -
    type: "status"
    at: "2026-12-17T17:00:30.659Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement approved shoulder selection and smooth panning for native and web controllers."
doc_version: 3
doc_updated_at: "2026-12-17T17:00:30.659Z"
doc_updated_by: "CODER"
description: "Use LB and RB to select the previous or next owned building by default or a single friendly unit from unit or group focus. Pan smoothly and document the bindings."
sections:
  Summary: |-
    Cycle friendly buildings and units with gamepad bumpers

    Use LB and RB to select the previous or next owned building by default or a single friendly unit from unit or group focus. Pan smoothly and document the bindings.
  Scope: |-
    - In scope: Use LB and RB to select the previous or next owned building by default or a single friendly unit from unit or group focus. Pan smoothly and document the bindings.
    - Out of scope: unrelated refactors not required for "Cycle friendly buildings and units with gamepad bumpers".
  Plan: "Map LB/RB edges in desktop and browser. Cycle live friendly buildings or units by focus, collapse groups to one and smoothly pan to that target. Update Controls. Test wrapping, ownership, group cycling, bindings and builds."
  Verify Steps: |-
    - cargo test --locked -p openburseg --features graphical --bin openburseg
    - cargo test --locked -p openburseg --lib presentation::pause
    - node web/gamepad.test.cjs
    - cargo build --locked -p openburseg --features graphical --bin openburseg
    - cargo build --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
    - cargo run --locked --target-dir target/source-check -p openburseg-source-check
    - git diff --check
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

Cycle friendly buildings and units with gamepad bumpers

Use LB and RB to select the previous or next owned building by default or a single friendly unit from unit or group focus. Pan smoothly and document the bindings.

## Scope

- In scope: Use LB and RB to select the previous or next owned building by default or a single friendly unit from unit or group focus. Pan smoothly and document the bindings.
- Out of scope: unrelated refactors not required for "Cycle friendly buildings and units with gamepad bumpers".

## Plan

Map LB/RB edges in desktop and browser. Cycle live friendly buildings or units by focus, collapse groups to one and smoothly pan to that target. Update Controls. Test wrapping, ownership, group cycling, bindings and builds.

## Verify Steps

- cargo test --locked -p openburseg --features graphical --bin openburseg
- cargo test --locked -p openburseg --lib presentation::pause
- node web/gamepad.test.cjs
- cargo build --locked -p openburseg --features graphical --bin openburseg
- cargo build --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
- cargo run --locked --target-dir target/source-check -p openburseg-source-check
- git diff --check

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
