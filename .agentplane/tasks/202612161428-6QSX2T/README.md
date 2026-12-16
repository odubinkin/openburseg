---
id: "202612161428-6QSX2T"
title: "Exit game from title and pause"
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
  updated_at: "2026-12-16T14:39:26.314Z"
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
    body: "Start: Exit through both menus on desktop and end gameplay on web"
events:
  -
    type: "status"
    at: "2026-12-16T14:39:26.700Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Exit through both menus on desktop and end gameplay on web"
doc_version: 3
doc_updated_at: "2026-12-16T14:39:26.700Z"
doc_updated_by: "CODER"
description: "Exit game from title and pause in the saves branch, without publication or embedded game data."
sections:
  Summary: "Exit through both menus on desktop and end gameplay on web"
  Scope: "Local saves branch, application and synthetic tests only. No ROM data."
  Plan: "Exit through both menus on desktop and end gameplay on web"
  Verify Steps: |-
    1. Run `cargo test --offline --locked -p openburseg --features graphical` and check for regressions.
    2. Review changes for this acceptance criterion: Exit through both menus on desktop and end gameplay on web. Check that no game data was embedded.
  Verification: "Pending execution."
  Rollback Plan: "Revert the scoped commit."
  Findings: "No issues identified during planning."
id_source: "generated"
---
## Summary

Exit through both menus on desktop and end gameplay on web

## Scope

Local saves branch, application and synthetic tests only. No ROM data.

## Plan

Exit through both menus on desktop and end gameplay on web

## Verify Steps

1. Run `cargo test --offline --locked -p openburseg --features graphical` and check for regressions.
2. Review changes for this acceptance criterion: Exit through both menus on desktop and end gameplay on web. Check that no game data was embedded.

## Verification

Pending execution.

## Rollback Plan

Revert the scoped commit.

## Findings

No issues identified during planning.
