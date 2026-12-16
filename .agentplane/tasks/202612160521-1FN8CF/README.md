---
id: "202612160521-1FN8CF"
title: "Improve battlefield and pause fade responsiveness"
result_summary: "paint terrain by tile and speed up the Settings fade"
status: "DONE"
priority: "high"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on:
  - "202612160441-7BN7BV"
  - "202612160441-WPMJQG"
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T05:22:11.859Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T05:29:24.508Z"
  updated_by: "CODER"
  note: "The median total for twelve synthetic release rasterizations went from 12.21 ms to 3.81 ms over three interleaved runs. The pixel-by-pixel reference and sprite priority test passed. The full release workspace passed 810 tests including ignored cases. Chromium measured FM and PCM on the audio thread and passed the settings smoke after the test probe correction. Three Node audio tests, WASM checks, and git diff --check passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T05:29:25.251Z"
  updated_by: "EVALUATOR"
  note: "paint terrain by tile and speed up the Settings fade"
  evaluated_sha: "d66c39a62cc6b263348a00e89ddfaf952d489496"
  blueprint_digest: "f3eabb9fc73ab97f4575902f586bc159f70957843a5f2db9e826ad21e6b7cdeb"
  evidence_refs:
    - ".agentplane/tasks/202612160521-1FN8CF/README.md"
    - ".agentplane/tasks/202612160521-1FN8CF/quality/20261216-052925251-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160521-1FN8CF/quality/20261216-052925251-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160521-1FN8CF/quality/20261216-052925251-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160521-1FN8CF/blueprint/resolved-snapshot.json"
    - "src/bin/host/gameplay.rs"
    - "d66c39a62cc6b263348a00e89ddfaf952d489496"
  findings:
    - "The median total for twelve synthetic release rasterizations went from 12.21 ms to 3.81 ms over three interleaved runs. The pixel-by-pixel reference and sprite priority test passed. The full release workspace passed 810 tests including ignored cases. Chromium measured FM and PCM on the audio thread and passed the settings smoke after the test probe correction. Three Node audio tests, WASM checks, and git diff --check passed."
commit:
  hash: "d66c39a62cc6b263348a00e89ddfaf952d489496"
  message: "🧩 1FN8CF code: paint terrain by tile and speed up the Settings fade"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: The median total for twelve synthetic release rasterizations went from 12.21 ms to 3.81 ms over three interleaved runs. The pixel-by-pixel reference and sprite priority test passed. The full release workspace passed 810 tests including ignored cases. Chromium measured FM and PCM on the audio thread and passed the settings smoke after the test probe correction. Three Node audio tests, WASM checks, and git diff --check passed."
events:
  -
    type: "status"
    at: "2026-12-16T05:22:12.684Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T05:29:24.508Z"
    author: "CODER"
    state: "ok"
    note: "The median total for twelve synthetic release rasterizations went from 12.21 ms to 3.81 ms over three interleaved runs. The pixel-by-pixel reference and sprite priority test passed. The full release workspace passed 810 tests including ignored cases. Chromium measured FM and PCM on the audio thread and passed the settings smoke after the test probe correction. Three Node audio tests, WASM checks, and git diff --check passed."
  -
    type: "status"
    at: "2026-12-16T05:29:28.355Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: The median total for twelve synthetic release rasterizations went from 12.21 ms to 3.81 ms over three interleaved runs. The pixel-by-pixel reference and sprite priority test passed. The full release workspace passed 810 tests including ignored cases. Chromium measured FM and PCM on the audio thread and passed the settings smoke after the test probe correction. Three Node audio tests, WASM checks, and git diff --check passed."
doc_version: 3
doc_updated_at: "2026-12-16T05:29:28.355Z"
doc_updated_by: "CODER"
description: "Reduce repeated per-pixel terrain lookup and avoid rasterizing intermediate settings fade observations. Shorten the settings palette transition while preserving fixed simulation ticks and audio dispatch."
sections:
  Summary: "Address reported slow battlefield pace and sluggish official Settings fade."
  Scope: "Battlefield compositor, Settings opening in the host, presentation and host tests. Use synthetic fixtures for new tests. Preserve pause input, ordered sounds, and the fixed world step."
  Plan: "Reduce terrain raster work and pace Settings palette steps independently of the actor clock."
  Verify Steps: |-
    1. Compare the existing synthetic mission replay timings before and after the change and verify pixel equality across clipped, shrouded and animated terrain.
    2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Confirm the Settings fade dispatches sound, suspends mission work and reports missing art.
    3. Run python3 tools/build_web.py, node --test web/audio.test.cjs and the Chromium smoke test.
    4. Run git diff --check and confirm only source and synthetic test artifacts are included.
  Verification: |-
    Pending.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T05:29:24.508Z — VERIFY — ok

    By: CODER

    Note: The median total for twelve synthetic release rasterizations went from 12.21 ms to 3.81 ms over three interleaved runs. The pixel-by-pixel reference and sprite priority test passed. The full release workspace passed 810 tests including ignored cases. Chromium measured FM and PCM on the audio thread and passed the settings smoke after the test probe correction. Three Node audio tests, WASM checks, and git diff --check passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:29:24.228Z, excerpt_hash=sha256:6624c209179b20966fd50ddc0c32b96a4e5547ccb0a842776c42cc24edd95178

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160521-1FN8CF/blueprint/resolved-snapshot.json
    - old_digest: f3eabb9fc73ab97f4575902f586bc159f70957843a5f2db9e826ad21e6b7cdeb
    - current_digest: f3eabb9fc73ab97f4575902f586bc159f70957843a5f2db9e826ad21e6b7cdeb
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160521-1FN8CF

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160521-1FN8CF
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert this task implementation and rerun the full suite."
  Findings: |-
    Result: pass
    Evidence: The median total for twelve synthetic release rasterizations went from 12.21 ms to 3.81 ms over three interleaved runs. The pixel-by-pixel reference and sprite priority test passed. The full release workspace passed 810 tests including ignored cases. Chromium measured FM and PCM on the audio thread and passed the settings smoke after the test probe correction. Three Node audio tests, WASM checks, and git diff --check passed.
    Scope: src/bin/host/gameplay.rs, src/bin/host/screens.rs, src/bin/host/tests/screen_boundaries.rs, src/bin/play.rs, src/bin/startup_host/mod.rs, src/presentation/live.rs, src/presentation/live/frames/modal.rs, src/presentation/live/render.rs, src/presentation/live/render/terrain_sampling_tests.rs, tools/smoke_web.cjs
    No extracted or ROM data were added.
id_source: "generated"
---
## Summary

Address reported slow battlefield pace and sluggish official Settings fade.

## Scope

Battlefield compositor, Settings opening in the host, presentation and host tests. Use synthetic fixtures for new tests. Preserve pause input, ordered sounds, and the fixed world step.

## Plan

Reduce terrain raster work and pace Settings palette steps independently of the actor clock.

## Verify Steps

1. Compare the existing synthetic mission replay timings before and after the change and verify pixel equality across clipped, shrouded and animated terrain.
2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Confirm the Settings fade dispatches sound, suspends mission work and reports missing art.
3. Run python3 tools/build_web.py, node --test web/audio.test.cjs and the Chromium smoke test.
4. Run git diff --check and confirm only source and synthetic test artifacts are included.

## Verification

Pending.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T05:29:24.508Z — VERIFY — ok

By: CODER

Note: The median total for twelve synthetic release rasterizations went from 12.21 ms to 3.81 ms over three interleaved runs. The pixel-by-pixel reference and sprite priority test passed. The full release workspace passed 810 tests including ignored cases. Chromium measured FM and PCM on the audio thread and passed the settings smoke after the test probe correction. Three Node audio tests, WASM checks, and git diff --check passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:29:24.228Z, excerpt_hash=sha256:6624c209179b20966fd50ddc0c32b96a4e5547ccb0a842776c42cc24edd95178

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160521-1FN8CF/blueprint/resolved-snapshot.json
- old_digest: f3eabb9fc73ab97f4575902f586bc159f70957843a5f2db9e826ad21e6b7cdeb
- current_digest: f3eabb9fc73ab97f4575902f586bc159f70957843a5f2db9e826ad21e6b7cdeb
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160521-1FN8CF

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160521-1FN8CF
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert this task implementation and rerun the full suite.

## Findings

Result: pass
Evidence: The median total for twelve synthetic release rasterizations went from 12.21 ms to 3.81 ms over three interleaved runs. The pixel-by-pixel reference and sprite priority test passed. The full release workspace passed 810 tests including ignored cases. Chromium measured FM and PCM on the audio thread and passed the settings smoke after the test probe correction. Three Node audio tests, WASM checks, and git diff --check passed.
Scope: src/bin/host/gameplay.rs, src/bin/host/screens.rs, src/bin/host/tests/screen_boundaries.rs, src/bin/play.rs, src/bin/startup_host/mod.rs, src/presentation/live.rs, src/presentation/live/frames/modal.rs, src/presentation/live/render.rs, src/presentation/live/render/terrain_sampling_tests.rs, tools/smoke_web.cjs
No extracted or ROM data were added.
