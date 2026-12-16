---
id: "202612160329-T2QV5W"
title: "Hide the white arrow behind the stock square cursor"
result_summary: "Suppress the white arrow for the stock square cursor"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "cargo build --offline --locked -p openburseg --features graphical --bin openburseg"
  - "cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown"
  - "cargo run --offline --locked -p openburseg-source-check"
  - "cargo test --offline --locked -p openburseg --features graphical --bin openburseg -- --include-ignored"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T03:30:06.562Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T03:32:51.132Z"
  updated_by: "CODER"
  note: "Suppress the white arrow for the stock square cursor"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T03:32:48.121Z"
  updated_by: "EVALUATOR"
  note: "Published cursor tiles now control whether a white arrow is drawn."
  evaluated_sha: "83ed3bf128728d1a357d0f3d1a1c45a29728a8d2"
  blueprint_digest: "07c1fe620062aecb6dc3244323c3e9af21f6e79132491ab4c14ec9b9ece3789b"
  evidence_refs:
    - ".agentplane/tasks/202612160329-T2QV5W/README.md"
    - ".agentplane/tasks/202612160329-T2QV5W/quality/20261216-033248121-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160329-T2QV5W/quality/20261216-033248121-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160329-T2QV5W/quality/20261216-033248121-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160329-T2QV5W/blueprint/resolved-snapshot.json"
    - "83ed3bf128728d1a357d0f3d1a1c45a29728a8d2"
    - "78 graphical host tests passed"
    - "Native build and WebAssembly check passed"
  findings:
    - "The stock-square test reproduced the overlap before the fix and passed afterwards. The full graphical suite verifies fallback on transparent tiles, targeting, construction, and retained scrolling."
commit:
  hash: "83ed3bf128728d1a357d0f3d1a1c45a29728a8d2"
  message: "🧩 T2QV5W code: suppress the white arrow for the stock square cursor"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: the stock square reproducer passed after the fix, and all 78 graphical host tests passed."
events:
  -
    type: "status"
    at: "2026-12-16T03:30:10.729Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T03:32:29.796Z"
    author: "CODER"
    state: "ok"
    note: "The reported overlap was reproduced and the new case passes after checking published cursor tiles for visible artwork. All 78 graphical tests passed."
  -
    type: "verify"
    at: "2026-12-16T03:32:51.132Z"
    author: "CODER"
    state: "ok"
    note: "Suppress the white arrow for the stock square cursor"
  -
    type: "status"
    at: "2026-12-16T03:32:51.230Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: the stock square reproducer passed after the fix, and all 78 graphical host tests passed."
doc_version: 3
doc_updated_at: "2026-12-16T03:32:51.230Z"
doc_updated_by: "CODER"
description: "Follow up on the approved single-pointer behavior. Identify every rendered battlefield cursor by its published artwork, including the stock square, and keep the white fallback for frames without cursor artwork."
sections:
  Summary: |-
    Hide the white arrow behind the stock square cursor

    Follow up on the approved single-pointer behavior. Identify every rendered battlefield cursor by its published artwork, including the stock square, and keep the white fallback for frames without cursor artwork.
  Scope: |-
    - In scope: Follow up on the approved single-pointer behavior. Identify every rendered battlefield cursor by its published artwork, including the stock square, and keep the white fallback for frames without cursor artwork.
    - Out of scope: unrelated refactors not required for "Hide the white arrow behind the stock square cursor".
  Plan: |-
    1. Inspect the same published cursor tile data used by the raster so the white fallback yields to the stock square and other visible cursors.
    2. Exercise the stock square and a genuinely transparent cursor in host tests, alongside targeting, construction, and boundary behavior.
    3. Run the approved local build and verification checks and record their results.
  Verify Steps: |-
    1. Run `cargo test --offline --locked -p openburseg --features graphical --bin openburseg -- --include-ignored`. Verify that a stock square suppresses the white arrow, transparent artwork allows it, and targeting, construction, window exit, and retained edge scrolling retain their approved behavior.
    2. Run `cargo build --offline --locked -p openburseg --features graphical --bin openburseg` and `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown`.
    3. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check`.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T03:32:29.796Z — VERIFY — ok

    By: CODER

    Note: The reported overlap was reproduced and the new case passes after checking published cursor tiles for visible artwork. All 78 graphical tests passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T03:30:10.729Z, excerpt_hash=sha256:5bbc36ef53e83df6d311c68f7d8fda449cd72cd83e32716df2682a7b1dfb93e2

    Details:

    - Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg the_stock_square_cursor_replaces_the_white_arrow -- --include-ignored
      Result: fail before fix
      Evidence: The stock square frame also emitted a white arrow at (420, 330).
      Scope: Reproduced the reported overlap.
    - Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg -- --include-ignored
      Result: pass
      Evidence: 78 passed, including the new stock-square regression, transparent art fallback, targeting, construction, and edge scrolling.
      Scope: Graphical host and pointer rendering rules.
    - Command: cargo build --offline --locked -p openburseg --features graphical --bin openburseg
      Result: pass
      Evidence: The macOS executable compiled and linked. The running game showed the white arrow in the production panel.
      Scope: Native build and neutral panel pointer.
    - Command: cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
      Result: pass
      Evidence: WebAssembly graphical host compiled.
      Scope: Browser renderer.
    - Command: cargo run --offline --locked -p openburseg-source-check
      Result: pass
      Evidence: Checked 403 project paths and 228 production Rust files.
      Scope: Source structure and documentation.
    - Command: git diff --check
      Result: pass
      Evidence: No whitespace diagnostics.
      Scope: Task patch.

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160329-T2QV5W/blueprint/resolved-snapshot.json
    - old_digest: 07c1fe620062aecb6dc3244323c3e9af21f6e79132491ab4c14ec9b9ece3789b
    - current_digest: 07c1fe620062aecb6dc3244323c3e9af21f6e79132491ab4c14ec9b9ece3789b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160329-T2QV5W

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160329-T2QV5W
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-16T03:32:51.132Z — VERIFY — ok

    By: CODER

    Note: Suppress the white arrow for the stock square cursor
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T03:32:29.881Z, excerpt_hash=sha256:5bbc36ef53e83df6d311c68f7d8fda449cd72cd83e32716df2682a7b1dfb93e2

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160329-T2QV5W/blueprint/resolved-snapshot.json
    - old_digest: 07c1fe620062aecb6dc3244323c3e9af21f6e79132491ab4c14ec9b9ece3789b
    - current_digest: 07c1fe620062aecb6dc3244323c3e9af21f6e79132491ab4c14ec9b9ece3789b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160329-T2QV5W

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612160329-T2QV5W --result verified-202612160329-T2QV5W --commit feafa939f7228e8ed60f4c2d6937c628acfa9201
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: ""
id_source: "generated"
---
## Summary

Hide the white arrow behind the stock square cursor

Follow up on the approved single-pointer behavior. Identify every rendered battlefield cursor by its published artwork, including the stock square, and keep the white fallback for frames without cursor artwork.

## Scope

- In scope: Follow up on the approved single-pointer behavior. Identify every rendered battlefield cursor by its published artwork, including the stock square, and keep the white fallback for frames without cursor artwork.
- Out of scope: unrelated refactors not required for "Hide the white arrow behind the stock square cursor".

## Plan

1. Inspect the same published cursor tile data used by the raster so the white fallback yields to the stock square and other visible cursors.
2. Exercise the stock square and a genuinely transparent cursor in host tests, alongside targeting, construction, and boundary behavior.
3. Run the approved local build and verification checks and record their results.

## Verify Steps

1. Run `cargo test --offline --locked -p openburseg --features graphical --bin openburseg -- --include-ignored`. Verify that a stock square suppresses the white arrow, transparent artwork allows it, and targeting, construction, window exit, and retained edge scrolling retain their approved behavior.
2. Run `cargo build --offline --locked -p openburseg --features graphical --bin openburseg` and `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown`.
3. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check`.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T03:32:29.796Z — VERIFY — ok

By: CODER

Note: The reported overlap was reproduced and the new case passes after checking published cursor tiles for visible artwork. All 78 graphical tests passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T03:30:10.729Z, excerpt_hash=sha256:5bbc36ef53e83df6d311c68f7d8fda449cd72cd83e32716df2682a7b1dfb93e2

Details:

- Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg the_stock_square_cursor_replaces_the_white_arrow -- --include-ignored
  Result: fail before fix
  Evidence: The stock square frame also emitted a white arrow at (420, 330).
  Scope: Reproduced the reported overlap.
- Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg -- --include-ignored
  Result: pass
  Evidence: 78 passed, including the new stock-square regression, transparent art fallback, targeting, construction, and edge scrolling.
  Scope: Graphical host and pointer rendering rules.
- Command: cargo build --offline --locked -p openburseg --features graphical --bin openburseg
  Result: pass
  Evidence: The macOS executable compiled and linked. The running game showed the white arrow in the production panel.
  Scope: Native build and neutral panel pointer.
- Command: cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
  Result: pass
  Evidence: WebAssembly graphical host compiled.
  Scope: Browser renderer.
- Command: cargo run --offline --locked -p openburseg-source-check
  Result: pass
  Evidence: Checked 403 project paths and 228 production Rust files.
  Scope: Source structure and documentation.
- Command: git diff --check
  Result: pass
  Evidence: No whitespace diagnostics.
  Scope: Task patch.

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160329-T2QV5W/blueprint/resolved-snapshot.json
- old_digest: 07c1fe620062aecb6dc3244323c3e9af21f6e79132491ab4c14ec9b9ece3789b
- current_digest: 07c1fe620062aecb6dc3244323c3e9af21f6e79132491ab4c14ec9b9ece3789b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160329-T2QV5W

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160329-T2QV5W
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-16T03:32:51.132Z — VERIFY — ok

By: CODER

Note: Suppress the white arrow for the stock square cursor
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T03:32:29.881Z, excerpt_hash=sha256:5bbc36ef53e83df6d311c68f7d8fda449cd72cd83e32716df2682a7b1dfb93e2

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160329-T2QV5W/blueprint/resolved-snapshot.json
- old_digest: 07c1fe620062aecb6dc3244323c3e9af21f6e79132491ab4c14ec9b9ece3789b
- current_digest: 07c1fe620062aecb6dc3244323c3e9af21f6e79132491ab4c14ec9b9ece3789b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160329-T2QV5W

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612160329-T2QV5W --result verified-202612160329-T2QV5W --commit feafa939f7228e8ed60f4c2d6937c628acfa9201
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
