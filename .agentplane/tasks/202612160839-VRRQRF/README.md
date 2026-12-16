---
id: "202612160839-VRRQRF"
title: "Bound transport and Fremen searches on the old RNG"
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
  - "Prove termination under controlled constant output, complete fallback at every budget boundary, rectangular origin feasibility, retry rollback, and old replay agreement until fallback."
  - "python3 tools/test_coverage.py full --offline"
  - "python3 tools/test_coverage.py public --offline --browser"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T09:35:16.489Z"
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
    at: "2026-12-16T10:42:16.535Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T10:42:16.535Z"
doc_updated_by: "CODER"
description: "Preserve candidate predicates, coordinate draw order and rollback. Bound random probes and use deterministic single scans for transport and group origin. Establish feasibility and observe fallback distribution before the generator switch."
sections:
  Summary: |-
    Bound transport and Fremen searches on the old RNG

    Preserve candidate predicates, coordinate draw order and rollback. Bound random probes and use deterministic single scans for transport and group origin. Establish feasibility and observe fallback distribution before the generator switch.
  Scope: |-
    - In scope: Preserve candidate predicates, coordinate draw order and rollback. Bound random probes and use deterministic single scans for transport and group origin. Establish feasibility and observe fallback distribution before the generator switch.
    - Out of scope: unrelated refactors not required for "Bound transport and Fremen searches on the old RNG".
  Plan: "Separate the coordinate domain from a bounded random probe and a one-pass fallback. Preserve row order, occupancy, fixed-axis draw behavior and RNG rollback. Use the same bounded probe for Fremen pairs and the off-screen feasibility scan. Keep the old generator for this task."
  Verify Steps: |-
    1. Exercise transport modes 0–5 with a constant draw, last-attempt success, a single remaining cell and an empty domain. Trace draw counts, row-major wrap and scan size. Verify modes 6 and 7 and failures preserve existing commit rules.
    2. Exercise Fremen fallback, its nested probe budget, off-screen feasibility on all 3x3 eligibility sets and rectangular viewports, visible-only failure, empty transport domain and retry rollback.
    3. Compare the native authored replay on the old stream until the first fallback. Inspect distribution on sparse and saturated fixtures. Run the source checker, workspace, graphical host, ignored extractor, public browser and full local suites.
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

Bound transport and Fremen searches on the old RNG

Preserve candidate predicates, coordinate draw order and rollback. Bound random probes and use deterministic single scans for transport and group origin. Establish feasibility and observe fallback distribution before the generator switch.

## Scope

- In scope: Preserve candidate predicates, coordinate draw order and rollback. Bound random probes and use deterministic single scans for transport and group origin. Establish feasibility and observe fallback distribution before the generator switch.
- Out of scope: unrelated refactors not required for "Bound transport and Fremen searches on the old RNG".

## Plan

Separate the coordinate domain from a bounded random probe and a one-pass fallback. Preserve row order, occupancy, fixed-axis draw behavior and RNG rollback. Use the same bounded probe for Fremen pairs and the off-screen feasibility scan. Keep the old generator for this task.

## Verify Steps

1. Exercise transport modes 0–5 with a constant draw, last-attempt success, a single remaining cell and an empty domain. Trace draw counts, row-major wrap and scan size. Verify modes 6 and 7 and failures preserve existing commit rules.
2. Exercise Fremen fallback, its nested probe budget, off-screen feasibility on all 3x3 eligibility sets and rectangular viewports, visible-only failure, empty transport domain and retry rollback.
3. Compare the native authored replay on the old stream until the first fallback. Inspect distribution on sparse and saturated fixtures. Run the source checker, workspace, graphical host, ignored extractor, public browser and full local suites.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
