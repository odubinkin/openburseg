---
id: "202612291141-2PFYBV"
title: "Refactoring 07 stage 07 consume disclosed seat facts and bind identity"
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
  updated_at: "2026-12-29T11:41:02.954Z"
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
    body: "Start: Read disclosed product masks, capacity, contacts, placement and radar inputs directly. Isolate display materialization, invalidate stale roster state, and test hidden state and identity changes."
events:
  -
    type: "status"
    at: "2026-12-29T11:41:03.343Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Read disclosed product masks, capacity, contacts, placement and radar inputs directly. Isolate display materialization, invalidate stale roster state, and test hidden state and identity changes."
doc_version: 3
doc_updated_at: "2026-12-29T11:41:03.343Z"
doc_updated_by: "CODER"
description: "Read disclosed product masks, capacity, contacts, placement and radar inputs directly. Isolate display materialization, invalidate stale roster state, and test hidden state and identity changes."
sections:
  Summary: |-
    Refactoring 07 stage 07 consume disclosed seat facts and bind identity

    Read disclosed product masks, capacity, contacts, placement and radar inputs directly. Isolate display materialization, invalidate stale roster state, and test hidden state and identity changes.
  Scope: |-
    - In scope: Read disclosed product masks, capacity, contacts, placement and radar inputs directly. Isolate display materialization, invalidate stale roster state, and test hidden state and identity changes.
    - Out of scope: unrelated refactors not required for "Refactoring 07 stage 07 consume disclosed seat facts and bind identity".
  Plan: "Read disclosed product masks, capacity, contacts, placement and radar inputs directly. Isolate display materialization, invalidate stale roster state, and test hidden state and identity changes. Follow stage 07 in docs/specs/refactoring-07.md and preserve both pinned contracts."
  Verify Steps: "User revised verification after stage 05. Run focused Rust tests for stage 07 including network, presentation and read-only query equivalence plus source inventory and graphical checks. Full campaign and network gates deferred to stage 08."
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

Refactoring 07 stage 07 consume disclosed seat facts and bind identity

Read disclosed product masks, capacity, contacts, placement and radar inputs directly. Isolate display materialization, invalidate stale roster state, and test hidden state and identity changes.

## Scope

- In scope: Read disclosed product masks, capacity, contacts, placement and radar inputs directly. Isolate display materialization, invalidate stale roster state, and test hidden state and identity changes.
- Out of scope: unrelated refactors not required for "Refactoring 07 stage 07 consume disclosed seat facts and bind identity".

## Plan

Read disclosed product masks, capacity, contacts, placement and radar inputs directly. Isolate display materialization, invalidate stale roster state, and test hidden state and identity changes. Follow stage 07 in docs/specs/refactoring-07.md and preserve both pinned contracts.

## Verify Steps

User revised verification after stage 05. Run focused Rust tests for stage 07 including network, presentation and read-only query equivalence plus source inventory and graphical checks. Full campaign and network gates deferred to stage 08.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
