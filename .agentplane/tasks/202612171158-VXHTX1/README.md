---
id: "202612171158-VXHTX1"
title: "Apply Extended effects across game menus"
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
  - "Cargo graphical tests, production builds and public provenance"
  - "Synthetic macOS and Chromium frame audit for pause, startup and production menus"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T11:58:50.613Z"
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
    at: "2026-12-17T11:58:57.846Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T11:58:57.846Z"
doc_updated_by: "CODER"
description: "Apply the configured Extended Pixel Filter and Display Effect across fixed-aspect interactive menus, including pause, startup menus and production panels, while preserving Classic output and ROM-free verification."
sections:
  Summary: "Apply the selected Extended Pixel Filter and Display Effect throughout the game, including menus, production panels, dialogues and cutscenes."
  Scope: "Use the active display mode for all fixed-aspect host presentations, including startup, modal screens and fades. Preserve Classic sampling, final cursor ordering, fallback, simulation and preferences. Verify with synthetic data."
  Plan: "Select the same session-wide output effects for every host screen, reuse the drawable display stage across startup and gameplay, and check the resulting frames and transitions with synthetic readbacks."
  Verify Steps: |-
    1. Run `CARGO_NET_OFFLINE=true cargo test --locked --all-targets --features graphical,test-support`.
    2. Run the native and Chromium render audits. Check startup, pause, production, dialogue, and cutscene frames, unchanged retained frames, fade publications, and Classic mode isolation.
    3. Build the macOS and WASM production hosts offline. Run `python3 -B tools/provenance.py public` and review the implementation diff.
  Verification: ""
  Rollback Plan: "Revert the scoped implementation commit to restore the previous fixed-aspect effect selection. Saved preferences and missions need no migration."
id_source: "generated"
---
## Summary

Apply the selected Extended Pixel Filter and Display Effect throughout the game, including menus, production panels, dialogues and cutscenes.

## Scope

Use the active display mode for all fixed-aspect host presentations, including startup, modal screens and fades. Preserve Classic sampling, final cursor ordering, fallback, simulation and preferences. Verify with synthetic data.

## Plan

Select the same session-wide output effects for every host screen, reuse the drawable display stage across startup and gameplay, and check the resulting frames and transitions with synthetic readbacks.

## Verify Steps

1. Run `CARGO_NET_OFFLINE=true cargo test --locked --all-targets --features graphical,test-support`.
2. Run the native and Chromium render audits. Check startup, pause, production, dialogue, and cutscene frames, unchanged retained frames, fade publications, and Classic mode isolation.
3. Build the macOS and WASM production hosts offline. Run `python3 -B tools/provenance.py public` and review the implementation diff.

## Verification


## Rollback Plan

Revert the scoped implementation commit to restore the previous fixed-aspect effect selection. Saved preferences and missions need no migration.
