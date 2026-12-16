---
id: "202612160441-804MC9"
title: "Make gameplay panel transitions explicit"
result_summary: "make production panel phases explicit"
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
  updated_at: "2026-12-16T05:07:50.218Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T05:12:37.095Z"
  updated_by: "CODER"
  note: "The full release workspace passed all 807 tests after correcting a test file line budget. Panel openings, returns, selection, fault recovery and frozen simulation checks ran with local assets. The WASM release, Chromium gameplay/audio smoke and Node audio tests passed. The source checker and git diff --check passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T05:12:37.833Z"
  updated_by: "EVALUATOR"
  note: "make production panel phases explicit"
  evaluated_sha: "3634c1af0ee075b5007586c361e8c9c777a14f51"
  blueprint_digest: "f9825d269ae509c69d5dd2dcc9875a4e073a1f070f31253bbb37875952f1fea5"
  evidence_refs:
    - ".agentplane/tasks/202612160441-804MC9/README.md"
    - ".agentplane/tasks/202612160441-804MC9/quality/20261216-051237833-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160441-804MC9/quality/20261216-051237833-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160441-804MC9/quality/20261216-051237833-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160441-804MC9/blueprint/resolved-snapshot.json"
    - "src/bin/host/entry.rs"
    - "3634c1af0ee075b5007586c361e8c9c777a14f51"
  findings:
    - "The full release workspace passed all 807 tests after correcting a test file line budget. Panel openings, returns, selection, fault recovery and frozen simulation checks ran with local assets. The WASM release, Chromium gameplay/audio smoke and Node audio tests passed. The source checker and git diff --check passed."
commit:
  hash: "3634c1af0ee075b5007586c361e8c9c777a14f51"
  message: "🧩 804MC9 code: make production panel phases explicit"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: The full release workspace passed all 807 tests after correcting a test file line budget. Panel openings, returns, selection, fault recovery and frozen simulation checks ran with local assets. The WASM release, Chromium gameplay/audio smoke and Node audio tests passed. The source checker and git diff --check passed."
events:
  -
    type: "status"
    at: "2026-12-16T05:07:51.492Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T05:12:37.095Z"
    author: "CODER"
    state: "ok"
    note: "The full release workspace passed all 807 tests after correcting a test file line budget. Panel openings, returns, selection, fault recovery and frozen simulation checks ran with local assets. The WASM release, Chromium gameplay/audio smoke and Node audio tests passed. The source checker and git diff --check passed."
  -
    type: "status"
    at: "2026-12-16T05:12:40.888Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: The full release workspace passed all 807 tests after correcting a test file line budget. Panel openings, returns, selection, fault recovery and frozen simulation checks ran with local assets. The WASM release, Chromium gameplay/audio smoke and Node audio tests passed. The source checker and git diff --check passed."
doc_version: 3
doc_updated_at: "2026-12-16T05:12:40.889Z"
doc_updated_by: "CODER"
description: "Centralize modal classification and transitions while preserving input consumption, panel actions and error recovery."
sections:
  Summary: "Centralize modal classification and transitions while preserving input consumption, panel actions and error recovery."
  Scope: "src/bin/host and world control APIs. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Centralize modal classification and transitions while preserving input consumption, panel actions and error recovery."
  Verify Steps: |-
    1. Run cargo test --offline --locked -p openburseg --features graphical --bin openburseg. Verify the behavior in Summary using synthetic cases where available.
    2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
    3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
    4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.
  Verification: |-
    Pending implementation.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T05:12:37.095Z — VERIFY — ok

    By: CODER

    Note: The full release workspace passed all 807 tests after correcting a test file line budget. Panel openings, returns, selection, fault recovery and frozen simulation checks ran with local assets. The WASM release, Chromium gameplay/audio smoke and Node audio tests passed. The source checker and git diff --check passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:12:36.818Z, excerpt_hash=sha256:62f52a7a715c578560727381d92cdb3cc65e4cecb7a44800345772f80f221f14

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-804MC9/blueprint/resolved-snapshot.json
    - old_digest: f9825d269ae509c69d5dd2dcc9875a4e073a1f070f31253bbb37875952f1fea5
    - current_digest: f9825d269ae509c69d5dd2dcc9875a4e073a1f070f31253bbb37875952f1fea5
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160441-804MC9

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160441-804MC9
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
    Evidence: The full release workspace passed all 807 tests after correcting a test file line budget. Panel openings, returns, selection, fault recovery and frozen simulation checks ran with local assets. The WASM release, Chromium gameplay/audio smoke and Node audio tests passed. The source checker and git diff --check passed.
    Scope: src/bin/host/entry.rs, src/bin/host/gameplay.rs, src/bin/host/mod.rs, src/bin/host/panel_transition.rs, src/bin/host/tests/frame_recovery.rs, src/bin/host/tests/panel_returns.rs
    No extracted or ROM data were added.
id_source: "generated"
---
## Summary

Centralize modal classification and transitions while preserving input consumption, panel actions and error recovery.

## Scope

src/bin/host and world control APIs. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Centralize modal classification and transitions while preserving input consumption, panel actions and error recovery.

## Verify Steps

1. Run cargo test --offline --locked -p openburseg --features graphical --bin openburseg. Verify the behavior in Summary using synthetic cases where available.
2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.

## Verification

Pending implementation.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T05:12:37.095Z — VERIFY — ok

By: CODER

Note: The full release workspace passed all 807 tests after correcting a test file line budget. Panel openings, returns, selection, fault recovery and frozen simulation checks ran with local assets. The WASM release, Chromium gameplay/audio smoke and Node audio tests passed. The source checker and git diff --check passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:12:36.818Z, excerpt_hash=sha256:62f52a7a715c578560727381d92cdb3cc65e4cecb7a44800345772f80f221f14

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-804MC9/blueprint/resolved-snapshot.json
- old_digest: f9825d269ae509c69d5dd2dcc9875a4e073a1f070f31253bbb37875952f1fea5
- current_digest: f9825d269ae509c69d5dd2dcc9875a4e073a1f070f31253bbb37875952f1fea5
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160441-804MC9

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160441-804MC9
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
Evidence: The full release workspace passed all 807 tests after correcting a test file line budget. Panel openings, returns, selection, fault recovery and frozen simulation checks ran with local assets. The WASM release, Chromium gameplay/audio smoke and Node audio tests passed. The source checker and git diff --check passed.
Scope: src/bin/host/entry.rs, src/bin/host/gameplay.rs, src/bin/host/mod.rs, src/bin/host/panel_transition.rs, src/bin/host/tests/frame_recovery.rs, src/bin/host/tests/panel_returns.rs
No extracted or ROM data were added.
