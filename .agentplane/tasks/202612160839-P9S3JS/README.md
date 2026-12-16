---
id: "202612160839-P9S3JS"
title: "Evaluate remaining startup and audio costs"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612160839-0VXNFJ"
  - "202612160839-2JW2YA"
  - "202612160839-733P4Q"
  - "202612160839-P37D1K"
  - "202612160839-PHXGH2"
  - "202612160839-QPZTH1"
tags:
  - "code"
  - "refactoring-02"
verify:
  - "Re-run warmed 90000-tick and 50/60/120 presentation matrices, fixture checks, peak memory and output checks. Preserve PCM and queue behavior and record conditional decisions."
  - "python3 tools/test_coverage.py full --offline"
  - "python3 tools/test_coverage.py public --offline --browser"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T10:14:46.591Z"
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
    at: "2026-12-16T11:38:52.214Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T11:38:52.214Z"
doc_updated_by: "CODER"
description: "Measure browser startup, PCM refill and frame request costs on both targets and at required request rates. Apply conditional bundle indexing or mixer changes only when profiles justify them and validate outputs and latency."
sections:
  Summary: |-
    Evaluate remaining startup and audio costs

    Measure browser startup, PCM refill and frame request costs on both targets and at required request rates. Apply conditional bundle indexing or mixer changes only when profiles justify them and validate outputs and latency.
  Scope: |-
    - In scope: Measure browser startup, PCM refill and frame request costs on both targets and at required request rates. Apply conditional bundle indexing or mixer changes only when profiles justify them and validate outputs and latency.
    - Out of scope: unrelated refactors not required for "Evaluate remaining startup and audio costs".
  Plan: "Repeat the historical presentation workload with the current verification tools and separately profile startup memory and audio refill. Take only changes supported by measurements. Validate exact observable output on each affected target."
  Verify Steps: |-
    1. Repeat the existing 50/60/120 presentation runs with unchanged workload and generator version, recording effective refresh, redraw reasons, CPU and frame percentiles, peak memory and uploads. Measure browser startup and audio refill separately from frame timing. Keep local assets transient and use existing browser verification.
    2. If an archive or mixer change is warranted by measured cost, compare before and after within the affected target with at least five warmed alternated release runs. Preserve malformed archive error timing, PCM samples, output ordering and queue reset, and measure underruns under scroll and stalls.
    3. Record which conditional changes meet the evidence threshold and verify source checker, workspace, graphical host, public browser, ignored extractor and full local suite on the final tree.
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

Evaluate remaining startup and audio costs

Measure browser startup, PCM refill and frame request costs on both targets and at required request rates. Apply conditional bundle indexing or mixer changes only when profiles justify them and validate outputs and latency.

## Scope

- In scope: Measure browser startup, PCM refill and frame request costs on both targets and at required request rates. Apply conditional bundle indexing or mixer changes only when profiles justify them and validate outputs and latency.
- Out of scope: unrelated refactors not required for "Evaluate remaining startup and audio costs".

## Plan

Repeat the historical presentation workload with the current verification tools and separately profile startup memory and audio refill. Take only changes supported by measurements. Validate exact observable output on each affected target.

## Verify Steps

1. Repeat the existing 50/60/120 presentation runs with unchanged workload and generator version, recording effective refresh, redraw reasons, CPU and frame percentiles, peak memory and uploads. Measure browser startup and audio refill separately from frame timing. Keep local assets transient and use existing browser verification.
2. If an archive or mixer change is warranted by measured cost, compare before and after within the affected target with at least five warmed alternated release runs. Preserve malformed archive error timing, PCM samples, output ordering and queue reset, and measure underruns under scroll and stalls.
3. Record which conditional changes meet the evidence threshold and verify source checker, workspace, graphical host, public browser, ignored extractor and full local suite on the final tree.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
