---
id: "202612170533-5V5TWR"
title: "Default to Extended with adaptive zoom, percentage HUD and stable pause fades"
result_summary: "Defaulted to Extended with adaptive zoom and 50 to 150 percent HUD scale, preserving projection while pausing and resuming."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 12
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T05:34:06.795Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T05:45:14.435Z"
  updated_by: "CODER"
  note: "Verified default Extended coverage, whole-map and Classic endpoints, independent HUD scaling and pause geometry on desktop and WebGL."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T05:45:15.386Z"
  updated_by: "EVALUATOR"
  note: "The adaptive display and pause changes passed host, desktop, browser and inventory checks."
  evaluated_sha: "83a1e7b20e7d80ca5db17d90e819e1317019f717"
  blueprint_digest: "d8f88932731c514a03227faca2dfaf0bfcbcf1233046fad7a718b662ca0116b1"
  evidence_refs:
    - ".agentplane/tasks/202612170533-5V5TWR/README.md"
    - ".agentplane/tasks/202612170533-5V5TWR/quality/20261217-054515386-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612170533-5V5TWR/quality/20261217-054515386-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612170533-5V5TWR/quality/20261217-054515386-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612170533-5V5TWR/blueprint/resolved-snapshot.json"
    - "examples/render_audit.rs"
    - "tools/smoke_web.cjs"
  findings:
    - "Default Extended and reset match Classic scale at 100 percent. Both playable areas fit at minimum, the HUD has independent percentage settings, and pause keeps the world target."
commit:
  hash: "83a1e7b20e7d80ca5db17d90e819e1317019f717"
  message: "🧩 5V5TWR code: default to Extended, fit the battlefield and HUD and preserve pause zoom"
comments:
  -
    author: "CODER"
    body: "Start: apply the approved pause projection and adaptive world and HUD preferences."
  -
    author: "CODER"
    body: "Blocked: Synthetic whole-map capture exposed an extra border pixel after outward rounding."
  -
    author: "CODER"
    body: "Start: clip whole-map capture to the playable extent and repeat device checks."
  -
    author: "CODER"
    body: "Verified: Extended defaults match Classic magnification, the map fits at minimum and the pause transition keeps the projected battlefield."
events:
  -
    type: "status"
    at: "2026-12-17T05:34:07.183Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: apply the approved pause projection and adaptive world and HUD preferences."
  -
    type: "status"
    at: "2026-12-17T05:41:02.978Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Synthetic whole-map capture exposed an extra border pixel after outward rounding."
  -
    type: "status"
    at: "2026-12-17T05:41:03.943Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: clip whole-map capture to the playable extent and repeat device checks."
  -
    type: "verify"
    at: "2026-12-17T05:45:14.435Z"
    author: "CODER"
    state: "ok"
    note: "Verified default Extended coverage, whole-map and Classic endpoints, independent HUD scaling and pause geometry on desktop and WebGL."
  -
    type: "status"
    at: "2026-12-17T05:45:29.310Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Extended defaults match Classic magnification, the map fits at minimum and the pause transition keeps the projected battlefield."
doc_version: 3
doc_updated_at: "2026-12-17T05:45:29.311Z"
doc_updated_by: "CODER"
description: "Keep battlefield projection during pause and resume, default to native Extended, fit world between whole map and Classic, derive 50 to 150 percent HUD from Classic, verify native and WebGL behavior without embedding pack content."
sections:
  Summary: |-
    Default to Extended with adaptive zoom, percentage HUD and stable pause fades

    Keep battlefield projection during pause and resume, default to native Extended, fit world between whole map and Classic, derive 50 to 150 percent HUD from Classic, verify native and WebGL behavior without embedding pack content.
  Scope: |-
    - In scope: Keep battlefield projection during pause and resume, default to native Extended, fit world between whole map and Classic, derive 50 to 150 percent HUD from Classic, verify native and WebGL behavior without embedding pack content.
    - Out of scope: unrelated refactors not required for "Default to Extended with adaptive zoom, percentage HUD and stable pause fades".
  Plan: "Use Classic fit as the default and maximum world zoom, fit the playable map at minimum, scale HUD from 50 to 150 percent in five point steps, keep Extended on pause and resume, update settings and tests."
  Verify Steps: |-
    1. Check source rules, run library and graphical host tests for map fit, HUD percentages, zoom, pause and reset.
    2. Run release desktop and WebGL render audits plus default browser smoke through the existing loader.
    3. Review staged text and run python3 -B tools/provenance.py public.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T05:45:14.435Z — VERIFY — ok

    By: CODER

    Note: Verified default Extended coverage, whole-map and Classic endpoints, independent HUD scaling and pause geometry on desktop and WebGL.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T05:45:14.167Z, excerpt_hash=sha256:37f3c13e50c243472714f4bd84da1524144ecca8490452f71dd91edb5ef1c6f2

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170533-5V5TWR/blueprint/resolved-snapshot.json
    - old_digest: d8f88932731c514a03227faca2dfaf0bfcbcf1233046fad7a718b662ca0116b1
    - current_digest: d8f88932731c514a03227faca2dfaf0bfcbcf1233046fad7a718b662ca0116b1
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170533-5V5TWR

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612170533-5V5TWR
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
    Command: target/cargo/release/examples/render_audit
    Result: fail
    Evidence: The whole-map test exposed a one-pixel overshoot on outward rounding. Clipped capture to the exclusive playable edge and repeated both release audits.
    Scope: Full and centered regions.

    Command: cargo check --locked --features graphical --bin openburseg && cargo run --locked -p openburseg-source-check && cargo test --locked -p openburseg --lib && cargo test --locked --features graphical --bin openburseg && cargo test --locked --features graphical --bin openburseg -- --include-ignored
    Result: pass
    Evidence: Source checks passed. 711 library tests, 35 public host tests, and all 98 host tests with local inputs passed. The existing unused mock set_filter warning remains.
    Scope: Percentages, reset, both map fits, HiDPI, wheel and gameplay. Large HUD layouts use the lower left for the radar when the upper right indicators need that space.

    Command: cargo build --locked --release --features graphical,test-support --example render_audit && target/cargo/release/examples/render_audit && cargo build --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown && node tools/render_audit.cjs target/linux-coverage/vendor/miniquad-0.4.11/js/gl.js && target/cargo/release/examples/render_audit --local-pack
    Result: pass
    Evidence: Desktop and WebGL passed full-map fade and restoration at 672 by 672, 120 Classic comparisons and 492 screen observations. The separate local pass matched 120 Classic frames and 492 screen observations.
    Scope: GPU projection, idle reuse and parity. Browser used SwiftShader. These concurrent runs do not establish new timing baselines.

    Command: python3 -B -c 'from tools.test_coverage import run_browser; run_browser("full")'
    Result: pass
    Evidence: The default build passed Extended target and pause checks after wheel input, menu interaction, camera input and audio tests.
    Scope: Local pack through the standard loader. The browser probe counts viewport dimensions without recording images.

    Command: git diff --cached --name-status && git diff --cached --numstat && git diff --cached --check && git diff --cached && python3 -B tools/provenance.py public
    Result: pass
    Evidence: Reviewed 16 text paths in 83a1e7b. Public inventory passed on 378 source paths.
    Scope: Synthetic tests, source, documentation and task records.
id_source: "generated"
---
## Summary

Default to Extended with adaptive zoom, percentage HUD and stable pause fades

Keep battlefield projection during pause and resume, default to native Extended, fit world between whole map and Classic, derive 50 to 150 percent HUD from Classic, verify native and WebGL behavior without embedding pack content.

## Scope

- In scope: Keep battlefield projection during pause and resume, default to native Extended, fit world between whole map and Classic, derive 50 to 150 percent HUD from Classic, verify native and WebGL behavior without embedding pack content.
- Out of scope: unrelated refactors not required for "Default to Extended with adaptive zoom, percentage HUD and stable pause fades".

## Plan

Use Classic fit as the default and maximum world zoom, fit the playable map at minimum, scale HUD from 50 to 150 percent in five point steps, keep Extended on pause and resume, update settings and tests.

## Verify Steps

1. Check source rules, run library and graphical host tests for map fit, HUD percentages, zoom, pause and reset.
2. Run release desktop and WebGL render audits plus default browser smoke through the existing loader.
3. Review staged text and run python3 -B tools/provenance.py public.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T05:45:14.435Z — VERIFY — ok

By: CODER

Note: Verified default Extended coverage, whole-map and Classic endpoints, independent HUD scaling and pause geometry on desktop and WebGL.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T05:45:14.167Z, excerpt_hash=sha256:37f3c13e50c243472714f4bd84da1524144ecca8490452f71dd91edb5ef1c6f2

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170533-5V5TWR/blueprint/resolved-snapshot.json
- old_digest: d8f88932731c514a03227faca2dfaf0bfcbcf1233046fad7a718b662ca0116b1
- current_digest: d8f88932731c514a03227faca2dfaf0bfcbcf1233046fad7a718b662ca0116b1
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170533-5V5TWR

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612170533-5V5TWR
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

Command: target/cargo/release/examples/render_audit
Result: fail
Evidence: The whole-map test exposed a one-pixel overshoot on outward rounding. Clipped capture to the exclusive playable edge and repeated both release audits.
Scope: Full and centered regions.

Command: cargo check --locked --features graphical --bin openburseg && cargo run --locked -p openburseg-source-check && cargo test --locked -p openburseg --lib && cargo test --locked --features graphical --bin openburseg && cargo test --locked --features graphical --bin openburseg -- --include-ignored
Result: pass
Evidence: Source checks passed. 711 library tests, 35 public host tests, and all 98 host tests with local inputs passed. The existing unused mock set_filter warning remains.
Scope: Percentages, reset, both map fits, HiDPI, wheel and gameplay. Large HUD layouts use the lower left for the radar when the upper right indicators need that space.

Command: cargo build --locked --release --features graphical,test-support --example render_audit && target/cargo/release/examples/render_audit && cargo build --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown && node tools/render_audit.cjs target/linux-coverage/vendor/miniquad-0.4.11/js/gl.js && target/cargo/release/examples/render_audit --local-pack
Result: pass
Evidence: Desktop and WebGL passed full-map fade and restoration at 672 by 672, 120 Classic comparisons and 492 screen observations. The separate local pass matched 120 Classic frames and 492 screen observations.
Scope: GPU projection, idle reuse and parity. Browser used SwiftShader. These concurrent runs do not establish new timing baselines.

Command: python3 -B -c 'from tools.test_coverage import run_browser; run_browser("full")'
Result: pass
Evidence: The default build passed Extended target and pause checks after wheel input, menu interaction, camera input and audio tests.
Scope: Local pack through the standard loader. The browser probe counts viewport dimensions without recording images.

Command: git diff --cached --name-status && git diff --cached --numstat && git diff --cached --check && git diff --cached && python3 -B tools/provenance.py public
Result: pass
Evidence: Reviewed 16 text paths in 83a1e7b. Public inventory passed on 378 source paths.
Scope: Synthetic tests, source, documentation and task records.
