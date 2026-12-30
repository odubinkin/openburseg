---
id: "202612300654-BBJ5QS"
title: "Remove software renderer and adopt Hardware Classic as reference"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 6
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
  state: "pending"
  updated_at: null
  updated_by: null
  note: null
  attempts: 0
commit: null
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
events:
  -
    type: "status"
    at: "2026-12-30T07:06:10.253Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-30T07:42:35.610Z"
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
