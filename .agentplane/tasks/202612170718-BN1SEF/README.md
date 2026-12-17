---
id: "202612170718-BN1SEF"
title: "Prove state and animation conformance on both maps"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612170718-2HJW4D"
  - "202612170718-FTMJ02"
  - "202612170718-PFA85V"
  - "202612170718-YRK4K3"
tags:
  - "code"
verify:
  - "cargo run --locked --offline --release --features graphical,test-support --example render_audit"
  - "cargo test --locked --offline --features graphical,test-support --example render_audit"
  - "cargo test --locked --offline -p openburseg --lib presentation::live::"
  - "cargo test --locked --offline -p openburseg --lib scheduler::replay_tests"
  - "git diff --check"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T07:18:42.298Z"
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
    at: "2026-12-17T08:14:53.310Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T08:14:53.310Z"
doc_updated_by: "CODER"
description: "Refactoring 04 block 06. Cover the specified unit, effect, terrain, building, selection, HUD, radar and scene lifetimes with actual occurrence counters and sampling checks."
sections:
  Summary: "Refactoring 04 block 06. Cover the specified unit, effect, terrain, building, selection, HUD, radar and scene lifetimes with actual occurrence counters and sampling checks."
  Scope: "independent synthetic fixtures, host and presentation tests, desktop and browser audit paths, and implementation fixes revealed by coverage. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit."
  Plan: "Fail the audit on missing occurrences in the section 06 matrix. Require complete loops and one-shot lifetimes, idle repeats, both map sizes, edge clips, priorities and missing tiles. Check independent fractional and effect sampling."
  Verify Steps: |-
    Fail the audit on missing occurrences in the section 06 matrix. Require complete loops and one-shot lifetimes, idle repeats, both map sizes, edge clips, priorities and missing tiles. Check independent fractional and effect sampling.

    - `cargo test --locked --offline -p openburseg --lib scheduler::replay_tests`
    - `cargo test --locked --offline -p openburseg --lib presentation::live::`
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

Refactoring 04 block 06. Cover the specified unit, effect, terrain, building, selection, HUD, radar and scene lifetimes with actual occurrence counters and sampling checks.

## Scope

independent synthetic fixtures, host and presentation tests, desktop and browser audit paths, and implementation fixes revealed by coverage. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit.

## Plan

Fail the audit on missing occurrences in the section 06 matrix. Require complete loops and one-shot lifetimes, idle repeats, both map sizes, edge clips, priorities and missing tiles. Check independent fractional and effect sampling.

## Verify Steps

Fail the audit on missing occurrences in the section 06 matrix. Require complete loops and one-shot lifetimes, idle repeats, both map sizes, edge clips, priorities and missing tiles. Check independent fractional and effect sampling.

- `cargo test --locked --offline -p openburseg --lib scheduler::replay_tests`
- `cargo test --locked --offline -p openburseg --lib presentation::live::`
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
