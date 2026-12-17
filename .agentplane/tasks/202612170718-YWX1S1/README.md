---
id: "202612170718-YWX1S1"
title: "Measure and validate battlefield rendering costs"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612170718-BN1SEF"
tags:
  - "code"
verify:
  - "cargo run --locked --offline --release --features graphical,test-support --example render_audit"
  - "cargo test --locked --offline --features graphical,test-support --example render_audit"
  - "git diff --check"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T07:18:42.530Z"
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
    at: "2026-12-17T08:31:17.851Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T08:31:17.851Z"
doc_updated_by: "CODER"
description: "Refactoring 04 block 07. Instrument corrected workloads, evaluate candidate improvements in repeated warmed runs, and retain only changes with validated output and benefit."
sections:
  Summary: "Refactoring 04 block 07. Instrument corrected workloads, evaluate candidate improvements in repeated warmed runs, and retain only changes with validated output and benefit."
  Scope: "rendering instrumentation, terrain and layered device rendering, publication and radar allocation costs, target budgets and audit report. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit."
  Plan: "Measure three warmed runs per workload using identical configuration. Track layer submissions, visits, allocations, uploads, frame intervals and peak surfaces. Compare incremental outputs with forced rebuild and document retain or decline decisions."
  Verify Steps: |-
    Measure three warmed runs per workload using identical configuration. Track layer submissions, visits, allocations, uploads, frame intervals and peak surfaces. Compare incremental outputs with forced rebuild and document retain or decline decisions.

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

Refactoring 04 block 07. Instrument corrected workloads, evaluate candidate improvements in repeated warmed runs, and retain only changes with validated output and benefit.

## Scope

rendering instrumentation, terrain and layered device rendering, publication and radar allocation costs, target budgets and audit report. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit.

## Plan

Measure three warmed runs per workload using identical configuration. Track layer submissions, visits, allocations, uploads, frame intervals and peak surfaces. Compare incremental outputs with forced rebuild and document retain or decline decisions.

## Verify Steps

Measure three warmed runs per workload using identical configuration. Track layer submissions, visits, allocations, uploads, frame intervals and peak surfaces. Compare incremental outputs with forced rebuild and document retain or decline decisions.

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
