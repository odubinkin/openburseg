---
id: "202612160606-EQAR93"
title: "Measure refactoring performance against the plan baseline"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612160555-A7WJV8"
tags:
  - "refactoring-01"
  - "research"
task_kind: "analysis"
mutation_scope: "none"
blueprint_request: "analysis.light"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T06:06:06.885Z"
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
    at: "2026-12-16T06:06:07.521Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T06:06:07.521Z"
doc_updated_by: "CODER"
description: "Run a 30-minute logical mission and comparative native and Chromium release measurements using isolated local archives and identical authored inputs."
sections:
  Summary: |-
    Measure refactoring performance against the plan baseline

    Run a 30-minute logical mission and comparative native and Chromium release measurements using isolated local archives and identical authored inputs.
  Scope: |-
    - In scope: Run a 30-minute logical mission and comparative native and Chromium release measurements using isolated local archives and identical authored inputs.
    - Out of scope: unrelated refactors not required for "Measure refactoring performance against the plan baseline".
  Plan: "Build isolated before and after snapshots. Run each 90,000-tick history scenario and the same graphical replay at 50, 60 and 120 presentations per second, repeat each case, and record measurements and limitations."
  Verify Steps: "Verify both snapshot hashes, identical inputs, all long-run tick counts and sample counts. Summarize early and late history costs and frame percentiles, report delivery constraints, and keep all raw assets and generated harnesses in the ignored target tree."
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

Measure refactoring performance against the plan baseline

Run a 30-minute logical mission and comparative native and Chromium release measurements using isolated local archives and identical authored inputs.

## Scope

- In scope: Run a 30-minute logical mission and comparative native and Chromium release measurements using isolated local archives and identical authored inputs.
- Out of scope: unrelated refactors not required for "Measure refactoring performance against the plan baseline".

## Plan

Build isolated before and after snapshots. Run each 90,000-tick history scenario and the same graphical replay at 50, 60 and 120 presentations per second, repeat each case, and record measurements and limitations.

## Verify Steps

Verify both snapshot hashes, identical inputs, all long-run tick counts and sample counts. Summarize early and late history costs and frame percentiles, report delivery constraints, and keep all raw assets and generated harnesses in the ignored target tree.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
