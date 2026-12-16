---
id: "202612160839-VCS9QH"
title: "Freeze the one-byte random range contract"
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
  - "Exhaust all 16777216 inputs and verify one draw per call including singleton and full-span behavior. Require identical old-stream logical replay."
  - "python3 tools/test_coverage.py full --offline"
  - "python3 tools/test_coverage.py public --offline --browser"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T09:35:16.843Z"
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
    at: "2026-12-16T10:35:09.141Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T10:35:09.141Z"
doc_updated_by: "CODER"
description: "Compare the production mapping against the pre-change mask algorithm for every byte and bound combination, with complete draw accounting and no change to the legacy stream."
sections:
  Summary: |-
    Freeze the one-byte random range contract

    Compare the production mapping against the pre-change mask algorithm for every byte and bound combination, with complete draw accounting and no change to the legacy stream.
  Scope: |-
    - In scope: Compare the production mapping against the pre-change mask algorithm for every byte and bound combination, with complete draw accounting and no change to the legacy stream.
    - Out of scope: unrelated refactors not required for "Freeze the one-byte random range contract".
  Plan: "Share the pure range mapping with GameRandom::range and freeze its result using an independent old-algorithm oracle. Verify one byte per call and allow the later generator migration to change only the byte source."
  Verify Steps: |-
    1. Exhaust all 16777216 byte and bound combinations against the original mapping. Verify reversed bounds, singleton and full-span results and complete one-byte accounting.
    2. Run the native replay and exact pre-change stream fixtures. Verify the normal generator and call order are unchanged. Run the source checker, workspace, graphical host, ignored extractor, public browser and full local suites.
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

Freeze the one-byte random range contract

Compare the production mapping against the pre-change mask algorithm for every byte and bound combination, with complete draw accounting and no change to the legacy stream.

## Scope

- In scope: Compare the production mapping against the pre-change mask algorithm for every byte and bound combination, with complete draw accounting and no change to the legacy stream.
- Out of scope: unrelated refactors not required for "Freeze the one-byte random range contract".

## Plan

Share the pure range mapping with GameRandom::range and freeze its result using an independent old-algorithm oracle. Verify one byte per call and allow the later generator migration to change only the byte source.

## Verify Steps

1. Exhaust all 16777216 byte and bound combinations against the original mapping. Verify reversed bounds, singleton and full-span results and complete one-byte accounting.
2. Run the native replay and exact pre-change stream fixtures. Verify the normal generator and call order are unchanged. Run the source checker, workspace, graphical host, ignored extractor, public browser and full local suites.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
