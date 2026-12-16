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

Five alternating Chromium release pairs followed one warm-up for each decoder. The same 1,336,109-byte local pack was selected through the file picker. The borrowed index reduced peak WASM linear memory through the first gameplay input from 170 to 149 pages in every pair, or 10.625 to 9.3125 MiB. Pack confirmation medians were 95.4 and 91.1 ms with overlapping ranges of 79.8–107.7 and 82.3–116.2 ms. First gameplay input medians were 1,226 and 1,302 ms with overlapping ranges of 1,068–1,262 and 1,043–1,581 ms. The measured benefit is memory. The decoder preserves validation order for missing bytes, malformed names, duplicate names, and trailing data. The reader returns borrowed slices while the owned decode API remains available.

The existing frame workload ran with SplitMix64 version 1 on Apple M1, macOS 27.2.1, Rust 1.91.0 and Chromium 160.0.8195.19. It used the same direct scenario, five seconds of warm-up, idle, scrolling, 24 extra actors, pointer movement, resize, settings, production, and a one-second presentation stall. Frame intervals exclude the injected one-second outlier in the effective-rate calculation. Timing columns are p50/p95/p99 in milliseconds. Actor work is measured per 20 ms logical tick and presentation intervals follow delivered frames.

### Native presentation

| Requested Hz | Effective Hz | Frame CPU | Frame interval | Actor work | Raster | Uploads | Peak RSS MiB |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 50 | 49.99 | 1.80/3.64/4.36 | 20.02/21.21/21.90 | 0.53/1.11/1.51 | 1.19/3.17/3.23 | 758 | 100.56 |
| 60 | 59.92 | 1.37/2.84/3.32 | 16.68/17.52/18.54 | 0.47/0.85/1.19 | 0.96/2.36/2.73 | 777 | 104.30 |
| 120 | 60.06 | 0.15/1.67/2.43 | 16.67/17.55/18.57 | 0.33/0.53/0.88 | 0.58/1.70/2.37 | 888 | 105.12 |

Core Graphics reported a 60 Hz display. The 120-request run reached 60.06 effective presentations per second, so these measurements do not establish physical high-refresh behavior.

### Headless Chromium presentation

| Requested Hz | Effective Hz | Frame CPU | Frame interval | Actor work | Raster | Uploads | Peak WASM MiB |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 50 | 46.72 | 2.12/4.13/4.79 | 25.27/34.98/40.22 | 0.82/1.23/1.50 | 1.14/4.04/4.68 | 758 | 9.94 |
| 60 | 50.61 | 1.58/4.57/4.92 | 24.23/35.62/39.97 | 0.85/1.18/1.59 | 0.95/4.66/4.78 | 777 | 9.75 |
| 120 | 50.29 | 0.19/3.24/4.80 | 21.38/37.19/42.33 | 0.82/1.16/1.54 | 0.94/4.61/4.74 | 888 | 9.75 |

- Battlefield reasons recorded in request order 50/60/120 were 0/121/851 cache hits, 3/3/3 invalid textures, 72/72/72 camera changes, and 537/536/539 other changed publications. Upload counts include modal and transition pictures.
- The quieter Chromium runs observed up to five active, modulated FM voices. A 512-frame refill took 0.25/0.34/0.34 ms at p99 against a 10.67 ms block duration. The observed worklet underruns totaled 18,432/43,520/112,128 audio frames, with 0/3,584/7,168 during scroll and 2,304/0/2,048 in the stall interval. The initial runs with concurrent workload showed longer delivery intervals and more underruns while refill CPU remained below the block duration. These samples did not justify changing the mixer. PCM, buffer transfer ownership, and queue reset use their existing verified paths.
- The existing 90,000-tick Chromium churn profile completed in 18.07 seconds including browser yields and ended with 11,250 retirements and eight live actors. Peak linear memory was 11.31 MiB. It provides a current timing observation without a performance claim across stream versions. The earlier native map phase contains its paired churn measurements.
