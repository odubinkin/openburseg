---
id: "202612160839-PHXGH2"
title: "Reuse mission sprite scratch storage"
result_summary: "Reused bounded sprite scratch in the mission paint path while preserving the owned preview."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 9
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
  state: "ok"
  updated_at: "2026-12-16T10:35:02.955Z"
  updated_by: "CODER"
  note: "Synthetic clipping, overlap, transparency, missing tiles and both flips and the native image replay passed. Allocation tracing confirms a single raster allocation after warm-up and no per-piece calls; independent timing and publication profiles completed. Source checker, workspace, graphical host, ignored extractor, public browser and full local suite passed with 700 library and 81 host tests."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T10:35:03.435Z"
  updated_by: "EVALUATOR"
  note: "Mission raster reuses a bounded piece buffer with exact authored output."
  evaluated_sha: "72a511d6aad4e68f26802d6f51648d97471b5ce7"
  blueprint_digest: "173111ec3a4cb260b1358eebdfabb1ae024b06bb1bc8fc3a32b6ae0334796d3e"
  evidence_refs:
    - ".agentplane/tasks/202612160839-PHXGH2/README.md"
    - ".agentplane/tasks/202612160839-PHXGH2/quality/20261216-103503435-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160839-PHXGH2/quality/20261216-103503435-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160839-PHXGH2/quality/20261216-103503435-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160839-PHXGH2/blueprint/resolved-snapshot.json"
    - "72a511d6aad4; synthetic raster and native replay tests, allocation and timing runs, full suite and browser"
  findings:
    - "Owned previews and opacity claims remain intact. The per-piece allocation is eliminated. Timing spread and publication profiling do not support broader renderer changes."
commit:
  hash: "72a511d6aad4e68f26802d6f51648d97471b5ce7"
  message: "🧩 PHXGH2 code: reuse bounded sprite piece scratch during mission rasterization"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: Authored pixels, missing tiles, native replay, allocation counts, and full checks passed."
events:
  -
    type: "status"
    at: "2026-12-16T10:15:51.393Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T10:35:02.955Z"
    author: "CODER"
    state: "ok"
    note: "Synthetic clipping, overlap, transparency, missing tiles and both flips and the native image replay passed. Allocation tracing confirms a single raster allocation after warm-up and no per-piece calls; independent timing and publication profiles completed. Source checker, workspace, graphical host, ignored extractor, public browser and full local suite passed with 700 library and 81 host tests."
  -
    type: "status"
    at: "2026-12-16T10:35:06.308Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Authored pixels, missing tiles, native replay, allocation counts, and full checks passed."
doc_version: 3
doc_updated_at: "2026-12-16T10:35:06.308Z"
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
    ### 2026-12-16T10:35:02.955Z — VERIFY — ok

    By: CODER

    Note: Synthetic clipping, overlap, transparency, missing tiles and both flips and the native image replay passed. Allocation tracing confirms a single raster allocation after warm-up and no per-piece calls; independent timing and publication profiles completed. Source checker, workspace, graphical host, ignored extractor, public browser and full local suite passed with 700 library and 81 host tests.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T10:29:41.693Z, excerpt_hash=sha256:1c8b0ce5278a679c486f091757a50264da08dc5e38ae9764bdeae090afdd4f82

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160839-PHXGH2/blueprint/resolved-snapshot.json
    - old_digest: 173111ec3a4cb260b1358eebdfabb1ae024b06bb1bc8fc3a32b6ae0334796d3e
    - current_digest: 173111ec3a4cb260b1358eebdfabb1ae024b06bb1bc8fc3a32b6ae0334796d3e
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160839-PHXGH2

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160839-PHXGH2
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    The mission painter reuses a 4,096-byte stack buffer and the owned preview still returns a Vec. Synthetic checks cover independent column-major sampling with both flips and transparency, insufficient storage, missing tiles, negative-edge clipping, and occupied/priority ordering. Native replay checkpoints are unchanged.

    Independent allocation tracing reported 8,500 to 500 calls over 500 warmed rasters at stage 1 and 9,000 to 500 at stage 9. That removes the 16/17 piece allocations per raster while retaining its single output allocation. Publication stayed at five allocations per observation. Timed release binaries ran without allocation instrumentation on M1 arm64 macOS and rustc 1.91.0. Five runs per revision alternated after two warm-ups with the same viewport and settled mission observations. Stage 1 raster p50 was 683.334 µs [585.708, 785.291] to 671.125 [582.000, 674.125] and stage 9 833.333 [714.375, 847.833] to 817.500 [709.875, 952.084]. Raster p95 and p99 spreads overlapped. Publication p50 was about 1.8–1.9 µs on either revision and p99 spreads overlapped. A separate instrumented run attributed about 12% and 24% of the sampled raster time to the full piece decoder in the two views. These budgets did not justify tile resolution or publication rewrites in this task, and no frame speedup is inferred.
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
### 2026-12-16T10:35:02.955Z — VERIFY — ok

By: CODER

Note: Synthetic clipping, overlap, transparency, missing tiles and both flips and the native image replay passed. Allocation tracing confirms a single raster allocation after warm-up and no per-piece calls; independent timing and publication profiles completed. Source checker, workspace, graphical host, ignored extractor, public browser and full local suite passed with 700 library and 81 host tests.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T10:29:41.693Z, excerpt_hash=sha256:1c8b0ce5278a679c486f091757a50264da08dc5e38ae9764bdeae090afdd4f82

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160839-PHXGH2/blueprint/resolved-snapshot.json
- old_digest: 173111ec3a4cb260b1358eebdfabb1ae024b06bb1bc8fc3a32b6ae0334796d3e
- current_digest: 173111ec3a4cb260b1358eebdfabb1ae024b06bb1bc8fc3a32b6ae0334796d3e
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160839-PHXGH2

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160839-PHXGH2
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

The mission painter reuses a 4,096-byte stack buffer and the owned preview still returns a Vec. Synthetic checks cover independent column-major sampling with both flips and transparency, insufficient storage, missing tiles, negative-edge clipping, and occupied/priority ordering. Native replay checkpoints are unchanged.

Independent allocation tracing reported 8,500 to 500 calls over 500 warmed rasters at stage 1 and 9,000 to 500 at stage 9. That removes the 16/17 piece allocations per raster while retaining its single output allocation. Publication stayed at five allocations per observation. Timed release binaries ran without allocation instrumentation on M1 arm64 macOS and rustc 1.91.0. Five runs per revision alternated after two warm-ups with the same viewport and settled mission observations. Stage 1 raster p50 was 683.334 µs [585.708, 785.291] to 671.125 [582.000, 674.125] and stage 9 833.333 [714.375, 847.833] to 817.500 [709.875, 952.084]. Raster p95 and p99 spreads overlapped. Publication p50 was about 1.8–1.9 µs on either revision and p99 spreads overlapped. A separate instrumented run attributed about 12% and 24% of the sampled raster time to the full piece decoder in the two views. These budgets did not justify tile resolution or publication rewrites in this task, and no frame speedup is inferred.
