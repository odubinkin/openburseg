---
id: "202612170352-KJFDA7"
title: "Review rendering requirements and correct Extended projection"
status: "DOING"
priority: "high"
owner: "CODER"
revision: 8
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "cargo test --locked -p openburseg --lib scheduler::replay_tests"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T03:52:53.619Z"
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
    body: "Start: Review the full rendering change and repair Extended coordinate handling."
  -
    author: "CODER"
    body: "Blocked: The newly shared placement fixture needs a Rustdoc module summary to meet the source checks."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout and document the shared fixture."
events:
  -
    type: "status"
    at: "2026-12-17T03:52:53.988Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Review the full rendering change and repair Extended coordinate handling."
  -
    type: "status"
    at: "2026-12-17T04:03:07.638Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: The newly shared placement fixture needs a Rustdoc module summary to meet the source checks."
  -
    type: "status"
    at: "2026-12-17T04:03:13.021Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout and document the shared fixture."
doc_version: 3
doc_updated_at: "2026-12-17T04:03:13.021Z"
doc_updated_by: "CODER"
description: "Review all eleven refactoring-03 blocks, fix fractional terrain seams, placement and radar projection and related regressions, verify desktop and WebGL without embedding pack data."
sections:
  Summary: |-
    Review rendering requirements and correct Extended projection

    Review all eleven refactoring-03 blocks, fix fractional terrain seams, placement and radar projection and related regressions, verify desktop and WebGL without embedding pack data.
  Scope: |-
    - In scope: Review all eleven refactoring-03 blocks, fix fractional terrain seams, placement and radar projection and related regressions, verify desktop and WebGL without embedding pack data.
    - Out of scope: unrelated refactors not required for "Review rendering requirements and correct Extended projection".
  Plan: "Audit all requirements, align tile sampling, world placement and radar with Extended projections, verify synthetic and local parity and document coverage limits."
  Verify Steps: |-
    1. Run cargo test --locked -p openburseg --lib and replay tests, including fractional viewport and placement cases.
    2. Run the release render_audit on desktop and WebGL for fractional shroud, placement, radar and Classic parity.
    3. Review all blocks and run python3 -B tools/provenance.py public with staged inventory review.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    Command: cargo run --locked -p openburseg-source-check
    Result: fail
    Evidence: Missing Rustdoc summary in placement_tests.rs after sharing synthetic fixtures with the test-support feature.
    Scope: Add the module summary and rerun the same verification.
id_source: "generated"
---
## Summary

Review rendering requirements and correct Extended projection

Review all eleven refactoring-03 blocks, fix fractional terrain seams, placement and radar projection and related regressions, verify desktop and WebGL without embedding pack data.

## Scope

- In scope: Review all eleven refactoring-03 blocks, fix fractional terrain seams, placement and radar projection and related regressions, verify desktop and WebGL without embedding pack data.
- Out of scope: unrelated refactors not required for "Review rendering requirements and correct Extended projection".

## Plan

Audit all requirements, align tile sampling, world placement and radar with Extended projections, verify synthetic and local parity and document coverage limits.

## Verify Steps

1. Run cargo test --locked -p openburseg --lib and replay tests, including fractional viewport and placement cases.
2. Run the release render_audit on desktop and WebGL for fractional shroud, placement, radar and Classic parity.
3. Review all blocks and run python3 -B tools/provenance.py public with staged inventory review.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Command: cargo run --locked -p openburseg-source-check
Result: fail
Evidence: Missing Rustdoc summary in placement_tests.rs after sharing synthetic fixtures with the test-support feature.
Scope: Add the module summary and rerun the same verification.
