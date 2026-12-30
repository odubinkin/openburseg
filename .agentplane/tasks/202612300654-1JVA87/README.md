---
id: "202612300654-1JVA87"
title: "Verify Software and Hardware Classic pixel parity across scenarios"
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
  updated_at: "2026-12-30T06:54:56.931Z"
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
    body: "Start: Compare the current desktop Classic path against Software on all local missions and audited screen and interaction variants before removal."
  -
    author: "CODER"
    body: "Blocked: The local tutorial is longer than the provisional 30000 frame audit bound. No pixel mismatch. Keep renderer removal blocked until completion."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Blocked: Real Graphics menus differ by 3198 pixels despite exact same-input composition. The approved all-scenario gate prohibits removal until the user decides how to handle this menu."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
events:
  -
    type: "status"
    at: "2026-12-30T06:54:57.631Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Compare the current desktop Classic path against Software on all local missions and audited screen and interaction variants before removal."
  -
    type: "status"
    at: "2026-12-30T06:59:13.734Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: The local tutorial is longer than the provisional 30000 frame audit bound. No pixel mismatch. Keep renderer removal blocked until completion."
  -
    type: "status"
    at: "2026-12-30T06:59:20.045Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "status"
    at: "2026-12-30T07:01:46.863Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Real Graphics menus differ by 3198 pixels despite exact same-input composition. The approved all-scenario gate prohibits removal until the user decides how to handle this menu."
  -
    type: "status"
    at: "2026-12-30T07:05:08.501Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-30T07:05:08.501Z"
doc_updated_by: "CODER"
description: "Extend render audit to all local campaign missions and gameplay variants. Require exact RGBA equality before removal."
sections:
  Summary: |-
    Verify Software and Hardware Classic pixel parity across scenarios

    Extend render audit to all local campaign missions and gameplay variants. Require exact RGBA equality before removal.
  Scope: |-
    - In scope: Extend render audit to all local campaign missions and gameplay variants. Require exact RGBA equality before removal.
    - Out of scope: unrelated refactors not required for "Verify Software and Hardware Classic pixel parity across scenarios".
  Plan: "Extend render audit and scenario fixtures for all 27 missions, group and placement, multiplayer and replay. Compare Software and Classic before filters, including fixed screens. Stop before removal on any mismatch or coverage gap."
  Verify Steps: "Run offline locked render_audit example tests and release desktop audit including --local-pack. Require exact RGBA for 27 missions, group, placement, seat, replay, screens and transitions. Report any first mismatch and block removal."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    Command: target/cargo/release/examples/render_audit --local-graphics
    Result: fail
    Evidence: First session difference at (32,56), 3198 pixels. Both identical-input menu comparisons passed. Software exposes RECOVERY (4 rows), Hardware Classic exposes CLASSIC (7 rows) in src/pause/options.rs and src/pause/graphics.rs.
    Scope: Graphics settings menu, actual session capabilities. Do not remove Software without resolving the acceptance decision.
    Command: target/cargo/release/examples/render_audit --local-pack
    Result: pass before adding the session-specific graphics comparison
    Evidence: Initial cap of 30000 frames was insufficient. Repeated to completion with 32120 tutorial frames, 17730 briefing and deployment frames, 3240 battlefield frames across 27 missions, 600 screen checks and 120 replay observations.
    Scope: Local desktop pack on Apple M1, pre-filter logical pixels.
    Command: target/cargo/release/examples/render_audit
    Result: pass
    Evidence: audit complete, including 32 placements, 25 group, 6 seat and 3 replay observations.
    Scope: Authored desktop workloads.
    Command: cargo test --offline --locked --features graphical,test-support --example render_audit
    Result: pass
    Evidence: 10 passed.
    Scope: Example unit tests.
id_source: "generated"
---
## Summary

Verify Software and Hardware Classic pixel parity across scenarios

Extend render audit to all local campaign missions and gameplay variants. Require exact RGBA equality before removal.

## Scope

- In scope: Extend render audit to all local campaign missions and gameplay variants. Require exact RGBA equality before removal.
- Out of scope: unrelated refactors not required for "Verify Software and Hardware Classic pixel parity across scenarios".

## Plan

Extend render audit and scenario fixtures for all 27 missions, group and placement, multiplayer and replay. Compare Software and Classic before filters, including fixed screens. Stop before removal on any mismatch or coverage gap.

## Verify Steps

Run offline locked render_audit example tests and release desktop audit including --local-pack. Require exact RGBA for 27 missions, group, placement, seat, replay, screens and transitions. Report any first mismatch and block removal.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Command: target/cargo/release/examples/render_audit --local-graphics
Result: fail
Evidence: First session difference at (32,56), 3198 pixels. Both identical-input menu comparisons passed. Software exposes RECOVERY (4 rows), Hardware Classic exposes CLASSIC (7 rows) in src/pause/options.rs and src/pause/graphics.rs.
Scope: Graphics settings menu, actual session capabilities. Do not remove Software without resolving the acceptance decision.
Command: target/cargo/release/examples/render_audit --local-pack
Result: pass before adding the session-specific graphics comparison
Evidence: Initial cap of 30000 frames was insufficient. Repeated to completion with 32120 tutorial frames, 17730 briefing and deployment frames, 3240 battlefield frames across 27 missions, 600 screen checks and 120 replay observations.
Scope: Local desktop pack on Apple M1, pre-filter logical pixels.
Command: target/cargo/release/examples/render_audit
Result: pass
Evidence: audit complete, including 32 placements, 25 group, 6 seat and 3 replay observations.
Scope: Authored desktop workloads.
Command: cargo test --offline --locked --features graphical,test-support --example render_audit
Result: pass
Evidence: 10 passed.
Scope: Example unit tests.
