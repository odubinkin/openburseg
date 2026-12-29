---
id: "202612291137-YGJPJX"
title: "Refactoring 07 stage 06 introduce read-only battlefield queries"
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
  updated_at: "2026-12-29T11:37:37.059Z"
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
    body: "Start: Introduce immutable panel, capacity, placement, cursor and radar facts backed by campaign state. Compare repeated reads to the previous renderer inputs and serialized state."
events:
  -
    type: "status"
    at: "2026-12-29T11:37:38.874Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Introduce immutable panel, capacity, placement, cursor and radar facts backed by campaign state. Compare repeated reads to the previous renderer inputs and serialized state."
doc_version: 3
doc_updated_at: "2026-12-29T11:37:38.874Z"
doc_updated_by: "CODER"
description: "Introduce immutable panel, capacity, placement, cursor and radar facts backed by campaign state. Compare repeated reads to the previous renderer inputs and serialized state."
sections:
  Summary: |-
    Refactoring 07 stage 06 introduce read-only battlefield queries

    Introduce immutable panel, capacity, placement, cursor and radar facts backed by campaign state. Compare repeated reads to the previous renderer inputs and serialized state.
  Scope: |-
    - In scope: Introduce immutable panel, capacity, placement, cursor and radar facts backed by campaign state. Compare repeated reads to the previous renderer inputs and serialized state.
    - Out of scope: unrelated refactors not required for "Refactoring 07 stage 06 introduce read-only battlefield queries".
  Plan: "Introduce immutable panel, capacity, placement, cursor and radar facts backed by campaign state. Compare repeated reads to the previous renderer inputs and serialized state. Follow stage 06 in docs/specs/refactoring-07.md and preserve both pinned contracts."
  Verify Steps: "User revised verification after stage 05. Run focused Rust tests for stage 06 including network, presentation and read-only query equivalence plus source inventory and graphical checks. Full campaign and network gates deferred to stage 08."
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

Refactoring 07 stage 06 introduce read-only battlefield queries

Introduce immutable panel, capacity, placement, cursor and radar facts backed by campaign state. Compare repeated reads to the previous renderer inputs and serialized state.

## Scope

- In scope: Introduce immutable panel, capacity, placement, cursor and radar facts backed by campaign state. Compare repeated reads to the previous renderer inputs and serialized state.
- Out of scope: unrelated refactors not required for "Refactoring 07 stage 06 introduce read-only battlefield queries".

## Plan

Introduce immutable panel, capacity, placement, cursor and radar facts backed by campaign state. Compare repeated reads to the previous renderer inputs and serialized state. Follow stage 06 in docs/specs/refactoring-07.md and preserve both pinned contracts.

## Verify Steps

User revised verification after stage 05. Run focused Rust tests for stage 06 including network, presentation and read-only query equivalence plus source inventory and graphical checks. Full campaign and network gates deferred to stage 08.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
