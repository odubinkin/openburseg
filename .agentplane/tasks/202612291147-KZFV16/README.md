---
id: "202612291147-KZFV16"
title: "Refactoring 07 stage 08 qualify integrated battlefield changes"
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
  updated_at: "2026-12-29T11:47:54.025Z"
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
    body: "Start: Exercise campaign save and reload across a network session, qualify the integrated candidate once offline against both pins, and publish the ledger and remaining limits."
events:
  -
    type: "status"
    at: "2026-12-29T11:47:55.000Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Exercise campaign save and reload across a network session, qualify the integrated candidate once offline against both pins, and publish the ledger and remaining limits."
doc_version: 3
doc_updated_at: "2026-12-29T11:47:55.000Z"
doc_updated_by: "CODER"
description: "Exercise campaign save and reload across a network session, qualify the integrated candidate once offline against both pins, and publish the ledger and remaining limits."
sections:
  Summary: |-
    Refactoring 07 stage 08 qualify integrated battlefield changes

    Exercise campaign save and reload across a network session, qualify the integrated candidate once offline against both pins, and publish the ledger and remaining limits.
  Scope: |-
    - In scope: Exercise campaign save and reload across a network session, qualify the integrated candidate once offline against both pins, and publish the ledger and remaining limits.
    - Out of scope: unrelated refactors not required for "Refactoring 07 stage 08 qualify integrated battlefield changes".
  Plan: "Exercise campaign save and reload across a network session, qualify the integrated candidate once offline against both pins, and publish the ledger and remaining limits. Follow stage 08 in docs/specs/refactoring-07.md and preserve both pinned contracts."
  Verify Steps: "Run the per-stage gate in docs/specs/refactoring-07.md and its stage 08 exit cases. Require zero differences in native and Chromium campaign traces, pinned authority and replica observations and review performance for hot paths."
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

Refactoring 07 stage 08 qualify integrated battlefield changes

Exercise campaign save and reload across a network session, qualify the integrated candidate once offline against both pins, and publish the ledger and remaining limits.

## Scope

- In scope: Exercise campaign save and reload across a network session, qualify the integrated candidate once offline against both pins, and publish the ledger and remaining limits.
- Out of scope: unrelated refactors not required for "Refactoring 07 stage 08 qualify integrated battlefield changes".

## Plan

Exercise campaign save and reload across a network session, qualify the integrated candidate once offline against both pins, and publish the ledger and remaining limits. Follow stage 08 in docs/specs/refactoring-07.md and preserve both pinned contracts.

## Verify Steps

Run the per-stage gate in docs/specs/refactoring-07.md and its stage 08 exit cases. Require zero differences in native and Chromium campaign traces, pinned authority and replica observations and review performance for hot paths.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
