---
id: "202612300747-AV7DCN"
title: "Run local asset tests automatically without audio hardware"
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
  updated_at: "2026-12-30T07:47:32.504Z"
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
    body: "Start: Enable all 99 asset cases with a local pack and exercise graphical host tests without opening platform audio."
events:
  -
    type: "status"
    at: "2026-12-30T07:47:32.924Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Enable all 99 asset cases with a local pack and exercise graphical host tests without opening platform audio."
doc_version: 3
doc_updated_at: "2026-12-30T07:47:32.924Z"
doc_updated_by: "CODER"
description: "Detect local game assets, auto-enable 99 tests across the game library and graphical host, keep public coverage independent and remove native device access from graphical tests."
sections:
  Summary: |-
    Run local asset tests automatically without audio hardware

    Detect local game assets, auto-enable 99 tests across the game library and graphical host, keep public coverage independent and remove native device access from graphical tests.
  Scope: |-
    - In scope: Detect local game assets, auto-enable 99 tests across the game library and graphical host, keep public coverage independent and remove native device access from graphical tests.
    - Out of scope: unrelated refactors not required for "Run local asset tests automatically without audio hardware".
  Plan: "Detect the extracted pack in build.rs and conditionally ignore the 99 asset cases. Keep public coverage independent. Use device-free host audio in graphical tests including launch and bank switches. Document selection and verify both modes."
  Verify Steps: "Run locked offline game tests with graphical features and the local pack. Confirm the 99 cases are selected and pass, and check ignored selection without assets and for public coverage. Verify test audio switching without platform output, production graphical build and changed file formatting."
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

Run local asset tests automatically without audio hardware

Detect local game assets, auto-enable 99 tests across the game library and graphical host, keep public coverage independent and remove native device access from graphical tests.

## Scope

- In scope: Detect local game assets, auto-enable 99 tests across the game library and graphical host, keep public coverage independent and remove native device access from graphical tests.
- Out of scope: unrelated refactors not required for "Run local asset tests automatically without audio hardware".

## Plan

Detect the extracted pack in build.rs and conditionally ignore the 99 asset cases. Keep public coverage independent. Use device-free host audio in graphical tests including launch and bank switches. Document selection and verify both modes.

## Verify Steps

Run locked offline game tests with graphical features and the local pack. Confirm the 99 cases are selected and pass, and check ignored selection without assets and for public coverage. Verify test audio switching without platform output, production graphical build and changed file formatting.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
