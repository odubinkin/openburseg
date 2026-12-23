---
id: "202612231325-5344TE"
title: "Merge local main into network"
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
  updated_at: "2026-12-23T13:26:10.911Z"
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
    body: "Start: merge local main into network and verify reconciled game controls."
events:
  -
    type: "status"
    at: "2026-12-23T13:26:15.224Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: merge local main into network and verify reconciled game controls."
doc_version: 3
doc_updated_at: "2026-12-23T13:26:15.224Z"
doc_updated_by: "CODER"
description: "Integrate main at 799df48 into network, preserve multiplayer behavior and verify locally."
sections:
  Summary: |-
    Merge local main into network

    Integrate main at 799df48 into network, preserve multiplayer behavior and verify locally.
  Scope: |-
    - In scope: Integrate main at 799df48 into network, preserve multiplayer behavior and verify locally.
    - Out of scope: unrelated refactors not required for "Merge local main into network".
  Plan: "Merge local main into network, reconcile input and unit orders with multiplayer, test offline and commit locally."
  Verify Steps: |-
    1. Run git diff --cached --check and git ls-files -u to confirm clean conflict resolution.
    2. Run cargo test --offline --locked --features graphical to check building entry and multiplayer behavior.
    3. Verify main ancestry with git merge-base --is-ancestor main HEAD after committing.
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

Merge local main into network

Integrate main at 799df48 into network, preserve multiplayer behavior and verify locally.

## Scope

- In scope: Integrate main at 799df48 into network, preserve multiplayer behavior and verify locally.
- Out of scope: unrelated refactors not required for "Merge local main into network".

## Plan

Merge local main into network, reconcile input and unit orders with multiplayer, test offline and commit locally.

## Verify Steps

1. Run git diff --cached --check and git ls-files -u to confirm clean conflict resolution.
2. Run cargo test --offline --locked --features graphical to check building entry and multiplayer behavior.
3. Verify main ancestry with git merge-base --is-ancestor main HEAD after committing.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
