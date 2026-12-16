---
id: "202612160839-733P4Q"
title: "Simplify equivalent mission and presentation arithmetic"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612160839-P6N2RD"
tags:
  - "code"
  - "refactoring-02"
verify:
  - "Run exhaustive synthetic equivalence comparisons, boundary and spending lifecycle tests, per-change replays, and isolated performance measurements."
  - "python3 tools/test_coverage.py full --offline"
  - "python3 tools/test_coverage.py public --offline --browser"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T09:30:50.014Z"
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
    body: "Start: continue direct-mode task in current checkout."
events:
  -
    type: "status"
    at: "2026-12-16T09:45:17.555Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T09:45:17.555Z"
doc_updated_by: "CODER"
description: "Independently verify and simplify fixed-point health and production credit scaling, cargo HUD scaling, distinct cell distances, orientation advance and campaign elapsed time. Preserve spending, wrapping, legacy overflow and signed deadlines."
sections:
  Summary: |-
    Simplify equivalent mission and presentation arithmetic

    Independently verify and simplify fixed-point health and production credit scaling, cargo HUD scaling, distinct cell distances, orientation advance and campaign elapsed time. Preserve spending, wrapping, legacy overflow and signed deadlines.
  Scope: |-
    - In scope: Independently verify and simplify fixed-point health and production credit scaling, cargo HUD scaling, distinct cell distances, orientation advance and campaign elapsed time. Preserve spending, wrapping, legacy overflow and signed deadlines.
    - Out of scope: unrelated refactors not required for "Simplify equivalent mission and presentation arithmetic".
  Plan: "Port the arithmetic equivalence models and make small isolated changes for fixed-point health and production, cargo HUD, distance rounding, orientation and campaign elapsed time. Preserve all existing narrowing, wrapping and legacy saturation behavior."
  Verify Steps: |-
    1. Verify fixed-point health and production across shift boundaries and the debit lifecycle. Verify cargo and cell scaling, shortest orientation advances and the campaign conversion with independently authored edge and exhaustive tests.
    2. Compare native mission checkpoints between each atomic arithmetic change. Preserve production spending, midpoint flooring and deadline arithmetic. Verify isolated operations separately and report the measured spread.
    3. Run the source checker, Rust workspace, graphical host, public browser, ignored extractor and full local suites after the arithmetic milestone.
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

Simplify equivalent mission and presentation arithmetic

Independently verify and simplify fixed-point health and production credit scaling, cargo HUD scaling, distinct cell distances, orientation advance and campaign elapsed time. Preserve spending, wrapping, legacy overflow and signed deadlines.

## Scope

- In scope: Independently verify and simplify fixed-point health and production credit scaling, cargo HUD scaling, distinct cell distances, orientation advance and campaign elapsed time. Preserve spending, wrapping, legacy overflow and signed deadlines.
- Out of scope: unrelated refactors not required for "Simplify equivalent mission and presentation arithmetic".

## Plan

Port the arithmetic equivalence models and make small isolated changes for fixed-point health and production, cargo HUD, distance rounding, orientation and campaign elapsed time. Preserve all existing narrowing, wrapping and legacy saturation behavior.

## Verify Steps

1. Verify fixed-point health and production across shift boundaries and the debit lifecycle. Verify cargo and cell scaling, shortest orientation advances and the campaign conversion with independently authored edge and exhaustive tests.
2. Compare native mission checkpoints between each atomic arithmetic change. Preserve production spending, midpoint flooring and deadline arithmetic. Verify isolated operations separately and report the measured spread.
3. Run the source checker, Rust workspace, graphical host, public browser, ignored extractor and full local suites after the arithmetic milestone.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
