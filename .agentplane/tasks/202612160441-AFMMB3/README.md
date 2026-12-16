---
id: "202612160441-AFMMB3"
title: "Decouple host resolution from the mission viewport"
result_summary: "fit host windows with a shared pointer transform"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on:
  - "202612160441-7BN7BV"
  - "202612160441-804MC9"
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T05:17:04.015Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T05:22:04.883Z"
  updated_by: "CODER"
  note: "The full release workspace passed 809 tests including ignored cases. A synthetic viewport test covers fractional fit, pixel boundaries, letterboxing and tiny windows. WASM packaging and Node audio tests passed. Chromium timed out while observing one preview on the first contended run and passed on retry with the same build. git diff --check passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T05:22:05.633Z"
  updated_by: "EVALUATOR"
  note: "fit host windows with a shared pointer transform"
  evaluated_sha: "f7e8a7844ad5267361e01a988120a7492bfe753d"
  blueprint_digest: "36dfbeb8299ea5333f63343f114cd5f75af43cb3c19fa33ad200e3d2025de5f0"
  evidence_refs:
    - ".agentplane/tasks/202612160441-AFMMB3/README.md"
    - ".agentplane/tasks/202612160441-AFMMB3/quality/20261216-052205633-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160441-AFMMB3/quality/20261216-052205633-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160441-AFMMB3/quality/20261216-052205633-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160441-AFMMB3/blueprint/resolved-snapshot.json"
    - "src/bin/host/mod.rs"
    - "f7e8a7844ad5267361e01a988120a7492bfe753d"
  findings:
    - "The full release workspace passed 809 tests including ignored cases. A synthetic viewport test covers fractional fit, pixel boundaries, letterboxing and tiny windows. WASM packaging and Node audio tests passed. Chromium timed out while observing one preview on the first contended run and passed on retry with the same build. git diff --check passed."
commit:
  hash: "f7e8a7844ad5267361e01a988120a7492bfe753d"
  message: "🧩 AFMMB3 code: fit host windows with a shared pointer transform"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: The full release workspace passed 809 tests including ignored cases. A synthetic viewport test covers fractional fit, pixel boundaries, letterboxing and tiny windows. WASM packaging and Node audio tests passed. Chromium timed out while observing one preview on the first contended run and passed on retry with the same build. git diff --check passed."
events:
  -
    type: "status"
    at: "2026-12-16T05:17:07.559Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T05:22:04.883Z"
    author: "CODER"
    state: "ok"
    note: "The full release workspace passed 809 tests including ignored cases. A synthetic viewport test covers fractional fit, pixel boundaries, letterboxing and tiny windows. WASM packaging and Node audio tests passed. Chromium timed out while observing one preview on the first contended run and passed on retry with the same build. git diff --check passed."
  -
    type: "status"
    at: "2026-12-16T05:22:08.680Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: The full release workspace passed 809 tests including ignored cases. A synthetic viewport test covers fractional fit, pixel boundaries, letterboxing and tiny windows. WASM packaging and Node audio tests passed. Chromium timed out while observing one preview on the first contended run and passed on retry with the same build. git diff --check passed."
doc_version: 3
doc_updated_at: "2026-12-16T05:22:08.681Z"
doc_updated_by: "CODER"
description: "Use host dimensions for scaling and pointer normalization while preserving script visibility and input geometry."
sections:
  Summary: "Use host dimensions for scaling and pointer normalization while preserving script visibility and input geometry."
  Scope: "src/bin/host and canvas projection tests. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Use host dimensions for scaling and pointer normalization while preserving script visibility and input geometry."
  Verify Steps: |-
    1. Run cargo test --offline --locked -p openburseg --features graphical --bin openburseg. Verify the behavior in Summary using synthetic cases where available.
    2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
    3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
    4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.
  Verification: |-
    Pending implementation.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T05:22:04.883Z — VERIFY — ok

    By: CODER

    Note: The full release workspace passed 809 tests including ignored cases. A synthetic viewport test covers fractional fit, pixel boundaries, letterboxing and tiny windows. WASM packaging and Node audio tests passed. Chromium timed out while observing one preview on the first contended run and passed on retry with the same build. git diff --check passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:22:04.618Z, excerpt_hash=sha256:62f52a7a715c578560727381d92cdb3cc65e4cecb7a44800345772f80f221f14

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-AFMMB3/blueprint/resolved-snapshot.json
    - old_digest: 36dfbeb8299ea5333f63343f114cd5f75af43cb3c19fa33ad200e3d2025de5f0
    - current_digest: 36dfbeb8299ea5333f63343f114cd5f75af43cb3c19fa33ad200e3d2025de5f0
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160441-AFMMB3

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160441-AFMMB3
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
    Evidence: The full release workspace passed 809 tests including ignored cases. A synthetic viewport test covers fractional fit, pixel boundaries, letterboxing and tiny windows. WASM packaging and Node audio tests passed. Chromium timed out while observing one preview on the first contended run and passed on retry with the same build. git diff --check passed.
    Scope: src/bin/host/mod.rs, src/bin/host/tests/pointer.rs, src/bin/play.rs, src/bin/startup_host/mod.rs
    No extracted or ROM data were added.
id_source: "generated"
---
## Summary

Use host dimensions for scaling and pointer normalization while preserving script visibility and input geometry.

## Scope

src/bin/host and canvas projection tests. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Use host dimensions for scaling and pointer normalization while preserving script visibility and input geometry.

## Verify Steps

1. Run cargo test --offline --locked -p openburseg --features graphical --bin openburseg. Verify the behavior in Summary using synthetic cases where available.
2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.

## Verification

Pending implementation.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T05:22:04.883Z — VERIFY — ok

By: CODER

Note: The full release workspace passed 809 tests including ignored cases. A synthetic viewport test covers fractional fit, pixel boundaries, letterboxing and tiny windows. WASM packaging and Node audio tests passed. Chromium timed out while observing one preview on the first contended run and passed on retry with the same build. git diff --check passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:22:04.618Z, excerpt_hash=sha256:62f52a7a715c578560727381d92cdb3cc65e4cecb7a44800345772f80f221f14

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-AFMMB3/blueprint/resolved-snapshot.json
- old_digest: 36dfbeb8299ea5333f63343f114cd5f75af43cb3c19fa33ad200e3d2025de5f0
- current_digest: 36dfbeb8299ea5333f63343f114cd5f75af43cb3c19fa33ad200e3d2025de5f0
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160441-AFMMB3

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160441-AFMMB3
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
Evidence: The full release workspace passed 809 tests including ignored cases. A synthetic viewport test covers fractional fit, pixel boundaries, letterboxing and tiny windows. WASM packaging and Node audio tests passed. Chromium timed out while observing one preview on the first contended run and passed on retry with the same build. git diff --check passed.
Scope: src/bin/host/mod.rs, src/bin/host/tests/pointer.rs, src/bin/play.rs, src/bin/startup_host/mod.rs
No extracted or ROM data were added.
