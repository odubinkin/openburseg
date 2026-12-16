---
id: "202612160734-WHAK4X"
title: "Benchmark table and floating-point geometry"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 6
origin:
  system: "manual"
depends_on: []
tags:
  - "research"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T07:34:52.352Z"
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
    body: "Start: measure geometry kernels in an isolated release harness."
events:
  -
    type: "status"
    at: "2026-12-16T07:34:52.967Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: measure geometry kernels in an isolated release harness."
doc_version: 3
doc_updated_at: "2026-12-16T07:34:52.967Z"
doc_updated_by: "CODER"
description: "Measure Rust angle and movement arithmetic on native and WASM with a temporary data-free harness in target; report comparative timings and limitations."
sections:
  Summary: |-
    Benchmark table and floating-point geometry

    Measure Rust angle and movement arithmetic on native and WASM with a temporary data-free harness in target; report comparative timings and limitations.
  Scope: "Ignored target/geometry-math-bench and task metadata only. Benchmark native and locally available WASM, with authored inputs and runtime-loaded reference tables. Do not change application, tests or specification."
  Plan: "Build an isolated release microbenchmark, compare current bearing and movement components with direct floating-point variants and generated lookup, verify outputs and report timing spread."
  Verify Steps: "Check independently implemented reference kernels against engine source, assert identical output for exact optimizations, record nine rotated warm runs for native and WASM if available, report medians and spread, and confirm unchanged application and test tree."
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

Benchmark table and floating-point geometry

Measure Rust angle and movement arithmetic on native and WASM with a temporary data-free harness in target; report comparative timings and limitations.

## Scope

Ignored target/geometry-math-bench and task metadata only. Benchmark native and locally available WASM, with authored inputs and runtime-loaded reference tables. Do not change application, tests or specification.

## Plan

Build an isolated release microbenchmark, compare current bearing and movement components with direct floating-point variants and generated lookup, verify outputs and report timing spread.

## Verify Steps

Check independently implemented reference kernels against engine source, assert identical output for exact optimizations, record nine rotated warm runs for native and WASM if available, report medians and spread, and confirm unchanged application and test tree.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
