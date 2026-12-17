---
id: "202612170718-FTMJ02"
title: "Pair projection and input with the displayed observation"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612170718-ERHRS6"
  - "202612170718-YRK4K3"
tags:
  - "code"
verify:
  - "cargo run --locked --offline --release --features graphical,test-support --example render_audit"
  - "cargo test --locked --offline --features graphical,test-support"
  - "git diff --check"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T07:18:41.723Z"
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
    at: "2026-12-17T07:51:26.135Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T07:51:26.135Z"
doc_updated_by: "CODER"
description: "Refactoring 04 block 04. Latch input against the displayed projection and derive capture and redraw from the published camera and region, including resize and restoration."
sections:
  Summary: "Refactoring 04 block 04. Latch input against the displayed projection and derive capture and redraw from the published camera and region, including resize and restoration."
  Scope: "battlefield publication, view math, host input and projection, mission entry and save restore, synthetic replay and audit checks. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit."
  Plan: "Check pan, reversal, edge scroll, radar jump, shake, multiple ticks, idle, zoom, resize and region restore against the presented publication. Verify placement validity and cell are paired and picking uses the last displayed view."
  Verify Steps: |-
    Check pan, reversal, edge scroll, radar jump, shake, multiple ticks, idle, zoom, resize and region restore against the presented publication. Verify placement validity and cell are paired and picking uses the last displayed view.

    - `cargo test --locked --offline --features graphical,test-support`
    - `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
    - `python3 -B tools/provenance.py public`
    - `git diff --check`
  Verification: "Pending execution."
  Rollback Plan: "Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files."
  Findings: "Pending verification."
id_source: "generated"
---
## Summary

Refactoring 04 block 04. Latch input against the displayed projection and derive capture and redraw from the published camera and region, including resize and restoration.

## Scope

battlefield publication, view math, host input and projection, mission entry and save restore, synthetic replay and audit checks. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit.

## Plan

Check pan, reversal, edge scroll, radar jump, shake, multiple ticks, idle, zoom, resize and region restore against the presented publication. Verify placement validity and cell are paired and picking uses the last displayed view.

## Verify Steps

Check pan, reversal, edge scroll, radar jump, shake, multiple ticks, idle, zoom, resize and region restore against the presented publication. Verify placement validity and cell are paired and picking uses the last displayed view.

- `cargo test --locked --offline --features graphical,test-support`
- `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
- `python3 -B tools/provenance.py public`
- `git diff --check`

## Verification

Pending execution.

## Rollback Plan

Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files.

## Findings

Pending verification.
