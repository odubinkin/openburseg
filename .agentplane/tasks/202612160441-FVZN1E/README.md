---
id: "202612160441-FVZN1E"
title: "Remove piece and congestion display limits"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612160441-7BN7BV"
  - "202612160441-E1SESV"
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T04:50:38.538Z"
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
    at: "2026-12-16T04:50:39.156Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T04:50:39.156Z"
doc_updated_by: "CODER"
description: "Render beyond 80 pieces and eliminate hardware congestion suppression while preserving effects, pulses and UI priority."
sections:
  Summary: "Render beyond 80 pieces and eliminate hardware congestion suppression while preserving effects, pulses and UI priority."
  Scope: "src/presentation/live and tests. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Render beyond 80 pieces and eliminate hardware congestion suppression while preserving effects, pulses and UI priority."
  Verify Steps: |-
    1. Run cargo test --offline --locked --lib presentation::live. Check the acceptance behavior in Summary using synthetic data.
    2. Run git diff --check and review the scoped changes for extracted or ROM data.
  Verification: "Pending implementation."
  Rollback Plan: "Revert the implementation commit for this task and rerun the affected verification."
  Findings: "Pending implementation."
id_source: "generated"
---
## Summary

Render beyond 80 pieces and eliminate hardware congestion suppression while preserving effects, pulses and UI priority.

## Scope

src/presentation/live and tests. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Render beyond 80 pieces and eliminate hardware congestion suppression while preserving effects, pulses and UI priority.

## Verify Steps

1. Run cargo test --offline --locked --lib presentation::live. Check the acceptance behavior in Summary using synthetic data.
2. Run git diff --check and review the scoped changes for extracted or ROM data.

## Verification

Pending implementation.

## Rollback Plan

Revert the implementation commit for this task and rerun the affected verification.

## Findings

Pending implementation.
