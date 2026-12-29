---
id: "202612290937-N16TVN"
title: "Refactoring 07 stage 01 resolve unit orders and group clicks"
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
  updated_at: "2026-12-29T09:37:46.318Z"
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
    body: "Start: Separate contextual classification from effects and share friendly structure decisions across campaign, seat and host. Exercise mixed selection order and stale contacts."
events:
  -
    type: "status"
    at: "2026-12-29T09:37:47.025Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Separate contextual classification from effects and share friendly structure decisions across campaign, seat and host. Exercise mixed selection order and stale contacts."
doc_version: 3
doc_updated_at: "2026-12-29T09:37:47.025Z"
doc_updated_by: "CODER"
description: "Separate contextual classification from effects and share friendly structure decisions across campaign, seat and host. Exercise mixed selection order and stale contacts."
sections:
  Summary: |-
    Refactoring 07 stage 01 resolve unit orders and group clicks

    Separate contextual classification from effects and share friendly structure decisions across campaign, seat and host. Exercise mixed selection order and stale contacts.
  Scope: |-
    - In scope: Separate contextual classification from effects and share friendly structure decisions across campaign, seat and host. Exercise mixed selection order and stale contacts.
    - Out of scope: unrelated refactors not required for "Refactoring 07 stage 01 resolve unit orders and group clicks".
  Plan: "Separate contextual classification from effects and share friendly structure decisions across campaign, seat and host. Exercise mixed selection order and stale contacts. Follow stage 01 in docs/specs/refactoring-07.md and preserve both pinned contracts."
  Verify Steps: "Run the per-stage gate in docs/specs/refactoring-07.md and its stage 01 exit cases. Require zero differences in native and Chromium campaign traces, pinned authority and replica observations and review performance for hot paths."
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

Refactoring 07 stage 01 resolve unit orders and group clicks

Separate contextual classification from effects and share friendly structure decisions across campaign, seat and host. Exercise mixed selection order and stale contacts.

## Scope

- In scope: Separate contextual classification from effects and share friendly structure decisions across campaign, seat and host. Exercise mixed selection order and stale contacts.
- Out of scope: unrelated refactors not required for "Refactoring 07 stage 01 resolve unit orders and group clicks".

## Plan

Separate contextual classification from effects and share friendly structure decisions across campaign, seat and host. Exercise mixed selection order and stale contacts. Follow stage 01 in docs/specs/refactoring-07.md and preserve both pinned contracts.

## Verify Steps

Run the per-stage gate in docs/specs/refactoring-07.md and its stage 01 exit cases. Require zero differences in native and Chromium campaign traces, pinned authority and replica observations and review performance for hot paths.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
