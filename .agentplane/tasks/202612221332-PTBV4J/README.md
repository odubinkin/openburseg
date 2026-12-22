---
id: "202612221332-PTBV4J"
title: "Investigate frame drops over dense enemy bases"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 11
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-22T13:39:21.815Z"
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
    body: "Start: Measure dense terrain rendering and isolate view-dependent costs."
  -
    author: "CODER"
    body: "Blocked: AgentPlane release plan is framework-only. Confirm the native Cargo and Git release path."
  -
    author: "CODER"
    body: "Start: Resume with user-approved Cargo and Git publication for v0.4.3."
events:
  -
    type: "status"
    at: "2026-12-22T13:32:22.104Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Measure dense terrain rendering and isolate view-dependent costs."
  -
    type: "status"
    at: "2026-12-22T13:39:37.026Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: AgentPlane release plan is framework-only. Confirm the native Cargo and Git release path."
  -
    type: "status"
    at: "2026-12-22T13:40:04.671Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: Resume with user-approved Cargo and Git publication for v0.4.3."
doc_version: 3
doc_updated_at: "2026-12-22T13:40:21.437Z"
doc_updated_by: "CODER"
description: "Measure mission-eight-like walls and rubble, optimize confirmed camera-dependent overhead and verify visual parity."
sections:
  Summary: |-
    Investigate frame drops over dense enemy bases

    Measure mission-eight-like walls and rubble, optimize confirmed camera-dependent overhead and verify visual parity.
  Scope: |-
    - In scope: Measure mission-eight-like walls and rubble, optimize confirmed camera-dependent overhead and verify visual parity.
    - Out of scope: unrelated refactors not required for "Investigate frame drops over dense enemy bases".
  Plan: "Release plan: version=0.4.3, tag=v0.4.3, scope=verified terrain batching and transparent overlay fix for dense bases. Check local tests, render parity, Cargo versions and notes, push main and tag to GitHub for Desktop release before task closure."
  Verify Steps: |-
    1. Compare dense walls, rubble and open ground using local timing and inspect the camera-dependent path.
    2. Run cargo test --offline --locked --features graphical,test-support to check rendering parity and gameplay regressions.
    3. Run git diff --check and review scope.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    Command: cargo run --offline --locked --release --features graphical,test-support --example render_audit -- --dense (temporary local probe, target/PTBV4J-probe.patch). Result: pass. Evidence: 60 forced terrain redraws per view, Atreides 8 exposed base plus concrete, wall and rubble fixtures. With a deliberately filled atlas page the base went from 25.34 to 0.35 ms, walls 29.57 to 0.36 ms, rubble 38.30 to 0.42 ms, concrete 0.66 to 0.33 ms. All eight indexed output checksums matched. Scope: terrain only, no player save or full-game FPS measurement.

    Command: target/cargo/release/examples/render_audit --local-pack. Result: pass. Evidence: 120 observations, zero faults. Scope: local desktop rendering parity.

    Command: cargo test --offline --locked --features graphical,test-support and cargo test --offline --locked --features graphical,test-support --example render_audit. Result: pass. Evidence: 823 passed, 112 ignored by suite defaults, plus 8 audit tests including layer order and transparency. Scope: gameplay, host, extractor and rendering.

    Command: ap release plan --patch. Result: unavailable, framework checkout only. User approved Cargo and Git publication. Command: cargo metadata --offline --locked --no-deps --format-version 1, cargo tree --offline --locked -p openburseg --depth 0, test -s docs/releases/v0.4.3.md and git diff --check. Result: pass. Evidence: version 0.4.3, release notes present and clean diff. Scope: Desktop release preflight.
id_source: "generated"
---
## Summary

Investigate frame drops over dense enemy bases

Measure mission-eight-like walls and rubble, optimize confirmed camera-dependent overhead and verify visual parity.

## Scope

- In scope: Measure mission-eight-like walls and rubble, optimize confirmed camera-dependent overhead and verify visual parity.
- Out of scope: unrelated refactors not required for "Investigate frame drops over dense enemy bases".

## Plan

Release plan: version=0.4.3, tag=v0.4.3, scope=verified terrain batching and transparent overlay fix for dense bases. Check local tests, render parity, Cargo versions and notes, push main and tag to GitHub for Desktop release before task closure.

## Verify Steps

1. Compare dense walls, rubble and open ground using local timing and inspect the camera-dependent path.
2. Run cargo test --offline --locked --features graphical,test-support to check rendering parity and gameplay regressions.
3. Run git diff --check and review scope.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Command: cargo run --offline --locked --release --features graphical,test-support --example render_audit -- --dense (temporary local probe, target/PTBV4J-probe.patch). Result: pass. Evidence: 60 forced terrain redraws per view, Atreides 8 exposed base plus concrete, wall and rubble fixtures. With a deliberately filled atlas page the base went from 25.34 to 0.35 ms, walls 29.57 to 0.36 ms, rubble 38.30 to 0.42 ms, concrete 0.66 to 0.33 ms. All eight indexed output checksums matched. Scope: terrain only, no player save or full-game FPS measurement.

Command: target/cargo/release/examples/render_audit --local-pack. Result: pass. Evidence: 120 observations, zero faults. Scope: local desktop rendering parity.

Command: cargo test --offline --locked --features graphical,test-support and cargo test --offline --locked --features graphical,test-support --example render_audit. Result: pass. Evidence: 823 passed, 112 ignored by suite defaults, plus 8 audit tests including layer order and transparency. Scope: gameplay, host, extractor and rendering.

Command: ap release plan --patch. Result: unavailable, framework checkout only. User approved Cargo and Git publication. Command: cargo metadata --offline --locked --no-deps --format-version 1, cargo tree --offline --locked -p openburseg --depth 0, test -s docs/releases/v0.4.3.md and git diff --check. Result: pass. Evidence: version 0.4.3, release notes present and clean diff. Scope: Desktop release preflight.
