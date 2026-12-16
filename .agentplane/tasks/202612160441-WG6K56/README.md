---
id: "202612160441-WG6K56"
title: "Share complete graphic updates across publications"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 6
origin:
  system: "manual"
depends_on:
  - "202612160441-7BN7BV"
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T05:04:02.712Z"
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
    at: "2026-12-16T05:04:03.343Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T05:04:03.343Z"
doc_updated_by: "CODER"
description: "Share immutable replacements, preserve isolated patches and ensure all live animations, UI updates and effects can publish."
sections:
  Summary: "Share immutable replacements, preserve isolated patches and ensure all live animations, UI updates and effects can publish."
  Scope: "src/presentation/live and sprite assets. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Share immutable replacements, preserve isolated patches and ensure all live animations, UI updates and effects can publish."
  Verify Steps: |-
    1. Run cargo test --offline --locked --lib presentation::live. Verify the behavior in Summary using synthetic cases where available.
    2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
    3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
    4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.
  Verification: "Pending implementation."
  Rollback Plan: "Revert the implementation commit for this task and rerun the affected verification."
  Findings: "Pending implementation."
id_source: "generated"
---
## Summary

Share immutable replacements, preserve isolated patches and ensure all live animations, UI updates and effects can publish.

## Scope

src/presentation/live and sprite assets. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Share immutable replacements, preserve isolated patches and ensure all live animations, UI updates and effects can publish.

## Verify Steps

1. Run cargo test --offline --locked --lib presentation::live. Verify the behavior in Summary using synthetic cases where available.
2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.

## Verification

Pending implementation.

## Rollback Plan

Revert the implementation commit for this task and rerun the affected verification.

## Findings

Pending implementation.
