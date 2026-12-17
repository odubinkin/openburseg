---
id: "202612170718-PFA85V"
title: "Unify battlefield radar and retire its sprite"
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
  - "cargo test --locked --offline --features graphical,test-support"
  - "cargo test --locked --offline --workspace"
  - "cargo test --locked --offline -p openburseg --lib presentation::live::"
  - "git diff --check"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T07:18:41.268Z"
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
    at: "2026-12-17T07:27:01.109Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T07:27:01.109Z"
doc_updated_by: "CODER"
description: "Refactoring 04 block 02. Share clipped radar spans, colors and hit conversion. Retire the old cursor export and requirement with old and new pack compatibility."
sections:
  Summary: "Refactoring 04 block 02. Share clipped radar spans, colors and hit conversion. Retire the old cursor export and requirement with old and new pack compatibility."
  Scope: "battlefield presentation, host HUD and recovery, radar loader/extractor, pack path requirements, synthetic fixtures, relevant replay and audit assertions. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit."
  Plan: "Require one clipped outline when visible and none when hidden. Verify independent camera, pointer, HUD scale and zoom, bounds, fractional DPI and fade recovery. Verify old and new local pack layouts with authored resources and rejection of unrelated missing resources."
  Verify Steps: |-
    Require one clipped outline when visible and none when hidden. Verify independent camera, pointer, HUD scale and zoom, bounds, fractional DPI and fade recovery. Verify old and new local pack layouts with authored resources and rejection of unrelated missing resources.

    - `cargo test --locked --offline -p openburseg --lib presentation::live::`
    - `cargo test --locked --offline --features graphical,test-support`
    - `cargo test --locked --offline --workspace`
    - `python3 -B tools/provenance.py public`
    - `git diff --check`
  Verification: "Pending execution."
  Rollback Plan: "Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files."
  Findings: "Pending verification."
id_source: "generated"
---
## Summary

Refactoring 04 block 02. Share clipped radar spans, colors and hit conversion. Retire the old cursor export and requirement with old and new pack compatibility.

## Scope

battlefield presentation, host HUD and recovery, radar loader/extractor, pack path requirements, synthetic fixtures, relevant replay and audit assertions. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit.

## Plan

Require one clipped outline when visible and none when hidden. Verify independent camera, pointer, HUD scale and zoom, bounds, fractional DPI and fade recovery. Verify old and new local pack layouts with authored resources and rejection of unrelated missing resources.

## Verify Steps

Require one clipped outline when visible and none when hidden. Verify independent camera, pointer, HUD scale and zoom, bounds, fractional DPI and fade recovery. Verify old and new local pack layouts with authored resources and rejection of unrelated missing resources.

- `cargo test --locked --offline -p openburseg --lib presentation::live::`
- `cargo test --locked --offline --features graphical,test-support`
- `cargo test --locked --offline --workspace`
- `python3 -B tools/provenance.py public`
- `git diff --check`

## Verification

Pending execution.

## Rollback Plan

Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files.

## Findings

Pending verification.
