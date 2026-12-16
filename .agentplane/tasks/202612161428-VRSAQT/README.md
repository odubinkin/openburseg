---
id: "202612161428-VRSAQT"
title: "Select dated mission saves by house and stage"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612161428-FRTHBB"
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T14:37:52.647Z"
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
    body: "Start: Browse and restore individual saves with house, stage and short date and time"
events:
  -
    type: "status"
    at: "2026-12-16T14:37:53.038Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Browse and restore individual saves with house, stage and short date and time"
doc_version: 3
doc_updated_at: "2026-12-16T14:37:53.038Z"
doc_updated_by: "CODER"
description: "Select dated mission saves by house and stage in the saves branch, without publication or embedded game data."
sections:
  Summary: "Browse and restore individual saves with house, stage and short date and time"
  Scope: "Local saves branch, application and synthetic tests only. No ROM data."
  Plan: "Browse and restore individual saves with house, stage and short date and time"
  Verify Steps: |-
    1. Run `cargo test --offline --locked -p openburseg --features graphical` and check for regressions.
    2. Review changes for this acceptance criterion: Browse and restore individual saves with house, stage and short date and time. Check that no game data was embedded.
  Verification: "Pending execution."
  Rollback Plan: "Revert the scoped commit."
  Findings: "No issues identified during planning."
id_source: "generated"
---
## Summary

Browse and restore individual saves with house, stage and short date and time

## Scope

Local saves branch, application and synthetic tests only. No ROM data.

## Plan

Browse and restore individual saves with house, stage and short date and time

## Verify Steps

1. Run `cargo test --offline --locked -p openburseg --features graphical` and check for regressions.
2. Review changes for this acceptance criterion: Browse and restore individual saves with house, stage and short date and time. Check that no game data was embedded.

## Verification

Pending execution.

## Rollback Plan

Revert the scoped commit.

## Findings

No issues identified during planning.
