---
id: "202612160441-AFMMB3"
title: "Decouple host resolution from the mission viewport"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 6
origin:
  system: "manual"
depends_on:
  - "202612160441-7BN7BV"
  - "202612160441-804MC9"
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T05:17:04.015Z"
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
    at: "2026-12-16T05:17:07.559Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T05:17:07.559Z"
doc_updated_by: "CODER"
description: "Use host dimensions for scaling and pointer normalization while preserving script visibility and input geometry."
sections:
  Summary: "Use host dimensions for scaling and pointer normalization while preserving script visibility and input geometry."
  Scope: "src/bin/host and canvas projection tests. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Use host dimensions for scaling and pointer normalization while preserving script visibility and input geometry."
  Verify Steps: |-
    1. Run cargo test --offline --locked -p openburseg --features graphical --bin openburseg. Verify the behavior in Summary using synthetic cases where available.
    2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
    3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
    4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.
  Verification: "Pending implementation."
  Rollback Plan: "Revert the implementation commit for this task and rerun the affected verification."
  Findings: "Pending implementation."
id_source: "generated"
---
## Summary

Use host dimensions for scaling and pointer normalization while preserving script visibility and input geometry.

## Scope

src/bin/host and canvas projection tests. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Use host dimensions for scaling and pointer normalization while preserving script visibility and input geometry.

## Verify Steps

1. Run cargo test --offline --locked -p openburseg --features graphical --bin openburseg. Verify the behavior in Summary using synthetic cases where available.
2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.

## Verification

Pending implementation.

## Rollback Plan

Revert the implementation commit for this task and rerun the affected verification.

## Findings

Pending implementation.
