---
id: "202612160441-5RRVMF"
title: "Create a synthetic mission replay baseline"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T04:41:43.251Z"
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
    at: "2026-12-16T04:41:46.559Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T04:41:46.559Z"
doc_updated_by: "CODER"
description: "Add deterministic synthetic inputs and trace checkpoints, frame and audio observations, and a reusable measurement path."
sections:
  Summary: "Add deterministic synthetic inputs and trace checkpoints, frame and audio observations, and a reusable measurement path."
  Scope: "src/world/scheduler and synthetic fixtures. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Add deterministic synthetic inputs and trace checkpoints, frame and audio observations, and a reusable measurement path."
  Verify Steps: |-
    1. Run cargo test --offline --locked --lib synthetic_mission_replay. Check the acceptance behavior in Summary using synthetic data.
    2. Run git diff --check and review the scoped changes for extracted or ROM data.
  Verification: "Pending implementation."
  Rollback Plan: "Revert the implementation commit for this task and rerun the affected verification."
  Findings: "Pending implementation."
id_source: "generated"
---
## Summary

Add deterministic synthetic inputs and trace checkpoints, frame and audio observations, and a reusable measurement path.

## Scope

src/world/scheduler and synthetic fixtures. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Add deterministic synthetic inputs and trace checkpoints, frame and audio observations, and a reusable measurement path.

## Verify Steps

1. Run cargo test --offline --locked --lib synthetic_mission_replay. Check the acceptance behavior in Summary using synthetic data.
2. Run git diff --check and review the scoped changes for extracted or ROM data.

## Verification

Pending implementation.

## Rollback Plan

Revert the implementation commit for this task and rerun the affected verification.

## Findings

Pending implementation.
