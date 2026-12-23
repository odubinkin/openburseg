---
id: "202612231106-2B7PFK"
title: "Suppress browser context menu on the game canvas"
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
  updated_at: "2026-12-23T11:07:17.319Z"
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
    body: "Start: Fix canvas context menu handling and verify browser behavior locally."
events:
  -
    type: "status"
    at: "2026-12-23T11:07:17.765Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Fix canvas context menu handling and verify browser behavior locally."
doc_version: 3
doc_updated_at: "2026-12-23T11:07:17.765Z"
doc_updated_by: "CODER"
description: "Cancel canvas contextmenu without interfering with game mouse input and replace the smoke test workaround with an assertion."
sections:
  Summary: |-
    Suppress browser context menu on the game canvas

    Cancel canvas contextmenu without interfering with game mouse input and replace the smoke test workaround with an assertion.
  Scope: |-
    - In scope: Cancel canvas contextmenu without interfering with game mouse input and replace the smoke test workaround with an assertion.
    - Out of scope: unrelated refactors not required for "Suppress browser context menu on the game canvas".
  Plan: "Cancel contextmenu only on #glcanvas in web/index.html. Replace test suppression in tools/smoke_web.cjs with a pre-pack assertion. Verify locally and commit on main."
  Verify Steps: |-
    1. Run node --check tools/smoke_web.cjs and git diff --check. Expect no errors.
    2. Exercise the web canvas in local Chromium using the updated HTML. Confirm contextmenu is canceled on the canvas, right mouse events still arrive and the page outside the canvas retains its default menu.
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

Suppress browser context menu on the game canvas

Cancel canvas contextmenu without interfering with game mouse input and replace the smoke test workaround with an assertion.

## Scope

- In scope: Cancel canvas contextmenu without interfering with game mouse input and replace the smoke test workaround with an assertion.
- Out of scope: unrelated refactors not required for "Suppress browser context menu on the game canvas".

## Plan

Cancel contextmenu only on #glcanvas in web/index.html. Replace test suppression in tools/smoke_web.cjs with a pre-pack assertion. Verify locally and commit on main.

## Verify Steps

1. Run node --check tools/smoke_web.cjs and git diff --check. Expect no errors.
2. Exercise the web canvas in local Chromium using the updated HTML. Confirm contextmenu is canceled on the canvas, right mouse events still arrive and the page outside the canvas retains its default menu.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
