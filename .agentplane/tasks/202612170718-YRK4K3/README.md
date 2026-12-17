---
id: "202612170718-YRK4K3"
title: "Publish coherent terrain across the whole view"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612170718-ERHRS6"
tags:
  - "code"
verify:
  - "cargo run --locked --offline --release --features graphical,test-support --example render_audit"
  - "cargo test --locked --offline -p openburseg --lib presentation::live::"
  - "cargo test --locked --offline -p openburseg --lib scheduler::replay_tests"
  - "git diff --check"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T07:18:41.494Z"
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
    at: "2026-12-17T07:41:04.603Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T07:41:04.603Z"
doc_updated_by: "CODER"
description: "Refactoring 04 block 03. Reproduce boundary differences, resolve current terrain in a single immutable snapshot and retire scrolling-dependent paint while preserving timed effects and simulation."
sections:
  Summary: "Refactoring 04 block 03. Reproduce boundary differences, resolve current terrain in a single immutable snapshot and retire scrolling-dependent paint while preserving timed effects and simulation."
  Scope: "battlefield terrain publication and mask resolution, current map display events and their tests, relevant semantic replay and audit assertions. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit."
  Plan: "Compare cell, priority and composed results across all viewport edges, before and after restore and with cold or warmed observation. Cover shroud, restoration, impact expiry, ownership and periodic image timing. Confirm that simulation replay fields are unchanged."
  Verify Steps: |-
    Compare cell, priority and composed results across all viewport edges, before and after restore and with cold or warmed observation. Cover shroud, restoration, impact expiry, ownership and periodic image timing. Confirm that simulation replay fields are unchanged.

    - `cargo test --locked --offline -p openburseg --lib presentation::live::`
    - `cargo test --locked --offline -p openburseg --lib scheduler::replay_tests`
    - `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
    - `python3 -B tools/provenance.py public`
    - `git diff --check`
  Verification: "Pending execution."
  Rollback Plan: "Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files."
  Findings: "Pending verification."
id_source: "generated"
---
## Summary

Refactoring 04 block 03. Reproduce boundary differences, resolve current terrain in a single immutable snapshot and retire scrolling-dependent paint while preserving timed effects and simulation.

## Scope

battlefield terrain publication and mask resolution, current map display events and their tests, relevant semantic replay and audit assertions. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit.

## Plan

Compare cell, priority and composed results across all viewport edges, before and after restore and with cold or warmed observation. Cover shroud, restoration, impact expiry, ownership and periodic image timing. Confirm that simulation replay fields are unchanged.

## Verify Steps

Compare cell, priority and composed results across all viewport edges, before and after restore and with cold or warmed observation. Cover shroud, restoration, impact expiry, ownership and periodic image timing. Confirm that simulation replay fields are unchanged.

- `cargo test --locked --offline -p openburseg --lib presentation::live::`
- `cargo test --locked --offline -p openburseg --lib scheduler::replay_tests`
- `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
- `python3 -B tools/provenance.py public`
- `git diff --check`

## Verification

Pending execution.

## Rollback Plan

Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files.

## Findings

Pending verification.
