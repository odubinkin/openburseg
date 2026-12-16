---
id: "202612160441-DC0TET"
title: "Remove mission and modal descriptor capacity"
result_summary: "remove visual descriptor capacities"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on:
  - "202612160441-804MC9"
  - "202612160441-FVZN1E"
  - "202612160441-WG6K56"
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T05:12:43.855Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T05:16:26.358Z"
  updated_by: "CODER"
  note: "All 807 release workspace tests, including ignored cases, passed. Targeted tests cover more than 208 mission and 32 modal descriptors, complete sprite lifetimes, and the previous admission rule for terrain edits. Offline WASM packaging, the Node audio suite, and Chromium smoke passed. git diff --check passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T05:16:27.350Z"
  updated_by: "EVALUATOR"
  note: "remove visual descriptor capacities"
  evaluated_sha: "789bfded7541b69511eba5b54cc9dc923cb51576"
  blueprint_digest: "3f993b300b08a3b5c2150064afae3fabf10e4795db12a677eb8dcc3af0ba39f6"
  evidence_refs:
    - ".agentplane/tasks/202612160441-DC0TET/README.md"
    - ".agentplane/tasks/202612160441-DC0TET/quality/20261216-051627350-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160441-DC0TET/quality/20261216-051627350-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160441-DC0TET/quality/20261216-051627350-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160441-DC0TET/blueprint/resolved-snapshot.json"
    - "src/presentation/live/descriptors.rs"
    - "789bfded7541b69511eba5b54cc9dc923cb51576"
  findings:
    - "All 807 release workspace tests, including ignored cases, passed. Targeted tests cover more than 208 mission and 32 modal descriptors, complete sprite lifetimes, and the previous admission rule for terrain edits. Offline WASM packaging, the Node audio suite, and Chromium smoke passed. git diff --check passed."
commit:
  hash: "789bfded7541b69511eba5b54cc9dc923cb51576"
  message: "🧩 DC0TET code: remove visual descriptor capacities"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: All 807 release workspace tests, including ignored cases, passed. Targeted tests cover more than 208 mission and 32 modal descriptors, complete sprite lifetimes, and the previous admission rule for terrain edits. Offline WASM packaging, the Node audio suite, and Chromium smoke passed. git diff --check passed."
events:
  -
    type: "status"
    at: "2026-12-16T05:12:44.505Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T05:16:26.358Z"
    author: "CODER"
    state: "ok"
    note: "All 807 release workspace tests, including ignored cases, passed. Targeted tests cover more than 208 mission and 32 modal descriptors, complete sprite lifetimes, and the previous admission rule for terrain edits. Offline WASM packaging, the Node audio suite, and Chromium smoke passed. git diff --check passed."
  -
    type: "status"
    at: "2026-12-16T05:16:30.979Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: All 807 release workspace tests, including ignored cases, passed. Targeted tests cover more than 208 mission and 32 modal descriptors, complete sprite lifetimes, and the previous admission rule for terrain edits. Offline WASM packaging, the Node audio suite, and Chromium smoke passed. git diff --check passed."
doc_version: 3
doc_updated_at: "2026-12-16T05:16:30.980Z"
doc_updated_by: "CODER"
description: "Allow every eligible logical object to render, preserve order and gameplay while exercising overflow and effects."
sections:
  Summary: "Allow every eligible logical object to render, preserve order and gameplay while exercising overflow and effects."
  Scope: "src/world/map, src/presentation/live and tests. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Allow every eligible logical object to render, preserve order and gameplay while exercising overflow and effects."
  Verify Steps: |-
    1. Run cargo test --offline --locked --lib world::map; cargo test --offline --locked --lib presentation::live. Verify the behavior in Summary using synthetic cases where available.
    2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
    3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
    4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.
  Verification: |-
    Pending implementation.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T05:16:26.358Z — VERIFY — ok

    By: CODER

    Note: All 807 release workspace tests, including ignored cases, passed. Targeted tests cover more than 208 mission and 32 modal descriptors, complete sprite lifetimes, and the previous admission rule for terrain edits. Offline WASM packaging, the Node audio suite, and Chromium smoke passed. git diff --check passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:16:25.961Z, excerpt_hash=sha256:1cc4ed5d1ffb8be6e01a846b293832cbe78ddaa38af04f8a5eaa7c5deb69b58b

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-DC0TET/blueprint/resolved-snapshot.json
    - old_digest: 3f993b300b08a3b5c2150064afae3fabf10e4795db12a677eb8dcc3af0ba39f6
    - current_digest: 3f993b300b08a3b5c2150064afae3fabf10e4795db12a677eb8dcc3af0ba39f6
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160441-DC0TET

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160441-DC0TET
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the implementation commit for this task and rerun the affected verification."
  Findings: |-
    Result: pass
    Evidence: All 807 release workspace tests, including ignored cases, passed. Targeted tests cover more than 208 mission and 32 modal descriptors, complete sprite lifetimes, and the previous admission rule for terrain edits. Offline WASM packaging, the Node audio suite, and Chromium smoke passed. git diff --check passed.
    Scope: src/presentation/live/descriptors.rs, src/presentation/live/descriptors/tests.rs, src/presentation/live/modal.rs, src/presentation/live/projection.rs, src/world/map.rs, src/world/map/boundary_tests.rs, src/world/map/construction.rs, src/world/map/effects.rs, src/world/scheduler/results.rs
    No extracted or ROM data were added.
id_source: "generated"
---
## Summary

Allow every eligible logical object to render, preserve order and gameplay while exercising overflow and effects.

## Scope

src/world/map, src/presentation/live and tests. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Allow every eligible logical object to render, preserve order and gameplay while exercising overflow and effects.

## Verify Steps

1. Run cargo test --offline --locked --lib world::map; cargo test --offline --locked --lib presentation::live. Verify the behavior in Summary using synthetic cases where available.
2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.

## Verification

Pending implementation.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T05:16:26.358Z — VERIFY — ok

By: CODER

Note: All 807 release workspace tests, including ignored cases, passed. Targeted tests cover more than 208 mission and 32 modal descriptors, complete sprite lifetimes, and the previous admission rule for terrain edits. Offline WASM packaging, the Node audio suite, and Chromium smoke passed. git diff --check passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:16:25.961Z, excerpt_hash=sha256:1cc4ed5d1ffb8be6e01a846b293832cbe78ddaa38af04f8a5eaa7c5deb69b58b

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-DC0TET/blueprint/resolved-snapshot.json
- old_digest: 3f993b300b08a3b5c2150064afae3fabf10e4795db12a677eb8dcc3af0ba39f6
- current_digest: 3f993b300b08a3b5c2150064afae3fabf10e4795db12a677eb8dcc3af0ba39f6
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160441-DC0TET

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160441-DC0TET
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the implementation commit for this task and rerun the affected verification.

## Findings

Result: pass
Evidence: All 807 release workspace tests, including ignored cases, passed. Targeted tests cover more than 208 mission and 32 modal descriptors, complete sprite lifetimes, and the previous admission rule for terrain edits. Offline WASM packaging, the Node audio suite, and Chromium smoke passed. git diff --check passed.
Scope: src/presentation/live/descriptors.rs, src/presentation/live/descriptors/tests.rs, src/presentation/live/modal.rs, src/presentation/live/projection.rs, src/world/map.rs, src/world/map/boundary_tests.rs, src/world/map/construction.rs, src/world/map/effects.rs, src/world/scheduler/results.rs
No extracted or ROM data were added.
