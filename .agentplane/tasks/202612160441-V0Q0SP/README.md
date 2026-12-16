---
id: "202612160441-V0Q0SP"
title: "Buffer browser audio off the rendering thread"
result_summary: "Buffer browser audio with an AudioWorklet."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on:
  - "202612160441-5RRVMF"
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T04:55:05.801Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T05:05:37.667Z"
  updated_by: "CODER"
  note: "cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored passed 806 tests. WASM check, bundled release, three Node audio tests and the real Chromium worklet smoke passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T05:05:40.414Z"
  updated_by: "EVALUATOR"
  note: "Worklet streams preserve ordered samples and bank changes."
  evaluated_sha: "a4b5383b8bd48e9e62cf083d1c49662b167b1aac"
  blueprint_digest: "cadcdba328d6ae149d01448a51689078f5f7a8600e1bf062d4f44dab8e016ec1"
  evidence_refs:
    - ".agentplane/tasks/202612160441-V0Q0SP/README.md"
    - ".agentplane/tasks/202612160441-V0Q0SP/quality/20261216-050540414-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160441-V0Q0SP/quality/20261216-050540414-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160441-V0Q0SP/quality/20261216-050540414-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160441-V0Q0SP/blueprint/resolved-snapshot.json"
    - "web/audio-worklet.js"
    - "a4b5383b8bd48e9e62cf083d1c49662b167b1aac"
  findings:
    - "The native full suite passed and Chromium used a worklet for every bank with audible FM and PCM."
commit:
  hash: "a4b5383b8bd48e9e62cf083d1c49662b167b1aac"
  message: "🧩 V0Q0SP task: record full test verification"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: Full native tests, WASM check, Node audio tests and Chromium worklet playback pass."
events:
  -
    type: "status"
    at: "2026-12-16T04:55:06.432Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T05:05:37.667Z"
    author: "CODER"
    state: "ok"
    note: "cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored passed 806 tests. WASM check, bundled release, three Node audio tests and the real Chromium worklet smoke passed."
  -
    type: "status"
    at: "2026-12-16T05:05:43.212Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Full native tests, WASM check, Node audio tests and Chromium worklet playback pass."
doc_version: 3
doc_updated_at: "2026-12-16T05:05:43.213Z"
doc_updated_by: "CODER"
description: "Feed variable output blocks to a worklet, maintain bounded buffering, reset safety, and all sound cues."
sections:
  Summary: "Feed variable output blocks to a worklet, maintain bounded buffering, reset safety, and all sound cues."
  Scope: "web, web audio bridge and web test/build tools. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Feed variable output blocks to a worklet, maintain bounded buffering, reset safety, and all sound cues."
  Verify Steps: |-
    1. Run node --test web/audio.test.cjs; cargo check --offline --locked --target wasm32-unknown-unknown --features graphical. Verify the behavior in Summary using synthetic cases where available.
    2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
    3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
    4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.
  Verification: |-
    Pending implementation.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T05:05:37.667Z — VERIFY — ok

    By: CODER

    Note: cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored passed 806 tests. WASM check, bundled release, three Node audio tests and the real Chromium worklet smoke passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:05:37.396Z, excerpt_hash=sha256:2b9c9a184283c93c5859fae678b1f8811d2ebdd40ad0d3d1e973266ebf2e8aed

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-V0Q0SP/blueprint/resolved-snapshot.json
    - old_digest: cadcdba328d6ae149d01448a51689078f5f7a8600e1bf062d4f44dab8e016ec1
    - current_digest: cadcdba328d6ae149d01448a51689078f5f7a8600e1bf062d4f44dab8e016ec1
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160441-V0Q0SP

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160441-V0Q0SP
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the implementation commit for this task and rerun the affected verification."
  Findings: "All 806 native tests passed after fixing the prior framebuffer fault test in G1C4D4. The WASM check, release packaging, three synthetic Node tests and real Chromium smoke passed. Each browser bank uses the worklet and both FM and PCM previews are audible."
id_source: "generated"
---
## Summary

Feed variable output blocks to a worklet, maintain bounded buffering, reset safety, and all sound cues.

## Scope

web, web audio bridge and web test/build tools. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Feed variable output blocks to a worklet, maintain bounded buffering, reset safety, and all sound cues.

## Verify Steps

1. Run node --test web/audio.test.cjs; cargo check --offline --locked --target wasm32-unknown-unknown --features graphical. Verify the behavior in Summary using synthetic cases where available.
2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.

## Verification

Pending implementation.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T05:05:37.667Z — VERIFY — ok

By: CODER

Note: cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored passed 806 tests. WASM check, bundled release, three Node audio tests and the real Chromium worklet smoke passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:05:37.396Z, excerpt_hash=sha256:2b9c9a184283c93c5859fae678b1f8811d2ebdd40ad0d3d1e973266ebf2e8aed

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-V0Q0SP/blueprint/resolved-snapshot.json
- old_digest: cadcdba328d6ae149d01448a51689078f5f7a8600e1bf062d4f44dab8e016ec1
- current_digest: cadcdba328d6ae149d01448a51689078f5f7a8600e1bf062d4f44dab8e016ec1
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160441-V0Q0SP

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160441-V0Q0SP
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

All 806 native tests passed after fixing the prior framebuffer fault test in G1C4D4. The WASM check, release packaging, three synthetic Node tests and real Chromium smoke passed. Each browser bank uses the worklet and both FM and PCM previews are audible.
