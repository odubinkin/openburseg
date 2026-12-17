---
id: "202612170556-7CD49R"
title: "Simplify graphics settings and stop zoom-out at the map edge"
result_summary: "Preserved the window aspect ratio at maximum zoom-out and added keyboard zoom alongside the wheel."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T05:56:19.101Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T05:59:17.819Z"
  updated_by: "CODER"
  note: "Verified menu rows, keyboard and wheel zoom, both map sizes, pause and provenance."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T05:59:18.281Z"
  updated_by: "EVALUATOR"
  note: "Extended zoom and menu regressions passed on desktop and WebGL."
  evaluated_sha: "859e6379ea52e33f62467983cd271ae168e78380"
  blueprint_digest: "6324205d92b3e53fc76e68ec664970345e94978024be02793726c5949d45938a"
  evidence_refs:
    - ".agentplane/tasks/202612170556-7CD49R/README.md"
    - ".agentplane/tasks/202612170556-7CD49R/quality/20261217-055918281-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612170556-7CD49R/quality/20261217-055918281-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612170556-7CD49R/quality/20261217-055918281-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612170556-7CD49R/blueprint/resolved-snapshot.json"
    - "examples/render_audit.rs"
    - "tools/smoke_web.cjs"
  findings:
    - "The longer window axis sets the lower zoom limit and the Graphics menu omits world zoom. Keyboard input shares wheel bounds."
commit:
  hash: "859e6379ea52e33f62467983cd271ae168e78380"
  message: "🧩 7CD49R code: limit zoom-out and add keyboard zoom"
comments:
  -
    author: "CODER"
    body: "Start: apply the requested corrections to the approved Extended display work."
  -
    author: "CODER"
    body: "Verified: Removed the zoom row and tested the new viewport limit and keyboard controls."
events:
  -
    type: "status"
    at: "2026-12-17T05:56:19.486Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: apply the requested corrections to the approved Extended display work."
  -
    type: "verify"
    at: "2026-12-17T05:59:17.819Z"
    author: "CODER"
    state: "ok"
    note: "Verified menu rows, keyboard and wheel zoom, both map sizes, pause and provenance."
  -
    type: "status"
    at: "2026-12-17T05:59:29.313Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Removed the zoom row and tested the new viewport limit and keyboard controls."
doc_version: 3
doc_updated_at: "2026-12-17T05:59:29.314Z"
doc_updated_by: "CODER"
description: "Apply the requested follow-up to adaptive Extended zoom. Remove the world zoom menu row and stop zoom-out when the map fills the longer window axis."
sections:
  Summary: |-
    Simplify graphics settings and stop zoom-out at the map edge

    Apply the requested follow-up to adaptive Extended zoom. Remove the world zoom menu row and stop zoom-out when the map fills the longer window axis.
  Scope: |-
    - In scope: Apply the requested follow-up to adaptive Extended zoom. Remove the world zoom menu row and stop zoom-out when the map fills the longer window axis.
    - Out of scope: unrelated refactors not required for "Simplify graphics settings and stop zoom-out at the map edge".
  Plan: "Remove the world zoom control from Graphics. Keep wheel zoom and constrain the zoom-out endpoint to the longer viewport axis. Update affected regression tests and usage documentation."
  Verify Steps: "Run source checks, library and graphical host tests, and the desktop and WebGL render audits. Verify the Graphics rows, both map sizes and the zoom-out limit. Review staged changes and public provenance."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T05:59:17.819Z — VERIFY — ok

    By: CODER

    Note: Verified menu rows, keyboard and wheel zoom, both map sizes, pause and provenance.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T05:59:17.554Z, excerpt_hash=sha256:877e7f45fe4d0c22fad1424f5d6fc8c04a2af4c5886db094ab14aa1239671ca0

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170556-7CD49R/blueprint/resolved-snapshot.json
    - old_digest: 6324205d92b3e53fc76e68ec664970345e94978024be02793726c5949d45938a
    - current_digest: 6324205d92b3e53fc76e68ec664970345e94978024be02793726c5949d45938a
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170556-7CD49R

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612170556-7CD49R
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
    Command: cargo check --locked --features graphical --bin openburseg && cargo run --locked -p openburseg-source-check && cargo test --locked -p openburseg --lib && cargo test --locked --features graphical --bin openburseg
    Result: pass
    Evidence: 711 library tests and 35 graphical host tests. Both map sizes and landscape, portrait, and square viewports retain their aspect ratio at maximum zoom-out.
    Scope: Extended bounds, wheel accumulation, Graphics focus and reset.

    Command: cargo build --locked --release --features graphical,test-support --example render_audit && target/cargo/release/examples/render_audit && cargo build --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown && node tools/render_audit.cjs target/linux-coverage/vendor/miniquad-0.4.11/js/gl.js
    Result: pass
    Evidence: Desktop and Chromium SwiftShader passed pause and resume at the new zoom-out limit and matched 120 Classic frames and 492 screen observations. The separate local loader comparison also passed.
    Scope: Rendering and transitions.

    Command: python3 -B -c 'from tools.test_coverage import run_browser; run_browser("full")'
    Result: pass
    Evidence: Default browser smoke passed, including keyboard and wheel input before pause and the new Graphics rows. Keypad aliases compiled and were checked against platform key mappings.
    Scope: WASM host controls. No new captures or game data in tests.

    Command: git diff --cached --check && python3 -B tools/provenance.py public
    Result: pass
    Evidence: All 10 staged text files reviewed and 378 source paths checked without game data.
    Scope: Commit 859e637.
id_source: "generated"
---
## Summary

Simplify graphics settings and stop zoom-out at the map edge

Apply the requested follow-up to adaptive Extended zoom. Remove the world zoom menu row and stop zoom-out when the map fills the longer window axis.

## Scope

- In scope: Apply the requested follow-up to adaptive Extended zoom. Remove the world zoom menu row and stop zoom-out when the map fills the longer window axis.
- Out of scope: unrelated refactors not required for "Simplify graphics settings and stop zoom-out at the map edge".

## Plan

Remove the world zoom control from Graphics. Keep wheel zoom and constrain the zoom-out endpoint to the longer viewport axis. Update affected regression tests and usage documentation.

## Verify Steps

Run source checks, library and graphical host tests, and the desktop and WebGL render audits. Verify the Graphics rows, both map sizes and the zoom-out limit. Review staged changes and public provenance.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T05:59:17.819Z — VERIFY — ok

By: CODER

Note: Verified menu rows, keyboard and wheel zoom, both map sizes, pause and provenance.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T05:59:17.554Z, excerpt_hash=sha256:877e7f45fe4d0c22fad1424f5d6fc8c04a2af4c5886db094ab14aa1239671ca0

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170556-7CD49R/blueprint/resolved-snapshot.json
- old_digest: 6324205d92b3e53fc76e68ec664970345e94978024be02793726c5949d45938a
- current_digest: 6324205d92b3e53fc76e68ec664970345e94978024be02793726c5949d45938a
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170556-7CD49R

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612170556-7CD49R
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

Command: cargo check --locked --features graphical --bin openburseg && cargo run --locked -p openburseg-source-check && cargo test --locked -p openburseg --lib && cargo test --locked --features graphical --bin openburseg
Result: pass
Evidence: 711 library tests and 35 graphical host tests. Both map sizes and landscape, portrait, and square viewports retain their aspect ratio at maximum zoom-out.
Scope: Extended bounds, wheel accumulation, Graphics focus and reset.

Command: cargo build --locked --release --features graphical,test-support --example render_audit && target/cargo/release/examples/render_audit && cargo build --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown && node tools/render_audit.cjs target/linux-coverage/vendor/miniquad-0.4.11/js/gl.js
Result: pass
Evidence: Desktop and Chromium SwiftShader passed pause and resume at the new zoom-out limit and matched 120 Classic frames and 492 screen observations. The separate local loader comparison also passed.
Scope: Rendering and transitions.

Command: python3 -B -c 'from tools.test_coverage import run_browser; run_browser("full")'
Result: pass
Evidence: Default browser smoke passed, including keyboard and wheel input before pause and the new Graphics rows. Keypad aliases compiled and were checked against platform key mappings.
Scope: WASM host controls. No new captures or game data in tests.

Command: git diff --cached --check && python3 -B tools/provenance.py public
Result: pass
Evidence: All 10 staged text files reviewed and 378 source paths checked without game data.
Scope: Commit 859e637.
