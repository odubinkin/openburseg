---
id: "202612160545-YT6WZJ"
title: "Remove prolonged black waits when returning from menus"
status: "DOING"
priority: "high"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612160441-804MC9"
  - "202612160521-1FN8CF"
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T05:46:18.914Z"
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
    at: "2026-12-16T05:46:21.878Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T05:46:21.878Z"
doc_updated_by: "CODER"
description: "Replace historical asset-transfer waits with in-memory battlefield publication and use the short fade for in-mission menu exits."
sections:
  Summary: "Remove the long black pause when returning to the battlefield from Settings, product, or Starport menus."
  Scope: "Mission return publication, transition pacing in Settings and panel hosts, and corresponding game and browser checks. Keep asset preparation, sounds, saved input passes and mission actors intact."
  Plan: "Remove elapsed waits for decoded battlefield resources and verify a timely return from menus."
  Verify Steps: |-
    1. Run targeted native Settings, production and Starport return tests and synthetic retained-callback tests. Expect a prompt visible return and no interrupted actor replay.
    2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures.
    3. Run the offline WASM build, node --test web/audio.test.cjs, and the Chromium smoke test. Expect gameplay to resume and FM/PCM audio to remain present.
    4. Run git diff --check and the source checker. Verify that no proprietary data is in the patch.
  Verification: "Pending."
  Rollback Plan: "Revert the menu return implementation commit and rerun the full suite."
  Findings: "Existing return logic schedules one black display interval per resident atlas and terrain asset chunk. The data are already decoded when the menu opens."
id_source: "generated"
---
## Summary

Remove the long black pause when returning to the battlefield from Settings, product, or Starport menus.

## Scope

Mission return publication, transition pacing in Settings and panel hosts, and corresponding game and browser checks. Keep asset preparation, sounds, saved input passes and mission actors intact.

## Plan

Remove elapsed waits for decoded battlefield resources and verify a timely return from menus.

## Verify Steps

1. Run targeted native Settings, production and Starport return tests and synthetic retained-callback tests. Expect a prompt visible return and no interrupted actor replay.
2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures.
3. Run the offline WASM build, node --test web/audio.test.cjs, and the Chromium smoke test. Expect gameplay to resume and FM/PCM audio to remain present.
4. Run git diff --check and the source checker. Verify that no proprietary data is in the patch.

## Verification

Pending.

## Rollback Plan

Revert the menu return implementation commit and rerun the full suite.

## Findings

Existing return logic schedules one black display interval per resident atlas and terrain asset chunk. The data are already decoded when the menu opens.
