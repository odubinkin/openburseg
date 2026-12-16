---
id: "202612160441-V0Q0SP"
title: "Buffer browser audio off the rendering thread"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 6
origin:
  system: "manual"
depends_on:
  - "202612160441-5RRVMF"
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T04:55:05.801Z"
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
    at: "2026-12-16T04:55:06.432Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T05:02:24.161Z"
doc_updated_by: "CODER"
description: "Feed variable output blocks to a worklet, maintain bounded buffering, reset safety, and all sound cues."
sections:
  Summary: "Feed variable output blocks to a worklet, maintain bounded buffering, reset safety, and all sound cues."
  Scope: "web, web audio bridge and web test/build tools. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Feed variable output blocks to a worklet, maintain bounded buffering, reset safety, and all sound cues."
  Verify Steps: |-
    1. Run node --test web/audio.test.cjs; cargo check --offline --locked --target wasm32-unknown-unknown --features graphical. Verify the behavior in Summary using synthetic cases where available.
    2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
    3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
    4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.
  Verification: "Pending implementation."
  Rollback Plan: "Revert the implementation commit for this task and rerun the affected verification."
  Findings: "Pending implementation."
id_source: "generated"
---
## Summary

Feed variable output blocks to a worklet, maintain bounded buffering, reset safety, and all sound cues.

## Scope

web, web audio bridge and web test/build tools. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Feed variable output blocks to a worklet, maintain bounded buffering, reset safety, and all sound cues.

## Verify Steps

1. Run node --test web/audio.test.cjs; cargo check --offline --locked --target wasm32-unknown-unknown --features graphical. Verify the behavior in Summary using synthetic cases where available.
2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.

## Verification

Pending implementation.

## Rollback Plan

Revert the implementation commit for this task and rerun the affected verification.

## Findings

Pending implementation.
