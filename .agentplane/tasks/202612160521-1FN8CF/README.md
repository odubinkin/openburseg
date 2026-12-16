---
id: "202612160521-1FN8CF"
title: "Improve battlefield and pause fade responsiveness"
status: "DOING"
priority: "high"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612160441-7BN7BV"
  - "202612160441-WPMJQG"
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T05:22:11.859Z"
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
    at: "2026-12-16T05:22:12.684Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T05:22:12.684Z"
doc_updated_by: "CODER"
description: "Reduce repeated per-pixel terrain lookup and avoid rasterizing intermediate settings fade observations. Shorten the settings palette transition while preserving fixed simulation ticks and audio dispatch."
sections:
  Summary: "Address reported slow battlefield pace and sluggish official Settings fade."
  Scope: "Battlefield compositor, Settings opening in the host, presentation and host tests. Use synthetic fixtures for new tests. Preserve pause input, ordered sounds, and the fixed world step."
  Plan: "Reduce terrain raster work and pace Settings palette steps independently of the actor clock."
  Verify Steps: |-
    1. Compare the existing synthetic mission replay timings before and after the change and verify pixel equality across clipped, shrouded and animated terrain.
    2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Confirm the Settings fade dispatches sound, suspends mission work and reports missing art.
    3. Run python3 tools/build_web.py, node --test web/audio.test.cjs and the Chromium smoke test.
    4. Run git diff --check and confirm only source and synthetic test artifacts are included.
  Verification: "Pending."
  Rollback Plan: "Revert this task implementation and rerun the full suite."
  Findings: "User reported sluggish Settings fade and slightly slower perceived mission pace."
id_source: "generated"
---
## Summary

Address reported slow battlefield pace and sluggish official Settings fade.

## Scope

Battlefield compositor, Settings opening in the host, presentation and host tests. Use synthetic fixtures for new tests. Preserve pause input, ordered sounds, and the fixed world step.

## Plan

Reduce terrain raster work and pace Settings palette steps independently of the actor clock.

## Verify Steps

1. Compare the existing synthetic mission replay timings before and after the change and verify pixel equality across clipped, shrouded and animated terrain.
2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Confirm the Settings fade dispatches sound, suspends mission work and reports missing art.
3. Run python3 tools/build_web.py, node --test web/audio.test.cjs and the Chromium smoke test.
4. Run git diff --check and confirm only source and synthetic test artifacts are included.

## Verification

Pending.

## Rollback Plan

Revert this task implementation and rerun the full suite.

## Findings

User reported sluggish Settings fade and slightly slower perceived mission pace.
