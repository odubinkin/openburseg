---
id: "202612290902-QAGXWM"
title: "Refactoring 07 stage 00 independent campaign and seat baselines"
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
  updated_at: "2026-12-29T09:02:17.272Z"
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
    body: "Start: Reproduce fixed campaign references and compare authored authority streams and performance offline."
events:
  -
    type: "status"
    at: "2026-12-29T09:02:17.737Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Reproduce fixed campaign references and compare authored authority streams and performance offline."
doc_version: 3
doc_updated_at: "2026-12-29T09:02:17.737Z"
doc_updated_by: "CODER"
description: "Establish pinned offline comparisons, negative controls and alternating load profiles per docs/specs/refactoring-07.md stage 00."
sections:
  Summary: |-
    Refactoring 07 stage 00 independent campaign and seat baselines

    Establish pinned offline comparisons, negative controls and alternating load profiles per docs/specs/refactoring-07.md stage 00.
  Scope: |-
    - In scope: Establish pinned offline comparisons, negative controls and alternating load profiles per docs/specs/refactoring-07.md stage 00.
    - Out of scope: unrelated refactors not required for "Refactoring 07 stage 00 independent campaign and seat baselines".
  Plan: "Reproduce campaign pins, add seat and speed probes in disposable builds, run the stage 00 gate and document results before changing gameplay."
  Verify Steps: "Run the entire per-stage gate in docs/specs/refactoring-07.md including accelerated profiles. Require nonempty tests, exact native and Chromium campaign parity, independent host and replica traces, four detected negative controls and six alternating release measurements per speed against d899a38."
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

Refactoring 07 stage 00 independent campaign and seat baselines

Establish pinned offline comparisons, negative controls and alternating load profiles per docs/specs/refactoring-07.md stage 00.

## Scope

- In scope: Establish pinned offline comparisons, negative controls and alternating load profiles per docs/specs/refactoring-07.md stage 00.
- Out of scope: unrelated refactors not required for "Refactoring 07 stage 00 independent campaign and seat baselines".

## Plan

Reproduce campaign pins, add seat and speed probes in disposable builds, run the stage 00 gate and document results before changing gameplay.

## Verify Steps

Run the entire per-stage gate in docs/specs/refactoring-07.md including accelerated profiles. Require nonempty tests, exact native and Chromium campaign parity, independent host and replica traces, four detected negative controls and six alternating release measurements per speed against d899a38.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
