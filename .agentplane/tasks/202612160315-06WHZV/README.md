---
id: "202612160315-06WHZV"
title: "Draw the white pointer inside the game window"
result_summary: "Draw the neutral white arrow inside the game window"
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
  updated_at: "2026-12-16T03:16:01.990Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T03:21:58.562Z"
  updated_by: "CODER"
  note: "Draw the neutral white arrow inside the game window"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T03:21:51.102Z"
  updated_by: "EVALUATOR"
  note: "The game draws one pointer over its window and restores the ordinary system cursor outside."
  evaluated_sha: "074d7f70ded66dc6eb975c459fa0c31afea84d94"
  blueprint_digest: "60d07f017441543959179dd1431cd6a0028a4808e16aab12a85d4ab26a738d65"
  evidence_refs:
    - ".agentplane/tasks/202612160315-06WHZV/README.md"
    - ".agentplane/tasks/202612160315-06WHZV/quality/20261216-032151102-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160315-06WHZV/quality/20261216-032151102-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160315-06WHZV/quality/20261216-032151102-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160315-06WHZV/blueprint/resolved-snapshot.json"
    - "074d7f70ded66dc6eb975c459fa0c31afea84d94"
    - "77 graphical host tests passed with local assets"
    - "Native build and WebAssembly host check passed"
  findings:
    - "All graphical tests passed. They cover neutral, targeting, and construction pointer visibility, retained edge scrolling, and reentry. The native white arrow was observed in the battlefield and production window."
commit:
  hash: "074d7f70ded66dc6eb975c459fa0c31afea84d94"
  message: "🧩 06WHZV code: draw the white pointer inside the game window"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: 77 graphical host tests passed, and the neutral white arrow was visible in the running macOS game."
events:
  -
    type: "status"
    at: "2026-12-16T03:16:06.251Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T03:21:33.823Z"
    author: "CODER"
    state: "ok"
    note: "All 77 graphical tests passed, both build targets compiled, and the neutral white arrow was visible in the running macOS game."
  -
    type: "verify"
    at: "2026-12-16T03:21:58.562Z"
    author: "CODER"
    state: "ok"
    note: "Draw the neutral white arrow inside the game window"
  -
    type: "status"
    at: "2026-12-16T03:21:58.658Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: 77 graphical host tests passed, and the neutral white arrow was visible in the running macOS game."
doc_version: 3
doc_updated_at: "2026-12-16T03:21:58.658Z"
doc_updated_by: "CODER"
description: "Hide the system pointer over the entire game window. Draw a white game arrow in neutral modes, yield to published targeting and construction artwork, and preserve retained mouse input and scrolling outside the window."
sections:
  Summary: |-
    Draw the white pointer inside the game window

    Hide the system pointer over the entire game window. Draw a white game arrow in neutral modes, yield to published targeting and construction artwork, and preserve retained mouse input and scrolling outside the window.
  Scope: |-
    - In scope: Hide the system pointer over the entire game window. Draw a white game arrow in neutral modes, yield to published targeting and construction artwork, and preserve retained mouse input and scrolling outside the window.
    - Out of scope: unrelated refactors not required for "Draw the white pointer inside the game window".
  Plan: |-
    1. Use the physical window bounds to select the system cursor, and preserve logical picture bounds for input and retained hover.
    2. Draw the neutral white arrow after the game picture only when the presented frame has no battlefield cursor.
    3. Check the pointer transitions and retained scrolling locally and record the verification evidence.
  Verify Steps: |-
    1. Run `cargo test --offline --locked -p openburseg --features graphical --bin openburseg -- --include-ignored`. The pointer tests must distinguish the unclipped window from the letterboxed game picture and cover the neutral arrow, targeting, construction, window exit, reentry, and retained edge scrolling.
    2. Run `cargo build --offline --locked -p openburseg --features graphical --bin openburseg` to verify the native renderer and `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown` to verify the browser renderer.
    3. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check` to validate the source layout and patch.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T03:21:33.823Z — VERIFY — ok

    By: CODER

    Note: All 77 graphical tests passed, both build targets compiled, and the neutral white arrow was visible in the running macOS game.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T03:16:06.251Z, excerpt_hash=sha256:7f5b23ede43a49b45fb6830d687e8cc335aabecf7d3d7e20772d0b783bf52560

    Details:

    - Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg -- --include-ignored
      Result: pass
      Evidence: All 77 tests passed with local assets.
      Scope: Neutral arrow, targeting, construction, letterbox, window exit, reentry, and retained edge scrolling.
    - Command: cargo build --offline --locked -p openburseg --features graphical --bin openburseg
      Result: pass
      Evidence: The macOS executable compiled and linked. Its white arrow was visible on the battlefield and over the production screen in the local test window.
      Scope: Native cursor overlay and compiled game.
    - Command: cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
      Result: pass
      Evidence: WebAssembly graphical host compiled.
      Scope: Browser renderer.
    - Command: cargo run --offline --locked -p openburseg-source-check
      Result: pass
      Evidence: Checked 398 project paths and 228 production Rust files.
      Scope: Source structure and documentation.
    - Command: git diff --check
      Result: pass
      Evidence: No whitespace diagnostics.
      Scope: Task patch.

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160315-06WHZV/blueprint/resolved-snapshot.json
    - old_digest: 60d07f017441543959179dd1431cd6a0028a4808e16aab12a85d4ab26a738d65
    - current_digest: 60d07f017441543959179dd1431cd6a0028a4808e16aab12a85d4ab26a738d65
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160315-06WHZV

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160315-06WHZV
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-16T03:21:58.562Z — VERIFY — ok

    By: CODER

    Note: Draw the neutral white arrow inside the game window
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T03:21:33.878Z, excerpt_hash=sha256:7f5b23ede43a49b45fb6830d687e8cc335aabecf7d3d7e20772d0b783bf52560

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160315-06WHZV/blueprint/resolved-snapshot.json
    - old_digest: 60d07f017441543959179dd1431cd6a0028a4808e16aab12a85d4ab26a738d65
    - current_digest: 60d07f017441543959179dd1431cd6a0028a4808e16aab12a85d4ab26a738d65
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160315-06WHZV

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612160315-06WHZV --result verified-202612160315-06WHZV --commit 1d49800995eb826345fee466356832816813531a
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

Draw the white pointer inside the game window

Hide the system pointer over the entire game window. Draw a white game arrow in neutral modes, yield to published targeting and construction artwork, and preserve retained mouse input and scrolling outside the window.

## Scope

- In scope: Hide the system pointer over the entire game window. Draw a white game arrow in neutral modes, yield to published targeting and construction artwork, and preserve retained mouse input and scrolling outside the window.
- Out of scope: unrelated refactors not required for "Draw the white pointer inside the game window".

## Plan

1. Use the physical window bounds to select the system cursor, and preserve logical picture bounds for input and retained hover.
2. Draw the neutral white arrow after the game picture only when the presented frame has no battlefield cursor.
3. Check the pointer transitions and retained scrolling locally and record the verification evidence.

## Verify Steps

1. Run `cargo test --offline --locked -p openburseg --features graphical --bin openburseg -- --include-ignored`. The pointer tests must distinguish the unclipped window from the letterboxed game picture and cover the neutral arrow, targeting, construction, window exit, reentry, and retained edge scrolling.
2. Run `cargo build --offline --locked -p openburseg --features graphical --bin openburseg` to verify the native renderer and `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown` to verify the browser renderer.
3. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check` to validate the source layout and patch.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T03:21:33.823Z — VERIFY — ok

By: CODER

Note: All 77 graphical tests passed, both build targets compiled, and the neutral white arrow was visible in the running macOS game.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T03:16:06.251Z, excerpt_hash=sha256:7f5b23ede43a49b45fb6830d687e8cc335aabecf7d3d7e20772d0b783bf52560

Details:

- Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg -- --include-ignored
  Result: pass
  Evidence: All 77 tests passed with local assets.
  Scope: Neutral arrow, targeting, construction, letterbox, window exit, reentry, and retained edge scrolling.
- Command: cargo build --offline --locked -p openburseg --features graphical --bin openburseg
  Result: pass
  Evidence: The macOS executable compiled and linked. Its white arrow was visible on the battlefield and over the production screen in the local test window.
  Scope: Native cursor overlay and compiled game.
- Command: cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
  Result: pass
  Evidence: WebAssembly graphical host compiled.
  Scope: Browser renderer.
- Command: cargo run --offline --locked -p openburseg-source-check
  Result: pass
  Evidence: Checked 398 project paths and 228 production Rust files.
  Scope: Source structure and documentation.
- Command: git diff --check
  Result: pass
  Evidence: No whitespace diagnostics.
  Scope: Task patch.

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160315-06WHZV/blueprint/resolved-snapshot.json
- old_digest: 60d07f017441543959179dd1431cd6a0028a4808e16aab12a85d4ab26a738d65
- current_digest: 60d07f017441543959179dd1431cd6a0028a4808e16aab12a85d4ab26a738d65
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160315-06WHZV

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160315-06WHZV
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-16T03:21:58.562Z — VERIFY — ok

By: CODER

Note: Draw the neutral white arrow inside the game window
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T03:21:33.878Z, excerpt_hash=sha256:7f5b23ede43a49b45fb6830d687e8cc335aabecf7d3d7e20772d0b783bf52560

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160315-06WHZV/blueprint/resolved-snapshot.json
- old_digest: 60d07f017441543959179dd1431cd6a0028a4808e16aab12a85d4ab26a738d65
- current_digest: 60d07f017441543959179dd1431cd6a0028a4808e16aab12a85d4ab26a738d65
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160315-06WHZV

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612160315-06WHZV --result verified-202612160315-06WHZV --commit 1d49800995eb826345fee466356832816813531a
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
