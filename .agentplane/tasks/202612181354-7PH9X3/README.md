---
id: "202612181354-7PH9X3"
title: "Fix pointer handoff and friendly group recall for 0.3.5"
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
  updated_at: "2026-12-18T13:54:38.330Z"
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
    body: "Start: implement approved host input and group recall changes with local patch bump."
events:
  -
    type: "status"
    at: "2026-12-18T13:54:44.341Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: implement approved host input and group recall changes with local patch bump."
doc_version: 3
doc_updated_at: "2026-12-18T14:01:05.477Z"
doc_updated_by: "CODER"
description: "Hide menu pointer until motion and on gamepad input, enlarge arrow and show during gamepad selection, center initial cursor, restrict recall to friendly units and bump local patch."
sections:
  Summary: "Improve mouse and gamepad transitions and friendly recall in 0.3.5."
  Scope: "Host pointer input and rendering across menus, dialogs and gameplay, native and browser gamepad masks, friendly selection memory, tests and Cargo metadata. Stationary mouse coordinates must not set menu focus. Local only."
  Plan: "Implement pointer visibility, larger selection arrow and centered start, friendly-only recall, offline regression tests and local version 0.3.5."
  Verify Steps: "Run cargo test --offline -p openburseg --features graphical --lib --bin openburseg for cursor and selection regressions. Check Cargo version parity and git diff --check."
  Verification: "Pending execution."
  Rollback Plan: "Revert the implementation commit to restore 0.3.4 and prior controls."
  Findings: "Enemy inspection currently replaces previous selection."
id_source: "generated"
---
## Summary

Improve mouse and gamepad transitions and friendly recall in 0.3.5.

## Scope

Host pointer input and rendering across menus, dialogs and gameplay, native and browser gamepad masks, friendly selection memory, tests and Cargo metadata. Stationary mouse coordinates must not set menu focus. Local only.

## Plan

Implement pointer visibility, larger selection arrow and centered start, friendly-only recall, offline regression tests and local version 0.3.5.

## Verify Steps

Run cargo test --offline -p openburseg --features graphical --lib --bin openburseg for cursor and selection regressions. Check Cargo version parity and git diff --check.

## Verification

Pending execution.

## Rollback Plan

Revert the implementation commit to restore 0.3.4 and prior controls.

## Findings

Enemy inspection currently replaces previous selection.
