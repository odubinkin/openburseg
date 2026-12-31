---
id: "202612311026-B85F3P"
title: "Fix cursor edges, multiplayer placement, room admission and destruction charts"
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
  updated_at: "2026-12-31T10:27:08.534Z"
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
    body: "Start: Trace cursor, grid, room state and per-house combat counters and add regression tests."
events:
  -
    type: "status"
    at: "2026-12-31T10:27:13.659Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Trace cursor, grid, room state and per-house combat counters and add regression tests."
doc_version: 3
doc_updated_at: "2026-12-31T10:27:13.659Z"
doc_updated_by: "CODER"
description: "Address four approved gameplay and multiplayer issues with regression coverage."
sections:
  Summary: |-
    Fix cursor edges, multiplayer placement, room admission and destruction charts

    Address four approved gameplay and multiplayer issues with regression coverage.
  Scope: |-
    - In scope: Address four approved gameplay and multiplayer issues with regression coverage.
    - Out of scope: unrelated refactors not required for "Fix cursor edges, multiplayer placement, room admission and destruction charts".
  Plan: "Remove cursor inset, unify placement coordinates, diagnose and fix relay admission including Ready, attribute chart counts to attackers and test locally."
  Verify Steps: |-
    1. Run offline Rust tests covering pointer edges, grid alignment, lobby admission and destruction credit. Check the relay separately if changed.
    2. Run git diff --check and review status for unintended files.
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

Fix cursor edges, multiplayer placement, room admission and destruction charts

Address four approved gameplay and multiplayer issues with regression coverage.

## Scope

- In scope: Address four approved gameplay and multiplayer issues with regression coverage.
- Out of scope: unrelated refactors not required for "Fix cursor edges, multiplayer placement, room admission and destruction charts".

## Plan

Remove cursor inset, unify placement coordinates, diagnose and fix relay admission including Ready, attribute chart counts to attackers and test locally.

## Verify Steps

1. Run offline Rust tests covering pointer edges, grid alignment, lobby admission and destruction credit. Check the relay separately if changed.
2. Run git diff --check and review status for unintended files.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
