---
id: "202612300654-1JVA87"
title: "Verify Software and Hardware Classic pixel parity across scenarios"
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
  updated_at: "2026-12-30T06:54:56.931Z"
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
    body: "Start: Compare the current desktop Classic path against Software on all local missions and audited screen and interaction variants before removal."
events:
  -
    type: "status"
    at: "2026-12-30T06:54:57.631Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Compare the current desktop Classic path against Software on all local missions and audited screen and interaction variants before removal."
doc_version: 3
doc_updated_at: "2026-12-30T06:54:57.631Z"
doc_updated_by: "CODER"
description: "Extend render audit to all local campaign missions and gameplay variants. Require exact RGBA equality before removal."
sections:
  Summary: |-
    Verify Software and Hardware Classic pixel parity across scenarios

    Extend render audit to all local campaign missions and gameplay variants. Require exact RGBA equality before removal.
  Scope: |-
    - In scope: Extend render audit to all local campaign missions and gameplay variants. Require exact RGBA equality before removal.
    - Out of scope: unrelated refactors not required for "Verify Software and Hardware Classic pixel parity across scenarios".
  Plan: "Extend render audit and scenario fixtures for all 27 missions, group and placement, multiplayer and replay. Compare Software and Classic before filters, including fixed screens. Stop before removal on any mismatch or coverage gap."
  Verify Steps: "Run offline locked render_audit example tests and release desktop audit including --local-pack. Require exact RGBA for 27 missions, group, placement, seat, replay, screens and transitions. Report any first mismatch and block removal."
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

Verify Software and Hardware Classic pixel parity across scenarios

Extend render audit to all local campaign missions and gameplay variants. Require exact RGBA equality before removal.

## Scope

- In scope: Extend render audit to all local campaign missions and gameplay variants. Require exact RGBA equality before removal.
- Out of scope: unrelated refactors not required for "Verify Software and Hardware Classic pixel parity across scenarios".

## Plan

Extend render audit and scenario fixtures for all 27 missions, group and placement, multiplayer and replay. Compare Software and Classic before filters, including fixed screens. Stop before removal on any mismatch or coverage gap.

## Verify Steps

Run offline locked render_audit example tests and release desktop audit including --local-pack. Require exact RGBA for 27 missions, group, placement, seat, replay, screens and transitions. Report any first mismatch and block removal.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
