---
id: "202612160839-MP911F"
title: "Eliminate redundant mission world snapshots"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612160839-7293RT"
tags:
  - "code"
  - "refactoring-02"
verify:
  - "Check committed and blocked retry attempts, interrupted scripts, placement and clone counts with the native reference. Run the existing WASM checks."
  - "python3 tools/test_coverage.py public --offline --browser"
  - "python3 tools/test_coverage.py full --offline"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T09:47:34.825Z"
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
    body: "Start: continue direct-mode task in current checkout."
events:
  -
    type: "status"
    at: "2026-12-16T09:57:16.980Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T09:57:16.980Z"
doc_updated_by: "CODER"
description: "Remove redundant scheduler economy and team callback trial copies and the read-only MCV placement clone. Preserve standalone rollback, nested script exchange, contact order, target clearing and order replacement transaction semantics."
sections:
  Summary: |-
    Eliminate redundant mission world snapshots

    Remove redundant scheduler economy and team callback trial copies and the read-only MCV placement clone. Preserve standalone rollback, nested script exchange, contact order, target clearing and order replacement transaction semantics.
  Scope: |-
    - In scope: Remove redundant scheduler economy and team callback trial copies and the read-only MCV placement clone. Preserve standalone rollback, nested script exchange, contact order, target clearing and order replacement transaction semantics.
    - Out of scope: unrelated refactors not required for "Eliminate redundant mission world snapshots".
  Plan: |-
    1. Count clones, then share the scheduler trial with the economy and team callback bodies while preserving standalone transaction boundaries.
    2. Replace the read-only MCV query clone with a local terrain registration override and keep script origins separate.
    3. Verify native replay, focused rollback and placement cases, and the complete suite.
  Verify Steps: |-
    1. Prove a single redundant clone is removed from each building economy visit, team callback 5–7 and MCV query. Exercise the standalone wrappers independently.
    2. Check a committed economy credit block, rollback after a later script error, targetless and nested team orders, and interrupted actor retries. For MCV placement compare occupied, shared and edge cells with pre-change semantics. Keep both order-replacement failure paths transactional.
    3. Compare native replay checkpoints. Run source checker, workspace, graphical host, public browser, ignored extractor and full local checks.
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

Eliminate redundant mission world snapshots

Remove redundant scheduler economy and team callback trial copies and the read-only MCV placement clone. Preserve standalone rollback, nested script exchange, contact order, target clearing and order replacement transaction semantics.

## Scope

- In scope: Remove redundant scheduler economy and team callback trial copies and the read-only MCV placement clone. Preserve standalone rollback, nested script exchange, contact order, target clearing and order replacement transaction semantics.
- Out of scope: unrelated refactors not required for "Eliminate redundant mission world snapshots".

## Plan

1. Count clones, then share the scheduler trial with the economy and team callback bodies while preserving standalone transaction boundaries.
2. Replace the read-only MCV query clone with a local terrain registration override and keep script origins separate.
3. Verify native replay, focused rollback and placement cases, and the complete suite.

## Verify Steps

1. Prove a single redundant clone is removed from each building economy visit, team callback 5–7 and MCV query. Exercise the standalone wrappers independently.
2. Check a committed economy credit block, rollback after a later script error, targetless and nested team orders, and interrupted actor retries. For MCV placement compare occupied, shared and edge cells with pre-change semantics. Keep both order-replacement failure paths transactional.
3. Compare native replay checkpoints. Run source checker, workspace, graphical host, public browser, ignored extractor and full local checks.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
