---
id: "202612260615-KC7SY1"
title: "Clickable HUD portraits and adaptive field cursor"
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
  updated_at: "2026-12-26T06:15:24.806Z"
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
    body: "Start: Implement the approved HUD shortcuts and adaptive cursor using synthetic checks."
events:
  -
    type: "status"
    at: "2026-12-26T06:15:25.479Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the approved HUD shortcuts and adaptive cursor using synthetic checks."
doc_version: 3
doc_updated_at: "2026-12-26T06:15:25.479Z"
doc_updated_by: "CODER"
description: "Route portrait shortcuts, persist adaptive targeting with original pixel artwork, bump OpenBurseg to 0.4.5 and verify with synthetic inputs."
sections:
  Summary: |-
    Clickable HUD portraits and adaptive field cursor

    Route portrait shortcuts, persist adaptive targeting with original pixel artwork, bump OpenBurseg to 0.4.5 and verify with synthetic inputs.
  Scope: |-
    - In scope: Route portrait shortcuts, persist adaptive targeting with original pixel artwork, bump OpenBurseg to 0.4.5 and verify with synthetic inputs.
    - Out of scope: unrelated refactors not required for "Clickable HUD portraits and adaptive field cursor".
  Plan: "Wire selection and product HUD clicks, use contextual orders for adaptive art and persist a default-on toggle. Update package to 0.4.5 locally without publishing. Test synthetic scenarios and inspect staged scope."
  Verify Steps: |-
    1. Run cargo test --offline --lib --bins including synthetic HUD, cursor and preference checks. Expect passing tests.
    2. Check version parity in Cargo.toml and Cargo.lock, git diff --check and staged paths for ROM-free scope.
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

Clickable HUD portraits and adaptive field cursor

Route portrait shortcuts, persist adaptive targeting with original pixel artwork, bump OpenBurseg to 0.4.5 and verify with synthetic inputs.

## Scope

- In scope: Route portrait shortcuts, persist adaptive targeting with original pixel artwork, bump OpenBurseg to 0.4.5 and verify with synthetic inputs.
- Out of scope: unrelated refactors not required for "Clickable HUD portraits and adaptive field cursor".

## Plan

Wire selection and product HUD clicks, use contextual orders for adaptive art and persist a default-on toggle. Update package to 0.4.5 locally without publishing. Test synthetic scenarios and inspect staged scope.

## Verify Steps

1. Run cargo test --offline --lib --bins including synthetic HUD, cursor and preference checks. Expect passing tests.
2. Check version parity in Cargo.toml and Cargo.lock, git diff --check and staged paths for ROM-free scope.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
