---
id: "202612170434-8F9PPJ"
title: "Preserve Extended battlefield projection across building menus and handle Escape"
result_summary: "Preserved Extended building menu transitions, enabled Escape for production and Starport, and reduced wheel zoom sensitivity."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 15
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T04:34:20.063Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T04:41:22.845Z"
  updated_by: "CODER"
  note: "Verified retained Extended geometry and fades, Escape through the exit card and reduced wheel steps with host tests, desktop, WebGL and public provenance."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T04:41:23.773Z"
  updated_by: "EVALUATOR"
  note: "The approved changes and the requested lower wheel sensitivity passed host and device checks."
  evaluated_sha: "b017e7d0e41c0e98066dbcf1213d5ba2f651de9c"
  blueprint_digest: "1e73708e26b7f891e762549ec1c006c8523e190d373440f16ee96d615367336c"
  evidence_refs:
    - ".agentplane/tasks/202612170434-8F9PPJ/README.md"
    - ".agentplane/tasks/202612170434-8F9PPJ/quality/20261217-044123773-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612170434-8F9PPJ/quality/20261217-044123773-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612170434-8F9PPJ/quality/20261217-044123773-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612170434-8F9PPJ/blueprint/resolved-snapshot.json"
    - "examples/render_audit.rs"
    - "src/bin/host/tests/panel_returns.rs"
  findings:
    - "The projection is retained until the panel replaces it. Exit uses normal confirmation on both grids, including deferred input. Wheel and keyboard zoom increments are tested separately."
commit:
  hash: "b017e7d0e41c0e98066dbcf1213d5ba2f651de9c"
  message: "🧩 8F9PPJ code: preserve Extended panel fades, handle Escape and halve wheel zoom steps"
comments:
  -
    author: "CODER"
    body: "Start: preserve battlefield projection through building panels and route Escape through the existing modal flow."
  -
    author: "CODER"
    body: "Blocked: The pending exit flag was referenced before its modal field was declared."
  -
    author: "CODER"
    body: "Start: correct the local regression check and continue the approved building menu changes."
  -
    author: "CODER"
    body: "Blocked: The shared transition method needs host visibility for gameplay call sites."
  -
    author: "CODER"
    body: "Start: correct the local regression check and continue the approved building menu changes."
  -
    author: "CODER"
    body: "Verified: Extended fades preserve the visible battlefield, Escape closes building panels, and smaller wheel increments retain menu precision."
events:
  -
    type: "status"
    at: "2026-12-17T04:34:20.441Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: preserve battlefield projection through building panels and route Escape through the existing modal flow."
  -
    type: "status"
    at: "2026-12-17T04:35:51.325Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: The pending exit flag was referenced before its modal field was declared."
  -
    type: "status"
    at: "2026-12-17T04:35:51.765Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: correct the local regression check and continue the approved building menu changes."
  -
    type: "status"
    at: "2026-12-17T04:37:10.004Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: The shared transition method needs host visibility for gameplay call sites."
  -
    type: "status"
    at: "2026-12-17T04:37:10.435Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: correct the local regression check and continue the approved building menu changes."
  -
    type: "verify"
    at: "2026-12-17T04:41:22.845Z"
    author: "CODER"
    state: "ok"
    note: "Verified retained Extended geometry and fades, Escape through the exit card and reduced wheel steps with host tests, desktop, WebGL and public provenance."
  -
    type: "status"
    at: "2026-12-17T04:41:37.246Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Extended fades preserve the visible battlefield, Escape closes building panels, and smaller wheel increments retain menu precision."
doc_version: 3
doc_updated_at: "2026-12-17T04:41:37.247Z"
doc_updated_by: "CODER"
description: "Keep the Extended world projection during production and Starport transitions and route Escape through normal exit handling. Validate with synthetic GPU and host tests without embedding game data."
sections:
  Summary: |-
    Preserve Extended battlefield projection across building menus and handle Escape

    Keep the Extended world projection during production and Starport transitions and route Escape through normal exit handling. Validate with synthetic GPU and host tests without embedding game data.
  Scope: |-
    - In scope: Keep the Extended world projection during production and Starport transitions and route Escape through normal exit handling. Validate with synthetic GPU and host tests without embedding game data.
    - Out of scope: unrelated refactors not required for "Preserve Extended battlefield projection across building menus and handle Escape".
  Plan: "Retain the projected world and overlay through outgoing and returning building fades. Latch Escape through opening and motion, confirm the normal exit card for both panel types, and test host and device transitions."
  Verify Steps: |-
    1. Run the graphical host tests including local building exit and Starport cases.
    2. Run the release render_audit on desktop and WebGL for Extended fades and Classic parity.
    3. Check source rules and public provenance and inspect the staged diff.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T04:41:22.845Z — VERIFY — ok

    By: CODER

    Note: Verified retained Extended geometry and fades, Escape through the exit card and reduced wheel steps with host tests, desktop, WebGL and public provenance.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T04:41:22.587Z, excerpt_hash=sha256:e8d7835e5ac3e083ffd6c40228870e83776df91ea44aa11f2f070e7360e0de36

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170434-8F9PPJ/blueprint/resolved-snapshot.json
    - old_digest: 1e73708e26b7f891e762549ec1c006c8523e190d373440f16ee96d615367336c
    - current_digest: 1e73708e26b7f891e762549ec1c006c8523e190d373440f16ee96d615367336c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170434-8F9PPJ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612170434-8F9PPJ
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
    Command: cargo test --locked --features graphical --bin openburseg -- --include-ignored escape_
    Result: fail
    Evidence: The new pending exit field was initially missing. Declared it on the transient modal and reran the tests.
    Scope: Escape during production and Starport sessions.

    Command: cargo check --locked --features graphical --bin openburseg
    Result: fail
    Evidence: The shared presentation helper was initially private to the transition module. Restricted it to the host and repeated the check.
    Scope: Production host compilation.

    Command: cargo check --locked --features graphical --bin openburseg && cargo run --locked -p openburseg-source-check && cargo test --locked -p openburseg --lib && cargo test --locked --features graphical --bin openburseg && cargo test --locked --features graphical --bin openburseg -- --include-ignored
    Result: pass
    Evidence: 711 library and 35 public host tests passed. All 98 host tests passed with local resources. The existing unused mock set_filter warning remains.
    Scope: Escape through opening, cursor motion, a suspended yard and Starport without debit. The user also requested lower scroll sensitivity. Wheel input now accumulates fractions and advances one eighth per whole sample, preserving quarter steps in settings. No physical trackpad sensitivity assessment.

    Command: cargo build --locked --release --features graphical,test-support --example render_audit && target/cargo/release/examples/render_audit && cargo build --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown && node tools/render_audit.cjs target/linux-coverage/vendor/miniquad-0.4.11/js/gl.js && target/cargo/release/examples/render_audit --local-pack
    Result: pass
    Evidence: Desktop and WebGL passed the Extended palette and geometry comparison, 120 native Classic observations and 492 screen publications. Local desktop matched 120 Classic observations and 492 screen publications.
    Scope: GPU fade colors, unchanged framing and idle reuse. The wheel adjustment followed this device run.

    Command: OPENBURSEG_VIEW=extended OPENBURSEG_RENDERER=macroquad python3 -B -c 'from tools.test_coverage import run_browser; run_browser("full")'
    Result: pass
    Evidence: The final browser build passed live camera, pause graphics and audio checks. The smoke test prints the same native Classic label for both views.
    Scope: Extended browser startup and controls. Building transitions tested via host logic and synthetic device checks, without recording user artwork.

    Command: git diff --cached --name-status && git diff --cached --numstat && git diff --cached --check && git diff --cached && python3 -B tools/provenance.py public
    Result: pass
    Evidence: Reviewed all 13 text paths in b017e7d. Public inventory passed on 378 source paths.
    Scope: Code, independent test fixtures and task records.
id_source: "generated"
---
## Summary

Preserve Extended battlefield projection across building menus and handle Escape

Keep the Extended world projection during production and Starport transitions and route Escape through normal exit handling. Validate with synthetic GPU and host tests without embedding game data.

## Scope

- In scope: Keep the Extended world projection during production and Starport transitions and route Escape through normal exit handling. Validate with synthetic GPU and host tests without embedding game data.
- Out of scope: unrelated refactors not required for "Preserve Extended battlefield projection across building menus and handle Escape".

## Plan

Retain the projected world and overlay through outgoing and returning building fades. Latch Escape through opening and motion, confirm the normal exit card for both panel types, and test host and device transitions.

## Verify Steps

1. Run the graphical host tests including local building exit and Starport cases.
2. Run the release render_audit on desktop and WebGL for Extended fades and Classic parity.
3. Check source rules and public provenance and inspect the staged diff.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T04:41:22.845Z — VERIFY — ok

By: CODER

Note: Verified retained Extended geometry and fades, Escape through the exit card and reduced wheel steps with host tests, desktop, WebGL and public provenance.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T04:41:22.587Z, excerpt_hash=sha256:e8d7835e5ac3e083ffd6c40228870e83776df91ea44aa11f2f070e7360e0de36

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170434-8F9PPJ/blueprint/resolved-snapshot.json
- old_digest: 1e73708e26b7f891e762549ec1c006c8523e190d373440f16ee96d615367336c
- current_digest: 1e73708e26b7f891e762549ec1c006c8523e190d373440f16ee96d615367336c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170434-8F9PPJ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612170434-8F9PPJ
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

Command: cargo test --locked --features graphical --bin openburseg -- --include-ignored escape_
Result: fail
Evidence: The new pending exit field was initially missing. Declared it on the transient modal and reran the tests.
Scope: Escape during production and Starport sessions.

Command: cargo check --locked --features graphical --bin openburseg
Result: fail
Evidence: The shared presentation helper was initially private to the transition module. Restricted it to the host and repeated the check.
Scope: Production host compilation.

Command: cargo check --locked --features graphical --bin openburseg && cargo run --locked -p openburseg-source-check && cargo test --locked -p openburseg --lib && cargo test --locked --features graphical --bin openburseg && cargo test --locked --features graphical --bin openburseg -- --include-ignored
Result: pass
Evidence: 711 library and 35 public host tests passed. All 98 host tests passed with local resources. The existing unused mock set_filter warning remains.
Scope: Escape through opening, cursor motion, a suspended yard and Starport without debit. The user also requested lower scroll sensitivity. Wheel input now accumulates fractions and advances one eighth per whole sample, preserving quarter steps in settings. No physical trackpad sensitivity assessment.

Command: cargo build --locked --release --features graphical,test-support --example render_audit && target/cargo/release/examples/render_audit && cargo build --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown && node tools/render_audit.cjs target/linux-coverage/vendor/miniquad-0.4.11/js/gl.js && target/cargo/release/examples/render_audit --local-pack
Result: pass
Evidence: Desktop and WebGL passed the Extended palette and geometry comparison, 120 native Classic observations and 492 screen publications. Local desktop matched 120 Classic observations and 492 screen publications.
Scope: GPU fade colors, unchanged framing and idle reuse. The wheel adjustment followed this device run.

Command: OPENBURSEG_VIEW=extended OPENBURSEG_RENDERER=macroquad python3 -B -c 'from tools.test_coverage import run_browser; run_browser("full")'
Result: pass
Evidence: The final browser build passed live camera, pause graphics and audio checks. The smoke test prints the same native Classic label for both views.
Scope: Extended browser startup and controls. Building transitions tested via host logic and synthetic device checks, without recording user artwork.

Command: git diff --cached --name-status && git diff --cached --numstat && git diff --cached --check && git diff --cached && python3 -B tools/provenance.py public
Result: pass
Evidence: Reviewed all 13 text paths in b017e7d. Public inventory passed on 378 source paths.
Scope: Code, independent test fixtures and task records.
