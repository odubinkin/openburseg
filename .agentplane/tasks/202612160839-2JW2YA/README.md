---
id: "202612160839-2JW2YA"
title: "Extract explicit host frame phases"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612160839-7293RT"
tags:
  - "code"
  - "refactoring-02"
verify:
  - "Run synthetic zero/multiple tick, input edge, transition, resize, and outgoing-image checks plus exact replay and measured display-rate comparisons."
  - "python3 tools/test_coverage.py full --offline"
  - "python3 tools/test_coverage.py public --offline --browser"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T09:56:34.404Z"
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
    at: "2026-12-16T11:15:23.358Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T11:15:23.358Z"
doc_updated_by: "CODER"
description: "Separate panel input, one game tick and presentation decisions. Cover pointer edges and texture ownership through pauses, fades, restart and resize with authored device-independent tests."
sections:
  Summary: |-
    Extract explicit host frame phases

    Separate panel input, one game tick and presentation decisions. Cover pointer edges and texture ownership through pauses, fades, restart and resize with authored device-independent tests.
  Scope: |-
    - In scope: Separate panel input, one game tick and presentation decisions. Cover pointer edges and texture ownership through pauses, fades, restart and resize with authored device-independent tests.
    - Out of scope: unrelated refactors not required for "Extract explicit host frame phases".
  Plan: "Separate panel input and one gameplay tick from async presentation, then test the decisions using synthetic input and a fake presenter. Audit texture owner transitions before consolidating the stored owners."
  Verify Steps: |-
    1. Compare explicit panel input, one logical gameplay tick and render decisions with the existing frame behavior. Exercise synthetic clock/input and fake presentation for zero and multiple ticks, neutral input, fade click, halt, restart, resize and panel return.
    2. Track consumption of input edges and texture ownership across asynchronous exits. Preserve outgoing frames and deferred audio. Adopt a single texture owner state only after demonstrating mutual exclusion.
    3. Run the native reference, source checker, workspace, graphical host, public browser, ignored extractor and full local checks.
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

Extract explicit host frame phases

Separate panel input, one game tick and presentation decisions. Cover pointer edges and texture ownership through pauses, fades, restart and resize with authored device-independent tests.

## Scope

- In scope: Separate panel input, one game tick and presentation decisions. Cover pointer edges and texture ownership through pauses, fades, restart and resize with authored device-independent tests.
- Out of scope: unrelated refactors not required for "Extract explicit host frame phases".

## Plan

Separate panel input and one gameplay tick from async presentation, then test the decisions using synthetic input and a fake presenter. Audit texture owner transitions before consolidating the stored owners.

## Verify Steps

1. Compare explicit panel input, one logical gameplay tick and render decisions with the existing frame behavior. Exercise synthetic clock/input and fake presentation for zero and multiple ticks, neutral input, fade click, halt, restart, resize and panel return.
2. Track consumption of input edges and texture ownership across asynchronous exits. Preserve outgoing frames and deferred audio. Adopt a single texture owner state only after demonstrating mutual exclusion.
3. Run the native reference, source checker, workspace, graphical host, public browser, ignored extractor and full local checks.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
