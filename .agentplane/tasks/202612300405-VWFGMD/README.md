---
id: "202612300405-VWFGMD"
title: "Align multiplayer lobby, music, feedback and scouting with campaign"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 14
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
  -
    author: "CODER"
    body: "Blocked: Resolve obsolete readiness expectation under clarified roster behavior."
  -
    author: "CODER"
    body: "Start: Apply user clarification to all remaining humans and test seat reuse."
  -
    author: "CODER"
    body: "Blocked: Existing bot round-trip test expects the obsolete guest readiness reset."
  -
    author: "CODER"
    body: "Start: Align the bot scenario with the confirmed all-seat readiness rule."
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
  -
    type: "status"
    at: "2026-12-30T04:13:04.799Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Resolve obsolete readiness expectation under clarified roster behavior."
  -
    type: "status"
    at: "2026-12-30T04:13:09.640Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: Apply user clarification to all remaining humans and test seat reuse."
  -
    type: "status"
    at: "2026-12-30T04:14:38.508Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Existing bot round-trip test expects the obsolete guest readiness reset."
  -
    type: "status"
    at: "2026-12-30T04:14:39.796Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: Align the bot scenario with the confirmed all-seat readiness rule."
doc_version: 3
doc_updated_at: "2026-12-30T04:14:39.796Z"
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
  Findings: "Initial test fixture missed music selector 12. Corrected and passed. Two prior expectations conflicted with preserving readiness on house re-selection and adding bots. The new all-seat test and both loopback checks passed. Update the prior bot scenario to start without guest reconfirmation."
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

Initial test fixture missed music selector 12. Corrected and passed. Two prior expectations conflicted with preserving readiness on house re-selection and adding bots. The new all-seat test and both loopback checks passed. Update the prior bot scenario to start without guest reconfirmation.
