---
id: "202612300654-BBJ5QS"
title: "Remove software renderer and adopt Hardware Classic as reference"
result_summary: "Classic is the pixel reference for Extended and all game rendering now uses Macroquad device targets"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on:
  - "202612300654-1JVA87"
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-30T06:54:57.123Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T07:42:45.833Z"
  updated_by: "CODER"
  note: "All 946 normal and 100 local asset/audio tests passed. Desktop, local pack and Chromium WebGL audits passed with Classic as reference. Both production targets checked offline."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T07:42:46.327Z"
  updated_by: "EVALUATOR"
  note: "Classic now supplies the pixel reference for device comparisons after the approved parity gate."
  evaluated_sha: "b98ed6ba2ca322f0f5ba75a66594393b81a65926"
  blueprint_digest: "5806ba19e1bd2d76f84c3e7856930e7ed807b458ea3a1053b972b2712888d1ea"
  evidence_refs:
    - ".agentplane/tasks/202612300654-BBJ5QS/README.md"
    - ".agentplane/tasks/202612300654-BBJ5QS/quality/20261230-074246327-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612300654-BBJ5QS/quality/20261230-074246327-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612300654-BBJ5QS/quality/20261230-074246327-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612300654-BBJ5QS/blueprint/resolved-snapshot.json"
    - "examples/render_audit/reference.rs"
    - "target/final-rust.log"
    - "target/classic-assets.log"
    - "target/desktop-recheck.log"
    - "target/final-web.log"
    - "target/classic-pack-final.log"
  findings:
    - "All 27 local missions and both synthetic region transitions passed. The final replay field records indexed commands. No software backend or CPU recovery remains."
commit:
  hash: "b98ed6ba2ca322f0f5ba75a66594393b81a65926"
  message: "🎮 BBJ5QS code: remove software rendering and verify Extended against Classic"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: Removed software rendering after the approved campaign parity check. All 1046 selected tests and desktop and Web device audits passed."
events:
  -
    type: "status"
    at: "2026-12-30T07:06:10.253Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-30T07:42:45.833Z"
    author: "CODER"
    state: "ok"
    note: "All 946 normal and 100 local asset/audio tests passed. Desktop, local pack and Chromium WebGL audits passed with Classic as reference. Both production targets checked offline."
  -
    type: "status"
    at: "2026-12-30T07:42:54.276Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Removed software rendering after the approved campaign parity check. All 1046 selected tests and desktop and Web device audits passed."
doc_version: 3
doc_updated_at: "2026-12-30T07:42:54.277Z"
doc_updated_by: "CODER"
description: "Only after successful exact pixel parity on all scenarios remove CPU renderer including fallback and test compositor, migrate audits to Classic and validate desktop and web."
sections:
  Summary: |-
    Remove software renderer and adopt Hardware Classic as reference

    Only after successful exact pixel parity on all scenarios remove CPU renderer including fallback and test compositor, migrate audits to Classic and validate desktop and web.
  Scope: |-
    - In scope: Only after successful exact pixel parity on all scenarios remove CPU renderer including fallback and test compositor, migrate audits to Classic and validate desktop and web.
    - Out of scope: unrelated refactors not required for "Remove software renderer and adopt Hardware Classic as reference".
  Plan: "After full parity remove software renderer, fallback, reference compositor and overrides. Retain source preparation, migrate tests, docs and tools to Classic, verify desktop and Web."
  Verify Steps: "Run locked offline Rust tests and desktop and Web render audits. Verify no software mode or CPU reference renderer remains and Extended matches Classic on shared content."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T07:42:45.833Z — VERIFY — ok

    By: CODER

    Note: All 946 normal and 100 local asset/audio tests passed. Desktop, local pack and Chromium WebGL audits passed with Classic as reference. Both production targets checked offline.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T07:42:35.610Z, excerpt_hash=sha256:3d96169f09c86d98c4c5543d8a725245836f45405c3702d42d5b88ebbded4028

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300654-BBJ5QS/blueprint/resolved-snapshot.json
    - old_digest: 5806ba19e1bd2d76f84c3e7856930e7ed807b458ea3a1053b972b2712888d1ea
    - current_digest: 5806ba19e1bd2d76f84c3e7856930e7ed807b458ea3a1053b972b2712888d1ea
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300654-BBJ5QS

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612300654-BBJ5QS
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
    Parity gate: task 202612300654-1JVA87, commit 63c0ac6. The user accepted only the mode-specific Graphics menu difference. No remaining CPU compositor, backend switch, software recovery or CPU reference path. Classic resolves indexed screen and world commands on the device. Raw RGBA remains for exports, asset preparation and device readback. A device failure now requires a working graphics context.

    Command: cargo test --locked --offline --features graphical,test-support -p openburseg --lib --bins --example render_audit --no-fail-fast --message-format short -- --test-threads=3
    Result: pass
    Evidence: 841 library, 95 binary and 10 example tests passed. 110 ignored by test declarations. Early checks found legacy RGBA assertions and a timing-sensitive LAN timeout under parallel builds. Corrected the test publications and reran with three threads. All 50 replay rows retain their original tick, retry and first 15 fields. Only the final display column now records stable command digests.
    Scope: game, replay, scheduler, host and audit tests.

    Command: cargo check --locked --offline -p openburseg --features graphical --bin openburseg --message-format short
    Command: cargo check --locked --offline -p openburseg --features graphical --bin openburseg --message-format short --target wasm32-unknown-unknown
    Result: pass
    Evidence: both production targets finished successfully.
    Scope: desktop and Web host.

    Command: cargo build --offline --locked --release --features graphical,test-support --example render_audit --message-format short
    Command: target/cargo/release/examples/render_audit
    Command: target/cargo/release/examples/render_audit --local-pack
    Result: pass
    Evidence: desktop audit complete. 135 product panels, 32120 tutorial frames, 17730 deployment frames, all 27 missions with 3240 gameplay frames, 600 screens, 200 effect comparisons. Local pack remained on device.
    Scope: Classic full redraw versus reuse, fixed-screen versus battlefield, Classic versus Extended on shared world content.

    Command: cargo build --offline --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown --message-format short
    Command: node tools/render_audit.cjs target/audit-loader/mq_js_bundle.js
    Result: pass
    Evidence: Chromium WebGL audit complete with SwiftShader. The first attempt exceeded six minutes under concurrent build load. Raised the timeout without changing comparison thresholds. Both synthetic transitions covered 8601600 shared samples each.
    Scope: browser device rendering, pixel masks, HUD, wheel, zoom, fades, optional effects and cache reuse.

    Command: git diff --check && node --check tools/smoke_web.cjs && node --check tools/render_audit.cjs
    Result: pass
    Evidence: no whitespace or syntax errors.
    Scope: changed files and browser scripts.

    Command: cargo test --locked --offline --features graphical,test-support -p openburseg --lib --bins --no-fail-fast --message-format short -- --ignored --skip network:: --test-threads=1
    Result: pass
    Evidence: 37 library and 63 host tests passed, including all 99 local asset cases and the macOS audio device test.
    Scope: all ignored cases except the ten unrelated network integration and performance tests.
id_source: "generated"
---
## Summary

Remove software renderer and adopt Hardware Classic as reference

Only after successful exact pixel parity on all scenarios remove CPU renderer including fallback and test compositor, migrate audits to Classic and validate desktop and web.

## Scope

- In scope: Only after successful exact pixel parity on all scenarios remove CPU renderer including fallback and test compositor, migrate audits to Classic and validate desktop and web.
- Out of scope: unrelated refactors not required for "Remove software renderer and adopt Hardware Classic as reference".

## Plan

After full parity remove software renderer, fallback, reference compositor and overrides. Retain source preparation, migrate tests, docs and tools to Classic, verify desktop and Web.

## Verify Steps

Run locked offline Rust tests and desktop and Web render audits. Verify no software mode or CPU reference renderer remains and Extended matches Classic on shared content.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T07:42:45.833Z — VERIFY — ok

By: CODER

Note: All 946 normal and 100 local asset/audio tests passed. Desktop, local pack and Chromium WebGL audits passed with Classic as reference. Both production targets checked offline.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T07:42:35.610Z, excerpt_hash=sha256:3d96169f09c86d98c4c5543d8a725245836f45405c3702d42d5b88ebbded4028

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300654-BBJ5QS/blueprint/resolved-snapshot.json
- old_digest: 5806ba19e1bd2d76f84c3e7856930e7ed807b458ea3a1053b972b2712888d1ea
- current_digest: 5806ba19e1bd2d76f84c3e7856930e7ed807b458ea3a1053b972b2712888d1ea
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300654-BBJ5QS

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612300654-BBJ5QS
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

Parity gate: task 202612300654-1JVA87, commit 63c0ac6. The user accepted only the mode-specific Graphics menu difference. No remaining CPU compositor, backend switch, software recovery or CPU reference path. Classic resolves indexed screen and world commands on the device. Raw RGBA remains for exports, asset preparation and device readback. A device failure now requires a working graphics context.

Command: cargo test --locked --offline --features graphical,test-support -p openburseg --lib --bins --example render_audit --no-fail-fast --message-format short -- --test-threads=3
Result: pass
Evidence: 841 library, 95 binary and 10 example tests passed. 110 ignored by test declarations. Early checks found legacy RGBA assertions and a timing-sensitive LAN timeout under parallel builds. Corrected the test publications and reran with three threads. All 50 replay rows retain their original tick, retry and first 15 fields. Only the final display column now records stable command digests.
Scope: game, replay, scheduler, host and audit tests.

Command: cargo check --locked --offline -p openburseg --features graphical --bin openburseg --message-format short
Command: cargo check --locked --offline -p openburseg --features graphical --bin openburseg --message-format short --target wasm32-unknown-unknown
Result: pass
Evidence: both production targets finished successfully.
Scope: desktop and Web host.

Command: cargo build --offline --locked --release --features graphical,test-support --example render_audit --message-format short
Command: target/cargo/release/examples/render_audit
Command: target/cargo/release/examples/render_audit --local-pack
Result: pass
Evidence: desktop audit complete. 135 product panels, 32120 tutorial frames, 17730 deployment frames, all 27 missions with 3240 gameplay frames, 600 screens, 200 effect comparisons. Local pack remained on device.
Scope: Classic full redraw versus reuse, fixed-screen versus battlefield, Classic versus Extended on shared world content.

Command: cargo build --offline --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown --message-format short
Command: node tools/render_audit.cjs target/audit-loader/mq_js_bundle.js
Result: pass
Evidence: Chromium WebGL audit complete with SwiftShader. The first attempt exceeded six minutes under concurrent build load. Raised the timeout without changing comparison thresholds. Both synthetic transitions covered 8601600 shared samples each.
Scope: browser device rendering, pixel masks, HUD, wheel, zoom, fades, optional effects and cache reuse.

Command: git diff --check && node --check tools/smoke_web.cjs && node --check tools/render_audit.cjs
Result: pass
Evidence: no whitespace or syntax errors.
Scope: changed files and browser scripts.

Command: cargo test --locked --offline --features graphical,test-support -p openburseg --lib --bins --no-fail-fast --message-format short -- --ignored --skip network:: --test-threads=1
Result: pass
Evidence: 37 library and 63 host tests passed, including all 99 local asset cases and the macOS audio device test.
Scope: all ignored cases except the ten unrelated network integration and performance tests.
