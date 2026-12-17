---
id: "202612171238-WWYQXJ"
title: "Add modern and classic mouse controls"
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
  updated_at: "2026-12-17T12:38:20.276Z"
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
    body: "Start: Implement approved controls settings and modern mouse commands with synthetic coverage."
events:
  -
    type: "status"
    at: "2026-12-17T12:38:21.254Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement approved controls settings and modern mouse commands with synthetic coverage."
doc_version: 3
doc_updated_at: "2026-12-17T12:38:21.254Z"
doc_updated_by: "CODER"
description: "Add persistent controls settings, modern selection and group commands, left hand mapping and move Exit Game last. Synthetic tests only."
sections:
  Summary: |-
    Add modern and classic mouse controls

    Add persistent controls settings, modern selection and group commands, left hand mapping and move Exit Game last. Synthetic tests only.
  Scope: |-
    - In scope: Add persistent controls settings, modern selection and group commands, left hand mapping and move Exit Game last. Synthetic tests only.
    - Out of scope: unrelated refactors not required for "Add modern and classic mouse controls".
  Plan: "Create controls from main. Persist both options, reorder menus, implement modern cursor, rectangle and persistent group orders, swap mouse bindings in both modes. Validate with synthetic tests and review staged paths."
  Verify Steps: |-
    1. Run cargo test --offline --locked -p openburseg --lib --bins for synthetic settings, selection, orders and regressions.
    2. Run cargo check --offline --locked -p openburseg --bins to check native rendering and input.
    3. Inspect git diff --cached --stat and git diff --cached --check for source-only changes and no ROM content.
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

Add modern and classic mouse controls

Add persistent controls settings, modern selection and group commands, left hand mapping and move Exit Game last. Synthetic tests only.

## Scope

- In scope: Add persistent controls settings, modern selection and group commands, left hand mapping and move Exit Game last. Synthetic tests only.
- Out of scope: unrelated refactors not required for "Add modern and classic mouse controls".

## Plan

Create controls from main. Persist both options, reorder menus, implement modern cursor, rectangle and persistent group orders, swap mouse bindings in both modes. Validate with synthetic tests and review staged paths.

## Verify Steps

1. Run cargo test --offline --locked -p openburseg --lib --bins for synthetic settings, selection, orders and regressions.
2. Run cargo check --offline --locked -p openburseg --bins to check native rendering and input.
3. Inspect git diff --cached --stat and git diff --cached --check for source-only changes and no ROM content.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
