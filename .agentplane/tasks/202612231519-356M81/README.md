---
id: "202612231519-356M81"
title: "Align multiplayer construction sight, palace scouting and starport deliveries with campaign"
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
  updated_at: "2026-12-23T15:19:25.091Z"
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
    body: "Start: Trace multiplayer discovery and delivery paths and cover regressions."
events:
  -
    type: "status"
    at: "2026-12-23T15:19:25.714Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Trace multiplayer discovery and delivery paths and cover regressions."
doc_version: 3
doc_updated_at: "2026-12-23T15:19:25.714Z"
doc_updated_by: "CODER"
description: "Restore per-house discoveries and reliable unloading and departure in skirmish with offline regression tests."
sections:
  Summary: "Restore multiplayer construction and Fremen discovery and Starport delivery."
  Scope: "World simulation, multiplayer visibility, cargo and regression tests. Preserve campaign behavior."
  Plan: "Trace construction and palace sight, isolate Starport unloading and departure, implement multiplayer fixes and run offline library regressions."
  Verify Steps: |-
    1. Run cargo test --offline -p openburseg --lib and require passing construction, scouting and delivery regressions.
    2. Run git diff --check and inspect changed files for unintended campaign changes.
  Verification: "Pending local regression checks."
  Rollback Plan: "Revert the scoped implementation commit."
  Findings: "Pending investigation."
id_source: "generated"
---
## Summary

Restore multiplayer construction and Fremen discovery and Starport delivery.

## Scope

World simulation, multiplayer visibility, cargo and regression tests. Preserve campaign behavior.

## Plan

Trace construction and palace sight, isolate Starport unloading and departure, implement multiplayer fixes and run offline library regressions.

## Verify Steps

1. Run cargo test --offline -p openburseg --lib and require passing construction, scouting and delivery regressions.
2. Run git diff --check and inspect changed files for unintended campaign changes.

## Verification

Pending local regression checks.

## Rollback Plan

Revert the scoped implementation commit.

## Findings

Pending investigation.
