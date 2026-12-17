---
id: "202612170434-8F9PPJ"
title: "Preserve Extended battlefield projection across building menus and handle Escape"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 11
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T04:34:20.063Z"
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
    body: "Start: preserve battlefield projection through building panels and route Escape through the existing modal flow."
  -
    author: "CODER"
    body: "Blocked: The pending exit flag was referenced before its modal field was declared."
  -
    author: "CODER"
    body: "Start: correct the local regression check and continue the approved building menu changes."
  -
    author: "CODER"
    body: "Blocked: The shared transition method needs host visibility for gameplay call sites."
  -
    author: "CODER"
    body: "Start: correct the local regression check and continue the approved building menu changes."
events:
  -
    type: "status"
    at: "2026-12-17T04:34:20.441Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: preserve battlefield projection through building panels and route Escape through the existing modal flow."
  -
    type: "status"
    at: "2026-12-17T04:35:51.325Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: The pending exit flag was referenced before its modal field was declared."
  -
    type: "status"
    at: "2026-12-17T04:35:51.765Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: correct the local regression check and continue the approved building menu changes."
  -
    type: "status"
    at: "2026-12-17T04:37:10.004Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: The shared transition method needs host visibility for gameplay call sites."
  -
    type: "status"
    at: "2026-12-17T04:37:10.435Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: correct the local regression check and continue the approved building menu changes."
doc_version: 3
doc_updated_at: "2026-12-17T04:37:10.435Z"
doc_updated_by: "CODER"
description: "Keep the Extended world projection during production and Starport transitions and route Escape through normal exit handling. Validate with synthetic GPU and host tests without embedding game data."
sections:
  Summary: |-
    Preserve Extended battlefield projection across building menus and handle Escape

    Keep the Extended world projection during production and Starport transitions and route Escape through normal exit handling. Validate with synthetic GPU and host tests without embedding game data.
  Scope: |-
    - In scope: Keep the Extended world projection during production and Starport transitions and route Escape through normal exit handling. Validate with synthetic GPU and host tests without embedding game data.
    - Out of scope: unrelated refactors not required for "Preserve Extended battlefield projection across building menus and handle Escape".
  Plan: "Retain the projected world and overlay through outgoing and returning building fades. Latch Escape through opening and motion, confirm the normal exit card for both panel types, and test host and device transitions."
  Verify Steps: |-
    1. Run the graphical host tests including local building exit and Starport cases.
    2. Run the release render_audit on desktop and WebGL for Extended fades and Classic parity.
    3. Check source rules and public provenance and inspect the staged diff.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    Command: cargo check --locked --features graphical --bin openburseg
    Result: fail
    Evidence: The shared transition method needs host visibility for gameplay call sites.
    Scope: Building menu regression checks.
id_source: "generated"
---
## Summary

Preserve Extended battlefield projection across building menus and handle Escape

Keep the Extended world projection during production and Starport transitions and route Escape through normal exit handling. Validate with synthetic GPU and host tests without embedding game data.

## Scope

- In scope: Keep the Extended world projection during production and Starport transitions and route Escape through normal exit handling. Validate with synthetic GPU and host tests without embedding game data.
- Out of scope: unrelated refactors not required for "Preserve Extended battlefield projection across building menus and handle Escape".

## Plan

Retain the projected world and overlay through outgoing and returning building fades. Latch Escape through opening and motion, confirm the normal exit card for both panel types, and test host and device transitions.

## Verify Steps

1. Run the graphical host tests including local building exit and Starport cases.
2. Run the release render_audit on desktop and WebGL for Extended fades and Classic parity.
3. Check source rules and public provenance and inspect the staged diff.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Command: cargo check --locked --features graphical --bin openburseg
Result: fail
Evidence: The shared transition method needs host visibility for gameplay call sites.
Scope: Building menu regression checks.
