---
id: "202612161002-9XEE89"
title: "Expand native replay workloads and diagnostics"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612160839-2JW2YA"
  - "202612160839-7293RT"
  - "202612160839-QPZTH1"
tags:
  - "code"
  - "refactoring-02"
verify:
  - "Native reference detects a rounding or extra-draw divergence and identifies the first mismatching tick, phase and field; compare all display observations and count end-of-stream before comparing values."
  - "Run source checker, workspace, graphical host, ignored extractor, public browser and full local checks."
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T10:03:04.850Z"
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
    at: "2026-12-16T11:25:42.454Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T11:25:42.454Z"
doc_updated_by: "CODER"
description: "Complete the native reference workload matrix and mismatch diagnostics in the existing test-only mission replay. Record authored stationary and moving actors, churn, effects, route failures, retries and display observations with fixed logical inputs. Reuse host stall/menu coverage and existing browser verification."
sections:
  Summary: |-
    Expand native replay workloads and diagnostics

    Complete the native reference workload matrix and mismatch diagnostics in the existing test-only mission replay. Record authored stationary and moving actors, churn, effects, route failures, retries and display observations with fixed logical inputs. Reuse host stall/menu coverage and existing browser verification.
  Scope: |-
    - In scope: Complete the native reference workload matrix and mismatch diagnostics in the existing test-only mission replay. Record authored stationary and moving actors, churn, effects, route failures, retries and display observations with fixed logical inputs. Reuse host stall/menu coverage and existing browser verification.
    - Out of scope: unrelated refactors not required for "Expand native replay workloads and diagnostics".
  Plan: "Complete synthetic workload and digest coverage using the existing native replay and host test boundaries. Record compact reference observations and check count, phase and field diagnostics. Keep the existing browser verification path."
  Verify Steps: |-
    1. Exercise the authored native replay workloads including stationary actors, movement, repeated creation/release, dense effects, route failure, blocked retry, menu return, camera motion and a one-second observation stall.
    2. Count records before comparison. Hash fixed-width field groups in stable order and include each display observation. Report the first changed tick, phase and field using focused trace diagnostics. Demonstrate detection of a deliberately injected change and retain native release/debug agreement.
    3. Run source checker, workspace, graphical host, public browser, ignored extractor and full local checks.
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

Expand native replay workloads and diagnostics

Complete the native reference workload matrix and mismatch diagnostics in the existing test-only mission replay. Record authored stationary and moving actors, churn, effects, route failures, retries and display observations with fixed logical inputs. Reuse host stall/menu coverage and existing browser verification.

## Scope

- In scope: Complete the native reference workload matrix and mismatch diagnostics in the existing test-only mission replay. Record authored stationary and moving actors, churn, effects, route failures, retries and display observations with fixed logical inputs. Reuse host stall/menu coverage and existing browser verification.
- Out of scope: unrelated refactors not required for "Expand native replay workloads and diagnostics".

## Plan

Complete synthetic workload and digest coverage using the existing native replay and host test boundaries. Record compact reference observations and check count, phase and field diagnostics. Keep the existing browser verification path.

## Verify Steps

1. Exercise the authored native replay workloads including stationary actors, movement, repeated creation/release, dense effects, route failure, blocked retry, menu return, camera motion and a one-second observation stall.
2. Count records before comparison. Hash fixed-width field groups in stable order and include each display observation. Report the first changed tick, phase and field using focused trace diagnostics. Demonstrate detection of a deliberately injected change and retain native release/debug agreement.
3. Run source checker, workspace, graphical host, public browser, ignored extractor and full local checks.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

- The authored 48-tick native workload records 50 observations, including both blocked attempts and the repaired retry. It exercises an interrupted FIELD pass, stationary and moving actors, seven retirements, 32 simultaneous effects, a rejected route, and camera movement. The earlier native golden still covers direct entry and a campaign reload, and the short manual replay still passes.
- The reference contains only fixed-width digests of the authored workload. Collection keys, contact sequence, publications, palette, and RGBA pixels are encoded in explicit order. A mismatch selects the first differing interval and reports its earliest tick, retry ordinal, phase, and field. A deliberate extra draw identifies `random.stream_state` at tick 17. Truncated and extended traces fail the count check.
- Native debug and optimized replay runs agree. The in-memory host also replays a one-second observation stall and drains it as 5, 5, and 2 fixed ticks before the idle presentation. The authored production panel test covers menu return.
