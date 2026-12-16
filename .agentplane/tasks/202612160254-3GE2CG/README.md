---
id: "202612160254-3GE2CG"
title: "Restore the mouse pointer and retain offscreen hover"
result_summary: "verified-202612160254-3GE2CG"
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
  - "cargo run --offline --locked -p openburseg-source-check"
  - "cargo test --offline --locked -p openburseg --features graphical --bin openburseg"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T02:54:53.567Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T03:02:23.617Z"
  updated_by: "CODER"
  note: "verified-202612160254-3GE2CG"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T03:02:10.921Z"
  updated_by: "EVALUATOR"
  note: "The host preserves its last in-picture pointer, and uses the system arrow when the gameplay cursor is absent or the pointer leaves the picture."
  evaluated_sha: "e9f488dd55fc5d365a849394f23be32a499463ec"
  blueprint_digest: "bf158bc03a7515c7c307dc4b0627b3337dbc0aff833b0dd43c56df21694ed05e"
  evidence_refs:
    - ".agentplane/tasks/202612160254-3GE2CG/README.md"
    - ".agentplane/tasks/202612160254-3GE2CG/quality/20261216-030210921-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160254-3GE2CG/quality/20261216-030210921-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160254-3GE2CG/quality/20261216-030210921-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160254-3GE2CG/blueprint/resolved-snapshot.json"
    - "e9f488dd55fc5d365a849394f23be32a499463ec"
    - "77 graphical host tests passed with --include-ignored"
    - "macOS build and WebAssembly host check passed"
  findings:
    - "The asset-backed tests cover continued edge scrolling, restored tracking on reentry, blocked outside clicks, and pointer visibility in ordinary, targeting, and construction modes."
commit:
  hash: "95501c78087e8bae710beaa6191dff87c789c7b0"
  message: "🧩 3GE2CG task: record pointer verification and quality review"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: verified-202612160254-3GE2CG. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-16T02:55:02.829Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T03:01:44.076Z"
    author: "CODER"
    state: "ok"
    note: "All 77 graphical host tests pass with local assets. Source and patch checks passed, and the macOS and WebAssembly targets compiled."
  -
    type: "verify"
    at: "2026-12-16T03:02:23.617Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612160254-3GE2CG"
  -
    type: "status"
    at: "2026-12-16T03:02:23.748Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612160254-3GE2CG. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-16T03:02:23.749Z"
doc_updated_by: "CODER"
description: "Show the standard pointer when a gameplay cursor is absent and preserve the last in-picture hover after leaving the picture or window without accepting offscreen clicks."
sections:
  Summary: |-
    Restore the mouse pointer and retain offscreen hover

    Show the standard pointer when a gameplay cursor is absent and preserve the last in-picture hover after leaving the picture or window without accepting offscreen clicks.
  Scope: |-
    - In scope: Show the standard pointer when a gameplay cursor is absent and preserve the last in-picture hover after leaving the picture or window without accepting offscreen clicks.
    - Out of scope: unrelated refactors not required for "Restore the mouse pointer and retain offscreen hover".
  Plan: |-
    1. Retain the last valid logical pointer position in the graphical host and preserve a separate hit-test for live mouse buttons.
    2. Show the system pointer where custom gameplay cursors are absent or the mouse is outside the picture.
    3. Exercise the changes through the graphical host tests, run source and patch checks, and close the task with local commit evidence.
  Verify Steps: |-
    1. Run `cargo test --offline --locked -p openburseg --features graphical --bin openburseg`. The host regressions must cover retaining a pointer in the scroll zone beyond the picture and window, resuming live tracking on reentry, suppressing offscreen clicks, and selecting system pointer visibility by cursor mode and pointer position.
    2. Run `cargo run --offline --locked -p openburseg-source-check` to validate the source structure and documentation.
    3. Run `git diff --check` to check the task patch for whitespace errors.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T03:01:44.076Z — VERIFY — ok

    By: CODER

    Note: All 77 graphical host tests pass with local assets. Source and patch checks passed, and the macOS and WebAssembly targets compiled.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T02:55:02.829Z, excerpt_hash=sha256:f9707ace37f178f2940a1ed0e49d0deeea7cc81b4303bb491cca70a8085e9323

    Details:

    - Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg
      Result: pass
      Evidence: 15 tests passed and 62 asset-dependent tests were skipped by the default harness.
      Scope: Graphical host unit checks and test compilation.
    - Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg -- --include-ignored --quiet
      Result: pass
      Evidence: All 77 tests passed with locally extracted assets.
      Scope: Host regressions for continued edge scroll after exit, reentry, click gating, target cursor and construction cursor visibility.
    - Command: cargo run --offline --locked -p openburseg-source-check
      Result: pass
      Evidence: Checked 392 project paths and 227 production Rust files.
      Scope: Source layout, size, and documentation.
    - Command: git diff --check
      Result: pass
      Evidence: No whitespace diagnostics.
      Scope: Task patch.
    - Command: cargo build --offline --locked -p openburseg --features graphical --bin openburseg
      Result: pass
      Evidence: The macOS executable compiled and linked.
      Scope: Native AppKit pointer sampling and Rust host.
    - Command: cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
      Result: pass
      Evidence: The WebAssembly host compiled. A separate Node check confirmed that the canvas leave handler forwards coordinates outside the picture.
      Scope: Browser host and canvas leave adapter.

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160254-3GE2CG/blueprint/resolved-snapshot.json
    - old_digest: bf158bc03a7515c7c307dc4b0627b3337dbc0aff833b0dd43c56df21694ed05e
    - current_digest: bf158bc03a7515c7c307dc4b0627b3337dbc0aff833b0dd43c56df21694ed05e
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160254-3GE2CG

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160254-3GE2CG
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-16T03:02:23.617Z — VERIFY — ok

    By: CODER

    Note: verified-202612160254-3GE2CG
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T03:01:44.133Z, excerpt_hash=sha256:f9707ace37f178f2940a1ed0e49d0deeea7cc81b4303bb491cca70a8085e9323

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160254-3GE2CG/blueprint/resolved-snapshot.json
    - old_digest: bf158bc03a7515c7c307dc4b0627b3337dbc0aff833b0dd43c56df21694ed05e
    - current_digest: bf158bc03a7515c7c307dc4b0627b3337dbc0aff833b0dd43c56df21694ed05e
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160254-3GE2CG

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612160254-3GE2CG --result verified-202612160254-3GE2CG --commit 95501c78087e8bae710beaa6191dff87c789c7b0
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
extensions:
  implementation_commit:
    hash: "e9f488dd55fc5d365a849394f23be32a499463ec"
    message: "🧩 3GE2CG code: restore the mouse pointer and retain hover"
id_source: "generated"
---
## Summary

Restore the mouse pointer and retain offscreen hover

Show the standard pointer when a gameplay cursor is absent and preserve the last in-picture hover after leaving the picture or window without accepting offscreen clicks.

## Scope

- In scope: Show the standard pointer when a gameplay cursor is absent and preserve the last in-picture hover after leaving the picture or window without accepting offscreen clicks.
- Out of scope: unrelated refactors not required for "Restore the mouse pointer and retain offscreen hover".

## Plan

1. Retain the last valid logical pointer position in the graphical host and preserve a separate hit-test for live mouse buttons.
2. Show the system pointer where custom gameplay cursors are absent or the mouse is outside the picture.
3. Exercise the changes through the graphical host tests, run source and patch checks, and close the task with local commit evidence.

## Verify Steps

1. Run `cargo test --offline --locked -p openburseg --features graphical --bin openburseg`. The host regressions must cover retaining a pointer in the scroll zone beyond the picture and window, resuming live tracking on reentry, suppressing offscreen clicks, and selecting system pointer visibility by cursor mode and pointer position.
2. Run `cargo run --offline --locked -p openburseg-source-check` to validate the source structure and documentation.
3. Run `git diff --check` to check the task patch for whitespace errors.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T03:01:44.076Z — VERIFY — ok

By: CODER

Note: All 77 graphical host tests pass with local assets. Source and patch checks passed, and the macOS and WebAssembly targets compiled.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T02:55:02.829Z, excerpt_hash=sha256:f9707ace37f178f2940a1ed0e49d0deeea7cc81b4303bb491cca70a8085e9323

Details:

- Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg
  Result: pass
  Evidence: 15 tests passed and 62 asset-dependent tests were skipped by the default harness.
  Scope: Graphical host unit checks and test compilation.
- Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg -- --include-ignored --quiet
  Result: pass
  Evidence: All 77 tests passed with locally extracted assets.
  Scope: Host regressions for continued edge scroll after exit, reentry, click gating, target cursor and construction cursor visibility.
- Command: cargo run --offline --locked -p openburseg-source-check
  Result: pass
  Evidence: Checked 392 project paths and 227 production Rust files.
  Scope: Source layout, size, and documentation.
- Command: git diff --check
  Result: pass
  Evidence: No whitespace diagnostics.
  Scope: Task patch.
- Command: cargo build --offline --locked -p openburseg --features graphical --bin openburseg
  Result: pass
  Evidence: The macOS executable compiled and linked.
  Scope: Native AppKit pointer sampling and Rust host.
- Command: cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
  Result: pass
  Evidence: The WebAssembly host compiled. A separate Node check confirmed that the canvas leave handler forwards coordinates outside the picture.
  Scope: Browser host and canvas leave adapter.

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160254-3GE2CG/blueprint/resolved-snapshot.json
- old_digest: bf158bc03a7515c7c307dc4b0627b3337dbc0aff833b0dd43c56df21694ed05e
- current_digest: bf158bc03a7515c7c307dc4b0627b3337dbc0aff833b0dd43c56df21694ed05e
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160254-3GE2CG

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160254-3GE2CG
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-16T03:02:23.617Z — VERIFY — ok

By: CODER

Note: verified-202612160254-3GE2CG
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T03:01:44.133Z, excerpt_hash=sha256:f9707ace37f178f2940a1ed0e49d0deeea7cc81b4303bb491cca70a8085e9323

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160254-3GE2CG/blueprint/resolved-snapshot.json
- old_digest: bf158bc03a7515c7c307dc4b0627b3337dbc0aff833b0dd43c56df21694ed05e
- current_digest: bf158bc03a7515c7c307dc4b0627b3337dbc0aff833b0dd43c56df21694ed05e
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160254-3GE2CG

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612160254-3GE2CG --result verified-202612160254-3GE2CG --commit 95501c78087e8bae710beaa6191dff87c789c7b0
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
