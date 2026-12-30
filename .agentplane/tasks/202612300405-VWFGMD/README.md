---
id: "202612300405-VWFGMD"
title: "Align multiplayer lobby, music, feedback and scouting with campaign"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 8
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-30T04:06:04.012Z"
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
    body: "Start: Implement approved lobby and gameplay parity changes with offline checks."
  -
    author: "CODER"
    body: "Blocked: Initial playlist test failed during local regression validation."
  -
    author: "CODER"
    body: "Start: Extend the twelve-entry test fixture to include selector 12 and rerun checks."
events:
  -
    type: "status"
    at: "2026-12-30T04:06:04.612Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement approved lobby and gameplay parity changes with offline checks."
  -
    type: "status"
    at: "2026-12-30T04:10:49.651Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Initial playlist test failed during local regression validation."
  -
    type: "status"
    at: "2026-12-30T04:10:55.703Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: Extend the twelve-entry test fixture to include selector 12 and rerun checks."
doc_version: 3
doc_updated_at: "2026-12-30T04:10:55.703Z"
doc_updated_by: "CODER"
description: "Preserve host readiness, support keyboard navigation, reorder lobby controls and focus, share music preferences, feedback and aircraft exploration."
sections:
  Summary: "Resolve eight multiplayer usability and gameplay issues."
  Scope: "Lobby, keyboard and focus, music preferences and playback, feedback, fog and regression tests."
  Plan: "Preserve host Ready, align keyboard, layout and focus, share music settings and campaign behavior, test locally."
  Verify Steps: |-
    1. Run cargo test --offline for lobby, navigation, gameplay and campaign regressions.
    2. Run git diff --check and inspect control placement, focus, feedback and music routing.
  Verification: "Pending local verification."
  Rollback Plan: "Revert the scoped implementation commit."
  Findings: "Initial offline suite failed the new music regression. Inspect fixture mappings and rerun within the same scope."
id_source: "generated"
---
## Summary

Resolve eight multiplayer usability and gameplay issues.

## Scope

Lobby, keyboard and focus, music preferences and playback, feedback, fog and regression tests.

## Plan

Preserve host Ready, align keyboard, layout and focus, share music settings and campaign behavior, test locally.

## Verify Steps

1. Run cargo test --offline for lobby, navigation, gameplay and campaign regressions.
2. Run git diff --check and inspect control placement, focus, feedback and music routing.

## Verification

Pending local verification.

## Rollback Plan

Revert the scoped implementation commit.

## Findings

Initial offline suite failed the new music regression. Inspect fixture mappings and rerun within the same scope.
