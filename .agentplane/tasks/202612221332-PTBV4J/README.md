---
id: "202612221332-PTBV4J"
title: "Investigate frame drops over dense enemy bases"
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
  updated_at: "2026-12-22T13:32:20.805Z"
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
    body: "Start: Measure dense terrain rendering and isolate view-dependent costs."
events:
  -
    type: "status"
    at: "2026-12-22T13:32:22.104Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Measure dense terrain rendering and isolate view-dependent costs."
doc_version: 3
doc_updated_at: "2026-12-22T13:32:22.104Z"
doc_updated_by: "CODER"
description: "Measure mission-eight-like walls and rubble, optimize confirmed camera-dependent overhead and verify visual parity."
sections:
  Summary: |-
    Investigate frame drops over dense enemy bases

    Measure mission-eight-like walls and rubble, optimize confirmed camera-dependent overhead and verify visual parity.
  Scope: |-
    - In scope: Measure mission-eight-like walls and rubble, optimize confirmed camera-dependent overhead and verify visual parity.
    - Out of scope: unrelated refactors not required for "Investigate frame drops over dense enemy bases".
  Plan: "Profile wall and rubble views against empty ground, optimize measured overhead without gameplay changes, test visual parity and commit locally."
  Verify Steps: |-
    1. Compare dense walls, rubble and open ground using local timing and inspect the camera-dependent path.
    2. Run cargo test --offline --locked --features graphical,test-support to check rendering parity and gameplay regressions.
    3. Run git diff --check and review scope.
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

Investigate frame drops over dense enemy bases

Measure mission-eight-like walls and rubble, optimize confirmed camera-dependent overhead and verify visual parity.

## Scope

- In scope: Measure mission-eight-like walls and rubble, optimize confirmed camera-dependent overhead and verify visual parity.
- Out of scope: unrelated refactors not required for "Investigate frame drops over dense enemy bases".

## Plan

Profile wall and rubble views against empty ground, optimize measured overhead without gameplay changes, test visual parity and commit locally.

## Verify Steps

1. Compare dense walls, rubble and open ground using local timing and inspect the camera-dependent path.
2. Run cargo test --offline --locked --features graphical,test-support to check rendering parity and gameplay regressions.
3. Run git diff --check and review scope.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
