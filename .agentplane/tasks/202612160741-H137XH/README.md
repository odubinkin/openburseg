---
id: "202612160741-H137XH"
title: "Record geometry decisions and refine the Rust refactoring plan"
status: "DOING"
priority: "med"
owner: "DOCS"
revision: 6
origin:
  system: "manual"
depends_on: []
tags:
  - "docs"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T07:42:00.380Z"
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
    author: "DOCS"
    body: "Start: continue direct-mode task in current checkout."
events:
  -
    type: "status"
    at: "2026-12-16T07:42:00.998Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T07:42:00.998Z"
doc_updated_by: "DOCS"
description: "Update docs/specs/refactoring-02.md with the agreed partition_point bearing and existing lookup and displacement paths, paired benchmark evidence and further source review of remaining costs. Keep data external."
sections:
  Summary: |-
    Record geometry decisions and refine the Rust refactoring plan

    Update docs/specs/refactoring-02.md with the agreed partition_point bearing and existing lookup and displacement paths, paired benchmark evidence and further source review of remaining costs. Keep data external.
  Scope: "Only docs/specs/refactoring-02.md, task records and local ignored benchmark output under target/geometry-math-bench. No engine, test or pack format changes."
  Plan: "Benchmark the selected bearing plus existing scalar displacement, audit arithmetic callers and remaining snapshot paths, update the specification with actionable gates and validate it locally."
  Verify Steps: "Verify identical linear and partition search results and combined checksums on native and Chromium WASM. Compare warmed distributions and source call sites. Check specification links, line budget, math decisions, no embedded game data, git diff --check, node .agentplane/policy/check-routing.mjs and ap doctor. Review final git status."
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

Record geometry decisions and refine the Rust refactoring plan

Update docs/specs/refactoring-02.md with the agreed partition_point bearing and existing lookup and displacement paths, paired benchmark evidence and further source review of remaining costs. Keep data external.

## Scope

Only docs/specs/refactoring-02.md, task records and local ignored benchmark output under target/geometry-math-bench. No engine, test or pack format changes.

## Plan

Benchmark the selected bearing plus existing scalar displacement, audit arithmetic callers and remaining snapshot paths, update the specification with actionable gates and validate it locally.

## Verify Steps

Verify identical linear and partition search results and combined checksums on native and Chromium WASM. Compare warmed distributions and source call sites. Check specification links, line budget, math decisions, no embedded game data, git diff --check, node .agentplane/policy/check-routing.mjs and ap doctor. Review final git status.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
