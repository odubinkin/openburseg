---
id: "202612160839-7293RT"
title: "Build an authored cross-target replay reference"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612160826-8V6P8G"
  - "202612160827-P63MG1"
tags:
  - "code"
  - "refactoring-02"
verify:
  - "Compare both targets and revisions on common synthetic workloads. Require paired and end-of-stream equality, deliberate divergence detection, and first-phase diagnostics."
  - "python3 tools/test_coverage.py full --offline"
  - "python3 tools/test_coverage.py public --offline --browser"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T09:06:01.570Z"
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
doc_updated_at: "2026-12-16T09:14:09.328Z"
doc_updated_by: "CODER"
description: "Stream versioned native and Chromium phase digests for identical synthetic mission inputs. Cover direct entry, campaign reload, presentation, audio and blocked or interrupted actors. Diagnose first differences, reject truncated and extended streams and detect injected divergence. Record reference timings separately."
sections:
  Summary: |-
    Build an authored cross-target replay reference

    Stream versioned native and Chromium phase digests for identical synthetic mission inputs. Cover direct entry, campaign reload, presentation, audio and blocked or interrupted actors. Diagnose first differences, reject truncated and extended streams and detect injected divergence. Record reference timings separately.
  Scope: |-
    - In scope: Stream versioned native and Chromium phase digests for identical synthetic mission inputs. Cover direct entry, campaign reload, presentation, audio and blocked or interrupted actors. Diagnose first differences, reject truncated and extended streams and detect injected divergence. Record reference timings separately.
    - Out of scope: unrelated refactors not required for "Build an authored cross-target replay reference".
  Plan: "Extend the existing short test with count equality. Build a dedicated, explicitly enabled native/WASM replay target with authored scenarios and a portable typed trace format. Stream phase digests and isolate first differences on a diagnostic rerun. Prove comparator strictness and intentional divergence detection before creating a reference. Separate timing from trace capture and retain a reproducible command for later stage comparisons."
  Verify Steps: |-
    1. The short repeatability test compares record counts before pairing and exercises a truncated and an extra stream internally or through the long comparator.
    2. Build and run the dedicated synthetic reference on native Rust and Chromium WebAssembly. Give both targets identical fixture, seeds, schedule, viewport and audio preferences. Verify fixed-width, versioned logical fields and stage ordering. Compare rendering and PCM only on the same target.
    3. Compare before and after authored runs for direct entry, campaign reload, moving and stationary actors, churn, route failure, dense effects, blocked and interrupted scheduler paths, menu and camera motion and a one-second stall. Require first tick, phase and field on injection of a changed rounding boundary or extra draw. Rerun the differing interval with field diagnostics. Exercise strict end-of-stream on both targets.
    4. Run a timed release replay after warming with correctness traces disabled. Record the benchmark protocol and retain a baseline suitable for alternated native and WASM comparisons. Public and full suites must pass via python3 tools/test_coverage.py public --offline --browser and python3 tools/test_coverage.py full --offline. Inspect the standard application package to verify it excludes the harness.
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

Build an authored cross-target replay reference

Stream versioned native and Chromium phase digests for identical synthetic mission inputs. Cover direct entry, campaign reload, presentation, audio and blocked or interrupted actors. Diagnose first differences, reject truncated and extended streams and detect injected divergence. Record reference timings separately.

## Scope

- In scope: Stream versioned native and Chromium phase digests for identical synthetic mission inputs. Cover direct entry, campaign reload, presentation, audio and blocked or interrupted actors. Diagnose first differences, reject truncated and extended streams and detect injected divergence. Record reference timings separately.
- Out of scope: unrelated refactors not required for "Build an authored cross-target replay reference".

## Plan

Extend the existing short test with count equality. Build a dedicated, explicitly enabled native/WASM replay target with authored scenarios and a portable typed trace format. Stream phase digests and isolate first differences on a diagnostic rerun. Prove comparator strictness and intentional divergence detection before creating a reference. Separate timing from trace capture and retain a reproducible command for later stage comparisons.

## Verify Steps

1. The short repeatability test compares record counts before pairing and exercises a truncated and an extra stream internally or through the long comparator.
2. Build and run the dedicated synthetic reference on native Rust and Chromium WebAssembly. Give both targets identical fixture, seeds, schedule, viewport and audio preferences. Verify fixed-width, versioned logical fields and stage ordering. Compare rendering and PCM only on the same target.
3. Compare before and after authored runs for direct entry, campaign reload, moving and stationary actors, churn, route failure, dense effects, blocked and interrupted scheduler paths, menu and camera motion and a one-second stall. Require first tick, phase and field on injection of a changed rounding boundary or extra draw. Rerun the differing interval with field diagnostics. Exercise strict end-of-stream on both targets.
4. Run a timed release replay after warming with correctness traces disabled. Record the benchmark protocol and retain a baseline suitable for alternated native and WASM comparisons. Public and full suites must pass via python3 tools/test_coverage.py public --offline --browser and python3 tools/test_coverage.py full --offline. Inspect the standard application package to verify it excludes the harness.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
