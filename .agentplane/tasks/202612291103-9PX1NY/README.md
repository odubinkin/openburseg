---
id: "202612291103-9PX1NY"
title: "Refactoring 07 stage 04 bind controller sight and credit floor policy"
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
  updated_at: "2026-12-29T11:04:00.570Z"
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
    body: "Start: Centralize observer queries and credit floor ownership without moving deposit or HOUSE updates. Preserve controller, acquisition, script budget and scheduler policy."
events:
  -
    type: "status"
    at: "2026-12-29T11:04:00.930Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Centralize observer queries and credit floor ownership without moving deposit or HOUSE updates. Preserve controller, acquisition, script budget and scheduler policy."
doc_version: 3
doc_updated_at: "2026-12-29T11:04:00.930Z"
doc_updated_by: "CODER"
description: "Centralize observer queries and credit floor ownership without moving deposit or HOUSE updates. Preserve controller, acquisition, script budget and scheduler policy."
sections:
  Summary: |-
    Refactoring 07 stage 04 bind controller sight and credit floor policy

    Centralize observer queries and credit floor ownership without moving deposit or HOUSE updates. Preserve controller, acquisition, script budget and scheduler policy.
  Scope: |-
    - In scope: Centralize observer queries and credit floor ownership without moving deposit or HOUSE updates. Preserve controller, acquisition, script budget and scheduler policy.
    - Out of scope: unrelated refactors not required for "Refactoring 07 stage 04 bind controller sight and credit floor policy".
  Plan: "Centralize observer queries and credit floor ownership without moving deposit or HOUSE updates. Preserve controller, acquisition, script budget and scheduler policy. Follow stage 04 in docs/specs/refactoring-07.md and preserve both pinned contracts."
  Verify Steps: "Run the per-stage gate in docs/specs/refactoring-07.md and its stage 04 exit cases. Require zero differences in native and Chromium campaign traces, pinned authority and replica observations and review performance for hot paths."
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

Refactoring 07 stage 04 bind controller sight and credit floor policy

Centralize observer queries and credit floor ownership without moving deposit or HOUSE updates. Preserve controller, acquisition, script budget and scheduler policy.

## Scope

- In scope: Centralize observer queries and credit floor ownership without moving deposit or HOUSE updates. Preserve controller, acquisition, script budget and scheduler policy.
- Out of scope: unrelated refactors not required for "Refactoring 07 stage 04 bind controller sight and credit floor policy".

## Plan

Centralize observer queries and credit floor ownership without moving deposit or HOUSE updates. Preserve controller, acquisition, script budget and scheduler policy. Follow stage 04 in docs/specs/refactoring-07.md and preserve both pinned contracts.

## Verify Steps

Run the per-stage gate in docs/specs/refactoring-07.md and its stage 04 exit cases. Require zero differences in native and Chromium campaign traces, pinned authority and replica observations and review performance for hot paths.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
