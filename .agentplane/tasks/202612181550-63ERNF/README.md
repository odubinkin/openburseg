---
id: "202612181550-63ERNF"
title: "Use a shared three-second menu pointer timeout in 0.4.0"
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
  updated_at: "2026-12-18T15:50:31.828Z"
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
    body: "Start: implement the approved session-wide menu timeout and local 0.4.0 minor bump."
events:
  -
    type: "status"
    at: "2026-12-18T15:50:33.268Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: implement the approved session-wide menu timeout and local 0.4.0 minor bump."
doc_version: 3
doc_updated_at: "2026-12-18T15:50:44.519Z"
doc_updated_by: "CODER"
description: "Hide arrow until mouse motion, expire after three idle seconds independent of screens and gamepad input, preserve gameplay and hover semantics, bump minor and run local CI."
sections:
  Summary: "Use one inactivity timer for the menu arrow in 0.4.0."
  Scope: "Host visibility across startup, menus and dialogs, motion and controller tests, local Cargo version 0.4.0. Latest user clarification supersedes the initial plan for gamepad input. Keep immediate hiding on gamepad presses and wait for new mouse movement."
  Plan: "Replace menu and controller visibility resets with one three-second timeout. Test initial state, motion, expiration, dialog transitions and gameplay isolation. Set local version 0.4.0 and check local CI."
  Verify Steps: "Run cargo test --offline --locked -p openburseg --features graphical --bin openburseg, source-check, public coverage with browser checks, workspace Rustdoc, version parity and git diff --check. Limit offline packaging metadata to wasm32 as needed."
  Verification: "Pending execution."
  Rollback Plan: "Revert the implementation commit to restore 0.3.5 behavior."
  Findings: "Startup may sample twice per displayed frame."
id_source: "generated"
---
## Summary

Use one inactivity timer for the menu arrow in 0.4.0.

## Scope

Host visibility across startup, menus and dialogs, motion and controller tests, local Cargo version 0.4.0. Latest user clarification supersedes the initial plan for gamepad input. Keep immediate hiding on gamepad presses and wait for new mouse movement.

## Plan

Replace menu and controller visibility resets with one three-second timeout. Test initial state, motion, expiration, dialog transitions and gameplay isolation. Set local version 0.4.0 and check local CI.

## Verify Steps

Run cargo test --offline --locked -p openburseg --features graphical --bin openburseg, source-check, public coverage with browser checks, workspace Rustdoc, version parity and git diff --check. Limit offline packaging metadata to wasm32 as needed.

## Verification

Pending execution.

## Rollback Plan

Revert the implementation commit to restore 0.3.5 behavior.

## Findings

Startup may sample twice per displayed frame.
