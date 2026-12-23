---
id: "202612230559-WRCVCD"
title: "Enable browser fullscreen in game settings"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T05:59:21.371Z"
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
    body: "Start: Connect the existing window mode selector to the browser fullscreen API."
events:
  -
    type: "status"
    at: "2026-12-23T05:59:22.017Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Connect the existing window mode selector to the browser fullscreen API."
doc_version: 3
doc_updated_at: "2026-12-23T05:59:22.017Z"
doc_updated_by: "CODER"
description: "Use browser fullscreen from the existing window mode option and reflect external exits without changing desktop behavior."
sections:
  Summary: "Allow web players to hide browser chrome via the existing fullscreen option."
  Scope: "Browser host settings, web bindings and regression tests. Preserve native window handling."
  Plan: "Expose browser capability and live fullscreen state, handle toggling and Esc exits, test web behavior and native settings."
  Verify Steps: "Run node --test web/*.test.cjs for fullscreen requests, exit, rejection and unsupported environments. Build openburseg offline for wasm32-unknown-unknown with graphical features. Run native graphical settings tests and git diff --check."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the fullscreen implementation commit to restore native-only mode selection."
  Findings: "Browser settings currently return no window mode on wasm32."
id_source: "generated"
---
## Summary

Allow web players to hide browser chrome via the existing fullscreen option.

## Scope

Browser host settings, web bindings and regression tests. Preserve native window handling.

## Plan

Expose browser capability and live fullscreen state, handle toggling and Esc exits, test web behavior and native settings.

## Verify Steps

Run node --test web/*.test.cjs for fullscreen requests, exit, rejection and unsupported environments. Build openburseg offline for wasm32-unknown-unknown with graphical features. Run native graphical settings tests and git diff --check.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the fullscreen implementation commit to restore native-only mode selection.

## Findings

Browser settings currently return no window mode on wasm32.
