---
id: "202612160839-0VXNFJ"
title: "Measure map and actor history copying"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612160839-MP911F"
tags:
  - "code"
  - "refactoring-02"
verify:
  - "Check map sharing, actor history and rollback against the native reference. Measure native and WASM timings separately."
  - "python3 tools/test_coverage.py public --offline --browser"
  - "python3 tools/test_coverage.py full --offline"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T09:50:33.851Z"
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
    at: "2026-12-16T10:06:51.877Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T10:06:51.877Z"
doc_updated_by: "CODER"
description: "Separate map payload copies, actor page detachments, setup data, and retained history under success and abort. Trial map copy-on-write if material, narrow admission rebinding to matching records, and benchmark release scans separately."
sections:
  Summary: |-
    Measure map and actor history copying

    Separate map payload copies, actor page detachments, setup data, and retained history under success and abort. Trial map copy-on-write if material, narrow admission rebinding to matching records, and benchmark release scans separately.
  Scope: |-
    - In scope: Separate map payload copies, actor page detachments, setup data, and retained history under success and abort. Trial map copy-on-write if material, narrow admission rebinding to matching records, and benchmark release scans separately.
    - Out of scope: unrelated refactors not required for "Measure map and actor history copying".
  Plan: |-
    1. Profile remaining fixed map copies and actor history separately after the transaction task.
    2. Trial independent copy-on-write map layers and narrow admission rebinding after identifying actual writes and candidate page detachments.
    3. Verify read-only, commit and rollback paths and record fixed and history-dependent costs separately.
  Verify Steps: |-
    1. Measure fixed map payload copying and retained history separately. Vary retired count at fixed live population and live population at fixed history. Count transactions, map copies, dirty cells, actor page directory copies, detached pages and records visited. Record release scans and aborted trials separately.
    2. For a material fixed map cost, share cells and restoration independently with copy-on-write while keeping the slice API. Require zero payload copies for reads and unchanged publication and rollback for single writes, broad reveals and shared markers. Limit building operand rebinding to affected allocated actors with retained cargo and vacancy exercised.
    3. Compare native reference digests and run the source checker, workspace, graphical host, ignored extractor, public browser and full local suite. Report residual timing spread before considering further storage changes.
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

Measure map and actor history copying

Separate map payload copies, actor page detachments, setup data, and retained history under success and abort. Trial map copy-on-write if material, narrow admission rebinding to matching records, and benchmark release scans separately.

## Scope

- In scope: Separate map payload copies, actor page detachments, setup data, and retained history under success and abort. Trial map copy-on-write if material, narrow admission rebinding to matching records, and benchmark release scans separately.
- Out of scope: unrelated refactors not required for "Measure map and actor history copying".

## Plan

1. Profile remaining fixed map copies and actor history separately after the transaction task.
2. Trial independent copy-on-write map layers and narrow admission rebinding after identifying actual writes and candidate page detachments.
3. Verify read-only, commit and rollback paths and record fixed and history-dependent costs separately.

## Verify Steps

1. Measure fixed map payload copying and retained history separately. Vary retired count at fixed live population and live population at fixed history. Count transactions, map copies, dirty cells, actor page directory copies, detached pages and records visited. Record release scans and aborted trials separately.
2. For a material fixed map cost, share cells and restoration independently with copy-on-write while keeping the slice API. Require zero payload copies for reads and unchanged publication and rollback for single writes, broad reveals and shared markers. Limit building operand rebinding to affected allocated actors with retained cargo and vacancy exercised.
3. Compare native reference digests and run the source checker, workspace, graphical host, ignored extractor, public browser and full local suite. Report residual timing spread before considering further storage changes.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
