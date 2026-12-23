---
id: "202612230923-QXEGX6"
title: "Share campaign battlefield UI and controls with multiplayer"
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
  updated_at: "2026-12-23T09:23:56.886Z"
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
    body: "Start: Share the live campaign rendering and input paths with filtered multiplayer seats and verify offline."
events:
  -
    type: "status"
    at: "2026-12-23T09:24:02.948Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Share the live campaign rendering and input paths with filtered multiplayer seats and verify offline."
doc_version: 3
doc_updated_at: "2026-12-23T09:24:02.948Z"
doc_updated_by: "CODER"
description: "Render filtered seats through campaign presentation, share input and dispatch semantic network orders while retaining session actions."
sections:
  Summary: |-
    Share campaign battlefield UI and controls with multiplayer

    Render filtered seats through campaign presentation, share input and dispatch semantic network orders while retaining session actions.
  Scope: |-
    - In scope: Render filtered seats through campaign presentation, share input and dispatch semantic network orders while retaining session actions.
    - Out of scope: unrelated refactors not required for "Share campaign battlefield UI and controls with multiplayer".
  Plan: "Adapt filtered seat data for campaign rendering and input, route commands via semantic orders, remove duplicate live field UI and verify offline."
  Verify Steps: |-
    1. Run cargo test --offline --lib --bins and check network projection, order mapping and campaign UI regressions.
    2. Run cargo fmt --check and git diff --check for touched Rust sources.
    3. Inspect host and guest call paths for shared controls, filtered visibility and session actions.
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

Share campaign battlefield UI and controls with multiplayer

Render filtered seats through campaign presentation, share input and dispatch semantic network orders while retaining session actions.

## Scope

- In scope: Render filtered seats through campaign presentation, share input and dispatch semantic network orders while retaining session actions.
- Out of scope: unrelated refactors not required for "Share campaign battlefield UI and controls with multiplayer".

## Plan

Adapt filtered seat data for campaign rendering and input, route commands via semantic orders, remove duplicate live field UI and verify offline.

## Verify Steps

1. Run cargo test --offline --lib --bins and check network projection, order mapping and campaign UI regressions.
2. Run cargo fmt --check and git diff --check for touched Rust sources.
3. Inspect host and guest call paths for shared controls, filtered visibility and session actions.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
