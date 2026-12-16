---
id: "202612160839-PHXGH2"
title: "Reuse mission sprite scratch storage"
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
  - "Compare clipping, flip, transparency, overlapping priority and late missing tile cases; pixel-compare publications and measure warmed allocation and render tails."
  - "python3 tools/test_coverage.py full --offline"
  - "python3 tools/test_coverage.py public --offline --browser"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T09:54:58.822Z"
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
    at: "2026-12-16T10:15:51.393Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T10:15:51.393Z"
doc_updated_by: "CODER"
description: "Remove temporary piece allocations while preserving preview APIs and first opaque occupancy. Profile tile resolution and publication separately and retain only measured equivalent changes."
sections:
  Summary: |-
    Reuse mission sprite scratch storage

    Remove temporary piece allocations while preserving preview APIs and first opaque occupancy. Profile tile resolution and publication separately and retain only measured equivalent changes.
  Scope: |-
    - In scope: Remove temporary piece allocations while preserving preview APIs and first opaque occupancy. Profile tile resolution and publication separately and retain only measured equivalent changes.
    - Out of scope: unrelated refactors not required for "Reuse mission sprite scratch storage".
  Plan: "Reuse bounded painter scratch under the existing renderer. Keep the owned preview API, validate decode completeness and compare native raster bytes. Profile further tile work and publication independently."
  Verify Steps: |-
    1. Compare clipped, flipped, transparent, missing-tile and overlapping authored pieces against the owned decoder and native image checkpoints. Reuse one painter scratch buffer and prove no per-piece allocations after warm-up.
    2. Profile tile resolution and raster publication independently before further changes. Preserve the current viewport and redraw behavior. Measure timing and allocation counts separately on representative frames.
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

Reuse mission sprite scratch storage

Remove temporary piece allocations while preserving preview APIs and first opaque occupancy. Profile tile resolution and publication separately and retain only measured equivalent changes.

## Scope

- In scope: Remove temporary piece allocations while preserving preview APIs and first opaque occupancy. Profile tile resolution and publication separately and retain only measured equivalent changes.
- Out of scope: unrelated refactors not required for "Reuse mission sprite scratch storage".

## Plan

Reuse bounded painter scratch under the existing renderer. Keep the owned preview API, validate decode completeness and compare native raster bytes. Profile further tile work and publication independently.

## Verify Steps

1. Compare clipped, flipped, transparent, missing-tile and overlapping authored pieces against the owned decoder and native image checkpoints. Reuse one painter scratch buffer and prove no per-piece allocations after warm-up.
2. Profile tile resolution and raster publication independently before further changes. Preserve the current viewport and redraw behavior. Measure timing and allocation counts separately on representative frames.
3. Run source checker, workspace, graphical host, public browser, ignored extractor and full local checks.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
