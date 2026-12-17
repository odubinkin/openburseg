---
id: "202612170718-ERHRS6"
title: "Build the three-path battlefield comparison"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "cargo run --locked --offline --release --features graphical,test-support --example render_audit"
  - "cargo test --locked --offline --features graphical,test-support --example render_audit"
  - "cargo test --locked --offline -p openburseg --lib scheduler::replay_tests"
  - "git diff --check"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T07:18:41.043Z"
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
    at: "2026-12-17T07:18:47.762Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T07:18:47.762Z"
doc_updated_by: "CODER"
description: "Refactoring 04 block 01. Pin publications across independent Classic and Extended histories and exercise the software and GPU oracles, transition coverage counters and mutation detection."
sections:
  Summary: "Refactoring 04 block 01. Pin publications across independent Classic and Extended histories and exercise the software and GPU oracles, transition coverage counters and mutation detection."
  Scope: "examples/render_audit.rs and examples/render_audit, test-support scheduler and independent software reference, rendering audit docs and public provenance inventory. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit."
  Plan: "Require 120 observations from both histories with actual scroll, panel, in-memory restore and reload. Compare logical camera, display tick, events and replay. Compare Classic RGBA and unfiltered aligned world pixels and HUD. Test mutations for omission, phase shift, tile priority, camera origin and an extra stale tile. Record justified radar and terrain baseline changes separately."
  Verify Steps: |-
    Require 120 observations from both histories with actual scroll, panel, in-memory restore and reload. Compare logical camera, display tick, events and replay. Compare Classic RGBA and unfiltered aligned world pixels and HUD. Test mutations for omission, phase shift, tile priority, camera origin and an extra stale tile. Record justified radar and terrain baseline changes separately.

    - `cargo test --locked --offline -p openburseg --lib scheduler::replay_tests`
    - `cargo test --locked --offline --features graphical,test-support --example render_audit`
    - `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
    - `python3 -B tools/provenance.py public`
    - `git diff --check`
  Verification: "Pending execution."
  Rollback Plan: "Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files."
  Findings: "Pending verification."
id_source: "generated"
---
## Summary

Refactoring 04 block 01. Pin publications across independent Classic and Extended histories and exercise the software and GPU oracles, transition coverage counters and mutation detection.

## Scope

examples/render_audit.rs and examples/render_audit, test-support scheduler and independent software reference, rendering audit docs and public provenance inventory. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit.

## Plan

Require 120 observations from both histories with actual scroll, panel, in-memory restore and reload. Compare logical camera, display tick, events and replay. Compare Classic RGBA and unfiltered aligned world pixels and HUD. Test mutations for omission, phase shift, tile priority, camera origin and an extra stale tile. Record justified radar and terrain baseline changes separately.

## Verify Steps

Require 120 observations from both histories with actual scroll, panel, in-memory restore and reload. Compare logical camera, display tick, events and replay. Compare Classic RGBA and unfiltered aligned world pixels and HUD. Test mutations for omission, phase shift, tile priority, camera origin and an extra stale tile. Record justified radar and terrain baseline changes separately.

- `cargo test --locked --offline -p openburseg --lib scheduler::replay_tests`
- `cargo test --locked --offline --features graphical,test-support --example render_audit`
- `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
- `python3 -B tools/provenance.py public`
- `git diff --check`

## Verification

Pending execution.

## Rollback Plan

Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files.

## Findings

Pending verification.
