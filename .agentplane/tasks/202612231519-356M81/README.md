---
id: "202612231519-356M81"
title: "Align multiplayer construction sight, palace scouting and starport deliveries with campaign"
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
  -
    author: "CODER"
    body: "Blocked: Commit subject validation requires the code scope before retrying."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
events:
  -
    type: "status"
    at: "2026-12-23T15:19:25.714Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Trace multiplayer discovery and delivery paths and cover regressions."
  -
    type: "status"
    at: "2026-12-23T15:27:21.075Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Commit subject validation requires the code scope before retrying."
  -
    type: "status"
    at: "2026-12-23T15:27:27.323Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-23T15:27:27.323Z"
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
  Findings: "An overlapping purchase changed Ready to Reserved and left four units waiting past tick 4000. The campaign gate prevents this. The first commit subject used world instead of the required code scope. The hook rejected it, ap doctor passed and the eight staged paths passed git diff --cached --check. Correcting the subject requires no scope or risk change."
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

An overlapping purchase changed Ready to Reserved and left four units waiting past tick 4000. The campaign gate prevents this. The first commit subject used world instead of the required code scope. The hook rejected it, ap doctor passed and the eight staged paths passed git diff --cached --check. Correcting the subject requires no scope or risk change.
