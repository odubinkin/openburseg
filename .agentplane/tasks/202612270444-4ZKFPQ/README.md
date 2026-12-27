---
id: "202612270444-4ZKFPQ"
title: "Restore loading of level seven saves"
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
  updated_at: "2026-12-27T04:44:58.915Z"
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
    body: "Start: reproduce stage seven loading using read-only device access."
events:
  -
    type: "status"
    at: "2026-12-27T04:45:03.487Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: reproduce stage seven loading using read-only device access."
doc_version: 3
doc_updated_at: "2026-12-27T04:45:03.487Z"
doc_updated_by: "CODER"
description: "Identify the failure using copied device saves and fix the loader with regression coverage where recoverable."
sections:
  Summary: |-
    Restore loading of level seven saves

    Identify the failure using copied device saves and fix the loader with regression coverage where recoverable.
  Scope: |-
    - In scope: Identify the failure using copied device saves and fix the loader with regression coverage where recoverable.
    - Out of scope: unrelated refactors not required for "Restore loading of level seven saves".
  Plan: "Reproduce on local copies, isolate the failure, correct loading if recoverable, and test without changing device files."
  Verify Steps: |-
    1. Exercise level seven device copies through the local decoder and compare with a working save.
    2. Run cargo test --offline --lib save and a focused regression for the diagnosed failure.
    3. Run git diff --check and verify no device data is staged.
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

Restore loading of level seven saves

Identify the failure using copied device saves and fix the loader with regression coverage where recoverable.

## Scope

- In scope: Identify the failure using copied device saves and fix the loader with regression coverage where recoverable.
- Out of scope: unrelated refactors not required for "Restore loading of level seven saves".

## Plan

Reproduce on local copies, isolate the failure, correct loading if recoverable, and test without changing device files.

## Verify Steps

1. Exercise level seven device copies through the local decoder and compare with a working save.
2. Run cargo test --offline --lib save and a focused regression for the diagnosed failure.
3. Run git diff --check and verify no device data is staged.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
