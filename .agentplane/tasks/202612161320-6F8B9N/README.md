---
id: "202612161320-6F8B9N"
title: "Switch between Enhanced and Classic audio in pause settings"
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
  updated_at: "2026-12-16T13:20:38.224Z"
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
    body: "Start: Implement the requested modes and live pause selection."
events:
  -
    type: "status"
    at: "2026-12-16T13:20:38.603Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the requested modes and live pause selection."
doc_version: 3
doc_updated_at: "2026-12-16T13:21:40.631Z"
doc_updated_by: "CODER"
description: "Implement both render modes with Enhanced default and live pause control, preserving game assets."
sections:
  Summary: "Implement user-requested Enhanced and Classic sound."
  Scope: "Shared audio engine, session preferences, settings navigation, drawing and tests. User added local application version 0.2.2 in Cargo.toml and Cargo.lock. No publication."
  Plan: "Add mode rendering and live switching, then verify settings and audio paths."
  Verify Steps: "Run cargo test --offline -p openburseg --features graphical for audio mode and pause regressions. Run git diff --check."
  Verification: "Pending."
  Rollback Plan: "Revert the isolated feature commit."
  Findings: "Hardware comparison requires reference captures."
id_source: "generated"
---
## Summary

Implement user-requested Enhanced and Classic sound.

## Scope

Shared audio engine, session preferences, settings navigation, drawing and tests. User added local application version 0.2.2 in Cargo.toml and Cargo.lock. No publication.

## Plan

Add mode rendering and live switching, then verify settings and audio paths.

## Verify Steps

Run cargo test --offline -p openburseg --features graphical for audio mode and pause regressions. Run git diff --check.

## Verification

Pending.

## Rollback Plan

Revert the isolated feature commit.

## Findings

Hardware comparison requires reference captures.
