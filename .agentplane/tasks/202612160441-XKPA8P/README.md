---
id: "202612160441-XKPA8P"
title: "Avoid copying in-memory assets at startup"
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
  updated_at: "2026-12-16T04:52:47.318Z"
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
    at: "2026-12-16T04:52:47.960Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T04:52:47.960Z"
doc_updated_by: "CODER"
description: "Borrow memory pack payloads and keep eager validation and diagnostics."
sections:
  Summary: "Borrow memory pack payloads and keep eager validation and diagnostics."
  Scope: "src/assets.rs and asset decoding callers. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Borrow memory pack payloads and keep eager validation and diagnostics."
  Verify Steps: |-
    1. Run cargo test --offline --locked --lib assets; cargo test --offline --locked --workspace. Check the acceptance behavior in Summary using synthetic data.
    2. Run git diff --check and review the scoped changes for extracted or ROM data.
  Verification: "Pending implementation."
  Rollback Plan: "Revert the implementation commit for this task and rerun the affected verification."
  Findings: "Pending implementation."
id_source: "generated"
---
## Summary

Borrow memory pack payloads and keep eager validation and diagnostics.

## Scope

src/assets.rs and asset decoding callers. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Borrow memory pack payloads and keep eager validation and diagnostics.

## Verify Steps

1. Run cargo test --offline --locked --lib assets; cargo test --offline --locked --workspace. Check the acceptance behavior in Summary using synthetic data.
2. Run git diff --check and review the scoped changes for extracted or ROM data.

## Verification

Pending implementation.

## Rollback Plan

Revert the implementation commit for this task and rerun the affected verification.

## Findings

Pending implementation.
