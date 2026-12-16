---
id: "202612160441-7BN7BV"
title: "Reuse unchanged battlefield raster and texture"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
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
  updated_at: "2026-12-16T04:47:22.913Z"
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
    at: "2026-12-16T04:47:23.541Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T04:47:23.541Z"
doc_updated_by: "CODER"
description: "Reuse raster scratch and invalidate cached output when the actual displayed publication or texture changes."
sections:
  Summary: "Reuse raster scratch and invalidate cached output when the actual displayed publication or texture changes."
  Scope: "src/presentation/live and src/bin/host. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Reuse raster scratch and invalidate cached output when the actual displayed publication or texture changes."
  Verify Steps: |-
    1. Run cargo test --offline --locked --lib presentation::live; cargo test --offline --locked -p openburseg --features graphical --bin openburseg. Check the acceptance behavior in Summary using synthetic data.
    2. Run git diff --check and review the scoped changes for extracted or ROM data.
  Verification: "Pending implementation."
  Rollback Plan: "Revert the implementation commit for this task and rerun the affected verification."
  Findings: "Pending implementation."
id_source: "generated"
---
## Summary

Reuse raster scratch and invalidate cached output when the actual displayed publication or texture changes.

## Scope

src/presentation/live and src/bin/host. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Reuse raster scratch and invalidate cached output when the actual displayed publication or texture changes.

## Verify Steps

1. Run cargo test --offline --locked --lib presentation::live; cargo test --offline --locked -p openburseg --features graphical --bin openburseg. Check the acceptance behavior in Summary using synthetic data.
2. Run git diff --check and review the scoped changes for extracted or ROM data.

## Verification

Pending implementation.

## Rollback Plan

Revert the implementation commit for this task and rerun the affected verification.

## Findings

Pending implementation.
