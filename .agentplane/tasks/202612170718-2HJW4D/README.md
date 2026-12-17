---
id: "202612170718-2HJW4D"
title: "Keep the retained battlefield through scene changes"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612170718-FTMJ02"
  - "202612170718-PFA85V"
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
  updated_at: "2026-12-17T07:18:41.953Z"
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
    at: "2026-12-17T08:00:27.178Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T08:00:27.178Z"
doc_updated_by: "CODER"
description: "Refactoring 04 block 05. Route entry, panel, pause, restoration, ceremony and fade through one battlefield presentation path with exact Software Classic recovery."
sections:
  Summary: "Refactoring 04 block 05. Route entry, panel, pause, restoration, ceremony and fade through one battlefield presentation path with exact Software Classic recovery."
  Scope: "host battlefield presentation, entry, pause, production, campaign results, fallback and associated regression tests. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit."
  Plan: "Exercise victory, defeat, entry, panel and pause round trips, first/restored/last scene, every fade step and hold, and read-only recovery on Software Classic. Verify extent and backend separately."
  Verify Steps: |-
    Exercise victory, defeat, entry, panel and pause round trips, first/restored/last scene, every fade step and hold, and read-only recovery on Software Classic. Verify extent and backend separately.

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

Refactoring 04 block 05. Route entry, panel, pause, restoration, ceremony and fade through one battlefield presentation path with exact Software Classic recovery.

## Scope

host battlefield presentation, entry, pause, production, campaign results, fallback and associated regression tests. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit.

## Plan

Exercise victory, defeat, entry, panel and pause round trips, first/restored/last scene, every fade step and hold, and read-only recovery on Software Classic. Verify extent and backend separately.

## Verify Steps

Exercise victory, defeat, entry, panel and pause round trips, first/restored/last scene, every fade step and hold, and read-only recovery on Software Classic. Verify extent and backend separately.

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
