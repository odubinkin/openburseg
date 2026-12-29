---
id: "202612291121-4EEPYB"
title: "Refactoring 07 stage 05 isolate battlefield space and feedback policy"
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
  updated_at: "2026-12-29T11:21:53.832Z"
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
    body: "Start: Separate spawn, impact and palace spatial decisions from simulation loops and route owner, witness and campaign effects without changing RNG or disclosure."
events:
  -
    type: "status"
    at: "2026-12-29T11:21:54.400Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Separate spawn, impact and palace spatial decisions from simulation loops and route owner, witness and campaign effects without changing RNG or disclosure."
doc_version: 3
doc_updated_at: "2026-12-29T11:21:54.400Z"
doc_updated_by: "CODER"
description: "Separate spawn, impact and palace spatial decisions from simulation loops and route owner, witness and campaign effects without changing RNG or disclosure."
sections:
  Summary: |-
    Refactoring 07 stage 05 isolate battlefield space and feedback policy

    Separate spawn, impact and palace spatial decisions from simulation loops and route owner, witness and campaign effects without changing RNG or disclosure.
  Scope: |-
    - In scope: Separate spawn, impact and palace spatial decisions from simulation loops and route owner, witness and campaign effects without changing RNG or disclosure.
    - Out of scope: unrelated refactors not required for "Refactoring 07 stage 05 isolate battlefield space and feedback policy".
  Plan: "Separate spawn, impact and palace spatial decisions from simulation loops and route owner, witness and campaign effects without changing RNG or disclosure. Follow stage 05 in docs/specs/refactoring-07.md and preserve both pinned contracts."
  Verify Steps: "Run the per-stage gate in docs/specs/refactoring-07.md and its stage 05 exit cases. Require zero differences in native and Chromium campaign traces, pinned authority and replica observations and review performance for hot paths."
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

Refactoring 07 stage 05 isolate battlefield space and feedback policy

Separate spawn, impact and palace spatial decisions from simulation loops and route owner, witness and campaign effects without changing RNG or disclosure.

## Scope

- In scope: Separate spawn, impact and palace spatial decisions from simulation loops and route owner, witness and campaign effects without changing RNG or disclosure.
- Out of scope: unrelated refactors not required for "Refactoring 07 stage 05 isolate battlefield space and feedback policy".

## Plan

Separate spawn, impact and palace spatial decisions from simulation loops and route owner, witness and campaign effects without changing RNG or disclosure. Follow stage 05 in docs/specs/refactoring-07.md and preserve both pinned contracts.

## Verify Steps

Run the per-stage gate in docs/specs/refactoring-07.md and its stage 05 exit cases. Require zero differences in native and Chromium campaign traces, pinned authority and replica observations and review performance for hot paths.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
