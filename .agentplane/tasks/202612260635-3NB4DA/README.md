---
id: "202612260635-3NB4DA"
title: "Merge main v0.4.5 into network"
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
  updated_at: "2026-12-26T06:35:16.609Z"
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
    body: "Start: Merge main v0.4.5 into the network branch and resolve conflicts locally."
events:
  -
    type: "status"
    at: "2026-12-26T06:35:16.992Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Merge main v0.4.5 into the network branch and resolve conflicts locally."
doc_version: 3
doc_updated_at: "2026-12-26T06:35:16.992Z"
doc_updated_by: "CODER"
description: "Resolve merge conflicts while retaining network gameplay, synchronized mouse actions, adaptive cursor art and version 0.4.5. Verify offline and keep the merge local."
sections:
  Summary: |-
    Merge main v0.4.5 into network

    Resolve merge conflicts while retaining network gameplay, synchronized mouse actions, adaptive cursor art and version 0.4.5. Verify offline and keep the merge local.
  Scope: |-
    - In scope: Resolve merge conflicts while retaining network gameplay, synchronized mouse actions, adaptive cursor art and version 0.4.5. Verify offline and keep the merge local.
    - Out of scope: unrelated refactors not required for "Merge main v0.4.5 into network".
  Plan: "Merge tagged main into network, reconcile input, settings, HUD and presentation code with network changes. Verify tests and merge ancestry. No remote network branch write."
  Verify Steps: |-
    1. Confirm git merge-base --is-ancestor main HEAD and no unresolved paths. Review HUD and network ordering.
    2. Run cargo test --offline --locked --lib --bins --features graphical and cargo check --offline --locked --features graphical. Check whitespace, asset exclusion and clean status.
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

Merge main v0.4.5 into network

Resolve merge conflicts while retaining network gameplay, synchronized mouse actions, adaptive cursor art and version 0.4.5. Verify offline and keep the merge local.

## Scope

- In scope: Resolve merge conflicts while retaining network gameplay, synchronized mouse actions, adaptive cursor art and version 0.4.5. Verify offline and keep the merge local.
- Out of scope: unrelated refactors not required for "Merge main v0.4.5 into network".

## Plan

Merge tagged main into network, reconcile input, settings, HUD and presentation code with network changes. Verify tests and merge ancestry. No remote network branch write.

## Verify Steps

1. Confirm git merge-base --is-ancestor main HEAD and no unresolved paths. Review HUD and network ordering.
2. Run cargo test --offline --locked --lib --bins --features graphical and cargo check --offline --locked --features graphical. Check whitespace, asset exclusion and clean status.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
