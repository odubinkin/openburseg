---
id: "202612160441-AKSQJD"
title: "Eliminate nested team world snapshots"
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
  updated_at: "2026-12-16T04:45:25.665Z"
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
    at: "2026-12-16T04:45:26.290Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T04:45:26.290Z"
doc_updated_by: "CODER"
description: "Run team scripts inside the scheduler transaction while keeping the standalone transactional API and callback state exchange."
sections:
  Summary: "Run team scripts inside the scheduler transaction while keeping the standalone transactional API and callback state exchange."
  Scope: "src/world/teams.rs and src/world/scheduler. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Run team scripts inside the scheduler transaction while keeping the standalone transactional API and callback state exchange."
  Verify Steps: |-
    1. Run cargo test --offline --locked --lib world::scheduler; cargo test --offline --locked --lib world::teams. Check the acceptance behavior in Summary using synthetic data.
    2. Run git diff --check and review the scoped changes for extracted or ROM data.
  Verification: "Pending implementation."
  Rollback Plan: "Revert the implementation commit for this task and rerun the affected verification."
  Findings: "Pending implementation."
id_source: "generated"
---
## Summary

Run team scripts inside the scheduler transaction while keeping the standalone transactional API and callback state exchange.

## Scope

src/world/teams.rs and src/world/scheduler. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Run team scripts inside the scheduler transaction while keeping the standalone transactional API and callback state exchange.

## Verify Steps

1. Run cargo test --offline --locked --lib world::scheduler; cargo test --offline --locked --lib world::teams. Check the acceptance behavior in Summary using synthetic data.
2. Run git diff --check and review the scoped changes for extracted or ROM data.

## Verification

Pending implementation.

## Rollback Plan

Revert the implementation commit for this task and rerun the affected verification.

## Findings

Pending implementation.
