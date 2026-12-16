---
id: "202612160839-7293RT"
title: "Extend the native mission replay reference"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 11
origin:
  system: "manual"
depends_on:
  - "202612160826-8V6P8G"
  - "202612160827-P63MG1"
tags:
  - "code"
  - "refactoring-02"
verify:
  - "Run the existing native replay tests with authored checkpoints, stream length checks and a deliberate extra draw."
  - "python3 tools/test_coverage.py public --offline --browser"
  - "python3 tools/test_coverage.py full --offline"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T09:25:01.949Z"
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
    at: "2026-12-16T09:14:09.328Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T09:30:27.476Z"
doc_updated_by: "CODER"
description: "Use the existing synthetic Rust replay tests to detect regressions between native revisions. Update the specification to keep the existing WASM build and browser checks and remove direct cross-target state comparison."
sections:
  Summary: "Pin a native synthetic replay reference in the existing scheduler tests and retain the existing WASM build and browser checks under the revised specification."
  Scope: "The existing native scheduler replay, compact authored comparisons, strict record counts and the corresponding text in docs/specs/refactoring-02.md."
  Plan: "Revise the specification and extend the existing native replay test. Keep the production build and browser verification entry points unchanged. Pin authored reference observations, compare counts before samples, and demonstrate detection of shortened, extended and deliberately altered streams."
  Verify Steps: |-
    1. The existing synthetic replay verifies the record count before pairing and rejects a truncated or extended stream.
    2. A native comparison uses authored fixtures, fixed seed and inputs, and independent checkpoints for simulation and display. Verify a deliberate extra draw is found at the first differing tick. Exercise direct entry and a campaign reload. Keep timing separate from correctness.
    3. Retain the existing WASM and browser checks. Run python3 tools/test_coverage.py public --offline --browser and python3 tools/test_coverage.py full --offline. Run source check, workspace and graphical tests, ignored extractor tests, policy routing and git diff --check.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: "The user removed the direct native-to-WASM state-comparison requirement. The revised specification uses the existing WASM build and browser checks and compares native builds with authored fixtures. The temporary browser replay prototype was discarded. The native test pins six phase digests in two intervals around direct loading and scenario reload. It detects an extra draw at tick 13 and rejects both missing and extra records. Focused replay tests passed in both debug and release."
id_source: "generated"
---
## Summary

Pin a native synthetic replay reference in the existing scheduler tests and retain the existing WASM build and browser checks under the revised specification.

## Scope

The existing native scheduler replay, compact authored comparisons, strict record counts and the corresponding text in docs/specs/refactoring-02.md.

## Plan

Revise the specification and extend the existing native replay test. Keep the production build and browser verification entry points unchanged. Pin authored reference observations, compare counts before samples, and demonstrate detection of shortened, extended and deliberately altered streams.

## Verify Steps

1. The existing synthetic replay verifies the record count before pairing and rejects a truncated or extended stream.
2. A native comparison uses authored fixtures, fixed seed and inputs, and independent checkpoints for simulation and display. Verify a deliberate extra draw is found at the first differing tick. Exercise direct entry and a campaign reload. Keep timing separate from correctness.
3. Retain the existing WASM and browser checks. Run python3 tools/test_coverage.py public --offline --browser and python3 tools/test_coverage.py full --offline. Run source check, workspace and graphical tests, ignored extractor tests, policy routing and git diff --check.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

The user removed the direct native-to-WASM state-comparison requirement. The revised specification uses the existing WASM build and browser checks and compares native builds with authored fixtures. The temporary browser replay prototype was discarded. The native test pins six phase digests in two intervals around direct loading and scenario reload. It detects an extra draw at tick 13 and rejects both missing and extra records. Focused replay tests passed in both debug and release.
