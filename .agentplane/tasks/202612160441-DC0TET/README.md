---
id: "202612160441-DC0TET"
title: "Remove mission and modal descriptor capacity"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 6
origin:
  system: "manual"
depends_on:
  - "202612160441-804MC9"
  - "202612160441-FVZN1E"
  - "202612160441-WG6K56"
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T05:12:43.855Z"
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
    at: "2026-12-16T05:12:44.505Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T05:12:44.505Z"
doc_updated_by: "CODER"
description: "Allow every eligible logical object to render, preserve order and gameplay while exercising overflow and effects."
sections:
  Summary: "Allow every eligible logical object to render, preserve order and gameplay while exercising overflow and effects."
  Scope: "src/world/map, src/presentation/live and tests. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Allow every eligible logical object to render, preserve order and gameplay while exercising overflow and effects."
  Verify Steps: |-
    1. Run cargo test --offline --locked --lib world::map; cargo test --offline --locked --lib presentation::live. Verify the behavior in Summary using synthetic cases where available.
    2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
    3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
    4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.
  Verification: "Pending implementation."
  Rollback Plan: "Revert the implementation commit for this task and rerun the affected verification."
  Findings: "Pending implementation."
id_source: "generated"
---
## Summary

Allow every eligible logical object to render, preserve order and gameplay while exercising overflow and effects.

## Scope

src/world/map, src/presentation/live and tests. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Allow every eligible logical object to render, preserve order and gameplay while exercising overflow and effects.

## Verify Steps

1. Run cargo test --offline --locked --lib world::map; cargo test --offline --locked --lib presentation::live. Verify the behavior in Summary using synthetic cases where available.
2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.

## Verification

Pending implementation.

## Rollback Plan

Revert the implementation commit for this task and rerun the affected verification.

## Findings

Pending implementation.
