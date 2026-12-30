---
id: "202612301416-VW7FA1"
title: "Evaluate retained terrain scrolling on native and WebAssembly"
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
  updated_at: "2026-12-30T14:16:19.969Z"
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
    body: "Start: Implement K0 measurement, K1 fixed origins, K2 static ring, K3 dirty cells, K4 recovery and K5 review sequentially with isolated local commits. Keep only verified improvements."
events:
  -
    type: "status"
    at: "2026-12-30T14:16:20.594Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement K0 measurement, K1 fixed origins, K2 static ring, K3 dirty cells, K4 recovery and K5 review sequentially with isolated local commits. Keep only verified improvements."
doc_version: 3
doc_updated_at: "2026-12-30T14:16:20.594Z"
doc_updated_by: "CODER"
description: "Implement K0 measurement, K1 fixed origins, K2 static ring, K3 dirty cells, K4 recovery and K5 review sequentially with isolated local commits. Keep only verified improvements."
sections:
  Summary: |-
    Evaluate retained terrain scrolling on native and WebAssembly

    Implement K0 measurement, K1 fixed origins, K2 static ring, K3 dirty cells, K4 recovery and K5 review sequentially with isolated local commits. Keep only verified improvements.
  Scope: |-
    - In scope: Implement K0 measurement, K1 fixed origins, K2 static ring, K3 dirty cells, K4 recovery and K5 review sequentially with isolated local commits. Keep only verified improvements.
    - Out of scope: unrelated refactors not required for "Evaluate retained terrain scrolling on native and WebAssembly".
  Plan: "Implement K0 measurement, K1 fixed origins, K2 static ring, K3 dirty cells, K4 recovery and K5 review sequentially with isolated local commits. Keep only verified improvements."
  Verify Steps: |-
    1. Measure warmed scrolling and compare pixels on native and Chromium against stable and full redraw for each stage.
    2. Verify changes, jumps, scale, invalidation and recovery. Record timings, limits and rollback.
    3. Run cargo test --locked -p openburseg --features graphical,test-support only at the end and resolve failures.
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

Evaluate retained terrain scrolling on native and WebAssembly

Implement K0 measurement, K1 fixed origins, K2 static ring, K3 dirty cells, K4 recovery and K5 review sequentially with isolated local commits. Keep only verified improvements.

## Scope

- In scope: Implement K0 measurement, K1 fixed origins, K2 static ring, K3 dirty cells, K4 recovery and K5 review sequentially with isolated local commits. Keep only verified improvements.
- Out of scope: unrelated refactors not required for "Evaluate retained terrain scrolling on native and WebAssembly".

## Plan

Implement K0 measurement, K1 fixed origins, K2 static ring, K3 dirty cells, K4 recovery and K5 review sequentially with isolated local commits. Keep only verified improvements.

## Verify Steps

1. Measure warmed scrolling and compare pixels on native and Chromium against stable and full redraw for each stage.
2. Verify changes, jumps, scale, invalidation and recovery. Record timings, limits and rollback.
3. Run cargo test --locked -p openburseg --features graphical,test-support only at the end and resolve failures.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
