---
id: "202612160839-P6N2RD"
title: "Measure and replace the bearing threshold search"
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
  - "Check invented threshold boundaries and native replay agreement. Measure the bearing kernels separately and run the existing WASM checks."
  - "python3 tools/test_coverage.py public --offline --browser"
  - "python3 tools/test_coverage.py full --offline"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T09:30:49.800Z"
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
    at: "2026-12-16T09:36:49.368Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T09:36:49.368Z"
doc_updated_by: "CODER"
description: "Change only the descending threshold search to partition_point. Preserve external sine and cosine and existing displacement arithmetic. Check invented threshold boundaries and run isolated alternated kernels and deterministic replay."
sections:
  Summary: |-
    Measure and replace the bearing threshold search

    Change only the descending threshold search to partition_point. Preserve external sine and cosine and existing displacement arithmetic. Check invented threshold boundaries and run isolated alternated kernels and deterministic replay.
  Scope: |-
    - In scope: Change only the descending threshold search to partition_point. Preserve external sine and cosine and existing displacement arithmetic. Check invented threshold boundaries and run isolated alternated kernels and deterministic replay.
    - Out of scope: unrelated refactors not required for "Measure and replace the bearing threshold search".
  Plan: "Replace the single linear threshold search with partition_point. Keep externally loaded components and displacement unchanged. Add an independent linear reference for synthetic threshold boundaries. Run native replay, existing browser checks and isolated measurements."
  Verify Steps: |-
    1. Compare bearing against the original linear selection at equality and one below and above each invented threshold, using the unchanged axis reflection. Include zero, axes and diagonals. Verify the native mission checkpoints remain identical.
    2. Reproduce the existing alternated isolated kernels with local tables. Record warmed bearing and bearing-plus-displacement results separately, with spread and identical checksums within each target. The existing browser tools cover the WASM build and runtime.
    3. Run the source checker, workspace, graphical host, public browser, ignored extractor and full local checks. Review the targeted diff and local provenance before closure.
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

Measure and replace the bearing threshold search

Change only the descending threshold search to partition_point. Preserve external sine and cosine and existing displacement arithmetic. Check invented threshold boundaries and run isolated alternated kernels and deterministic replay.

## Scope

- In scope: Change only the descending threshold search to partition_point. Preserve external sine and cosine and existing displacement arithmetic. Check invented threshold boundaries and run isolated alternated kernels and deterministic replay.
- Out of scope: unrelated refactors not required for "Measure and replace the bearing threshold search".

## Plan

Replace the single linear threshold search with partition_point. Keep externally loaded components and displacement unchanged. Add an independent linear reference for synthetic threshold boundaries. Run native replay, existing browser checks and isolated measurements.

## Verify Steps

1. Compare bearing against the original linear selection at equality and one below and above each invented threshold, using the unchanged axis reflection. Include zero, axes and diagonals. Verify the native mission checkpoints remain identical.
2. Reproduce the existing alternated isolated kernels with local tables. Record warmed bearing and bearing-plus-displacement results separately, with spread and identical checksums within each target. The existing browser tools cover the WASM build and runtime.
3. Run the source checker, workspace, graphical host, public browser, ignored extractor and full local checks. Review the targeted diff and local provenance before closure.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
