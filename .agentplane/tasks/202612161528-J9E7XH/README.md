---
id: "202612161528-J9E7XH"
title: "Restore the settings backdrop and prioritize save and load"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T15:28:56.600Z"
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
    body: "Start: Restore the settings backdrop and move saving and loading to the first rows."
events:
  -
    type: "status"
    at: "2026-12-16T15:28:57.003Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Restore the settings backdrop and move saving and loading to the first rows."
doc_version: 3
doc_updated_at: "2026-12-16T15:28:57.003Z"
doc_updated_by: "CODER"
description: "Use the existing settings background across its pages and move Save and Load to the top; preserve storage behavior."
sections:
  Summary: "Restore the original settings backdrop and prioritize saving and loading."
  Scope: "Pause and startup settings presentation, ordering, and affected tests. Preserve the current save storage paths and backend."
  Plan: "Restore the settings background and prioritize Save and Load while preserving existing storage."
  Verify Steps: |-
    1. Run `cargo test --offline --locked -p openburseg --features graphical` and check keyboard navigation, pointer selection, and background restoration.
    2. Run the Rust source checker and public provenance audit. Review the rendered settings layout using the existing local asset pack.
  Verification: "Pending."
  Rollback Plan: "Revert the scoped commit."
  Findings: "No storage changes requested."
id_source: "generated"
---
## Summary

Restore the original settings backdrop and prioritize saving and loading.

## Scope

Pause and startup settings presentation, ordering, and affected tests. Preserve the current save storage paths and backend.

## Plan

Restore the settings background and prioritize Save and Load while preserving existing storage.

## Verify Steps

1. Run `cargo test --offline --locked -p openburseg --features graphical` and check keyboard navigation, pointer selection, and background restoration.
2. Run the Rust source checker and public provenance audit. Review the rendered settings layout using the existing local asset pack.

## Verification

Pending.

## Rollback Plan

Revert the scoped commit.

## Findings

No storage changes requested.
