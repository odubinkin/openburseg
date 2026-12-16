---
id: "202612160441-WPMJQG"
title: "Decouple display cadence from host frame stalls"
result_summary: "carry bounded tick backlog across host frames"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on:
  - "202612160441-804MC9"
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T05:13:54.435Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T05:18:45.429Z"
  updated_by: "CODER"
  note: "All 808 release workspace tests including ignored cases passed. Fixed 20 ms ticks keep bounded backlog with a five-tick presentation budget. Synthetic tests cover fractional input time and recovery after a stall. The WASM release, Node audio tests and full Chromium smoke passed. git diff --check passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T05:18:46.167Z"
  updated_by: "EVALUATOR"
  note: "carry bounded tick backlog across host frames"
  evaluated_sha: "088d1808d71c5d4a01c5d5000ecd66be609e2c8b"
  blueprint_digest: "d90a823d7049353f0a28725655e6e6ab7fb8bda0017c6bbc559ee0693a25edcf"
  evidence_refs:
    - ".agentplane/tasks/202612160441-WPMJQG/README.md"
    - ".agentplane/tasks/202612160441-WPMJQG/quality/20261216-051846167-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160441-WPMJQG/quality/20261216-051846167-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160441-WPMJQG/quality/20261216-051846167-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160441-WPMJQG/blueprint/resolved-snapshot.json"
    - "src/bin/frame_clock/mod.rs"
    - "088d1808d71c5d4a01c5d5000ecd66be609e2c8b"
  findings:
    - "All 808 release workspace tests including ignored cases passed. Fixed 20 ms ticks keep bounded backlog with a five-tick presentation budget. Synthetic tests cover fractional input time and recovery after a stall. The WASM release, Node audio tests and full Chromium smoke passed. git diff --check passed."
commit:
  hash: "088d1808d71c5d4a01c5d5000ecd66be609e2c8b"
  message: "🧩 WPMJQG code: carry bounded tick backlog across host frames"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: All 808 release workspace tests including ignored cases passed. Fixed 20 ms ticks keep bounded backlog with a five-tick presentation budget. Synthetic tests cover fractional input time and recovery after a stall. The WASM release, Node audio tests and full Chromium smoke passed. git diff --check passed."
events:
  -
    type: "status"
    at: "2026-12-16T05:13:55.200Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T05:18:45.429Z"
    author: "CODER"
    state: "ok"
    note: "All 808 release workspace tests including ignored cases passed. Fixed 20 ms ticks keep bounded backlog with a five-tick presentation budget. Synthetic tests cover fractional input time and recovery after a stall. The WASM release, Node audio tests and full Chromium smoke passed. git diff --check passed."
  -
    type: "status"
    at: "2026-12-16T05:18:49.243Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: All 808 release workspace tests including ignored cases passed. Fixed 20 ms ticks keep bounded backlog with a five-tick presentation budget. Synthetic tests cover fractional input time and recovery after a stall. The WASM release, Node audio tests and full Chromium smoke passed. git diff --check passed."
doc_version: 3
doc_updated_at: "2026-12-16T05:18:49.243Z"
doc_updated_by: "CODER"
description: "Preserve the deterministic simulation step and handle bounded catch-up without dropping effects or edge input."
sections:
  Summary: "Preserve the deterministic simulation step and handle bounded catch-up without dropping effects or edge input."
  Scope: "src/bin/frame_clock and src/bin/host. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Preserve the deterministic simulation step and handle bounded catch-up without dropping effects or edge input."
  Verify Steps: |-
    1. Run cargo test --offline --locked -p openburseg --features graphical --bin openburseg. Verify the behavior in Summary using synthetic cases where available.
    2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
    3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
    4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.
  Verification: |-
    Pending implementation.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T05:18:45.429Z — VERIFY — ok

    By: CODER

    Note: All 808 release workspace tests including ignored cases passed. Fixed 20 ms ticks keep bounded backlog with a five-tick presentation budget. Synthetic tests cover fractional input time and recovery after a stall. The WASM release, Node audio tests and full Chromium smoke passed. git diff --check passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:18:45.142Z, excerpt_hash=sha256:62f52a7a715c578560727381d92cdb3cc65e4cecb7a44800345772f80f221f14

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-WPMJQG/blueprint/resolved-snapshot.json
    - old_digest: d90a823d7049353f0a28725655e6e6ab7fb8bda0017c6bbc559ee0693a25edcf
    - current_digest: d90a823d7049353f0a28725655e6e6ab7fb8bda0017c6bbc559ee0693a25edcf
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160441-WPMJQG

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160441-WPMJQG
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
    Evidence: All 808 release workspace tests including ignored cases passed. Fixed 20 ms ticks keep bounded backlog with a five-tick presentation budget. Synthetic tests cover fractional input time and recovery after a stall. The WASM release, Node audio tests and full Chromium smoke passed. git diff --check passed.
    Scope: src/bin/frame_clock/mod.rs
    No extracted or ROM data were added.
id_source: "generated"
---
## Summary

Preserve the deterministic simulation step and handle bounded catch-up without dropping effects or edge input.

## Scope

src/bin/frame_clock and src/bin/host. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Preserve the deterministic simulation step and handle bounded catch-up without dropping effects or edge input.

## Verify Steps

1. Run cargo test --offline --locked -p openburseg --features graphical --bin openburseg. Verify the behavior in Summary using synthetic cases where available.
2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.

## Verification

Pending implementation.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T05:18:45.429Z — VERIFY — ok

By: CODER

Note: All 808 release workspace tests including ignored cases passed. Fixed 20 ms ticks keep bounded backlog with a five-tick presentation budget. Synthetic tests cover fractional input time and recovery after a stall. The WASM release, Node audio tests and full Chromium smoke passed. git diff --check passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:18:45.142Z, excerpt_hash=sha256:62f52a7a715c578560727381d92cdb3cc65e4cecb7a44800345772f80f221f14

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-WPMJQG/blueprint/resolved-snapshot.json
- old_digest: d90a823d7049353f0a28725655e6e6ab7fb8bda0017c6bbc559ee0693a25edcf
- current_digest: d90a823d7049353f0a28725655e6e6ab7fb8bda0017c6bbc559ee0693a25edcf
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160441-WPMJQG

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160441-WPMJQG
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
Evidence: All 808 release workspace tests including ignored cases passed. Fixed 20 ms ticks keep bounded backlog with a five-tick presentation budget. Synthetic tests cover fractional input time and recovery after a stall. The WASM release, Node audio tests and full Chromium smoke passed. git diff --check passed.
Scope: src/bin/frame_clock/mod.rs
No extracted or ROM data were added.
