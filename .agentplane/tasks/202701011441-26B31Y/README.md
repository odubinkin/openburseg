---
id: "202701011441-26B31Y"
title: "Unify native game shutdown for menu, window and Linux termination"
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
  updated_at: "2027-01-01T14:42:09.071Z"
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
    body: "Start: Implement the approved native shutdown path and offline tests in the current checkout."
events:
  -
    type: "status"
    at: "2027-01-01T14:42:09.611Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the approved native shutdown path and offline tests in the current checkout."
doc_version: 3
doc_updated_at: "2027-01-01T14:42:09.611Z"
doc_updated_by: "CODER"
description: "Route external quit through the graphical game lifetime on every screen, bound audio shutdown and test cancellation."
sections:
  Summary: |-
    Unify native game shutdown for menu, window and Linux termination

    Route external quit through the graphical game lifetime on every screen, bound audio shutdown and test cancellation.
  Scope: |-
    - In scope: Route external quit through the graphical game lifetime on every screen, bound audio shutdown and test cancellation.
    - Out of scope: unrelated refactors not required for "Unify native game shutdown for menu, window and Linux termination".
  Plan: "Wrap the native session in a cancellable frame poll, forward window close and Linux SIGTERM, bound final audio teardown, test and record remaining device risks."
  Verify Steps: "1. cargo test --offline --locked --features graphical --bin openburseg (host lifecycle, cancellation and audio). 2. cargo check --offline --locked --features graphical --bin openburseg (native entry). 3. git diff --check and review Linux shutdown path. Physical Steam Deck smoke test remains a follow-up."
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

Unify native game shutdown for menu, window and Linux termination

Route external quit through the graphical game lifetime on every screen, bound audio shutdown and test cancellation.

## Scope

- In scope: Route external quit through the graphical game lifetime on every screen, bound audio shutdown and test cancellation.
- Out of scope: unrelated refactors not required for "Unify native game shutdown for menu, window and Linux termination".

## Plan

Wrap the native session in a cancellable frame poll, forward window close and Linux SIGTERM, bound final audio teardown, test and record remaining device risks.

## Verify Steps

1. cargo test --offline --locked --features graphical --bin openburseg (host lifecycle, cancellation and audio). 2. cargo check --offline --locked --features graphical --bin openburseg (native entry). 3. git diff --check and review Linux shutdown path. Physical Steam Deck smoke test remains a follow-up.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
