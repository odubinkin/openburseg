---
id: "202612291715-AH86GQ"
title: "Randomize full-size multiplayer maps and separated starts with host refresh"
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
  updated_at: "2026-12-29T17:15:20.338Z"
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
    body: "Start: Implement the requested full-size map pool, randomized starts and synchronized terrain preview."
events:
  -
    type: "status"
    at: "2026-12-29T17:15:20.833Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the requested full-size map pool, randomized starts and synchronized terrain preview."
doc_version: 3
doc_updated_at: "2026-12-29T17:18:48.664Z"
doc_updated_by: "CODER"
description: "Use every full-size terrain for either roster, hide starts on lobby previews, and synchronize host rerolls."
sections:
  Summary: "Randomize multiplayer terrain and hidden starting positions."
  Scope: "Rust multiplayer world, network settings, lobby UI, tests and network documentation."
  Plan: "Build separated spawn pools for all full-size maps. Synchronize terrain selection and host refresh. Draw terrain only and validate both rosters."
  Verify Steps: "Run cargo test --offline, installed terrain checks for both rosters, and git diff --check."
  Verification: "Pending local checks."
  Rollback Plan: "Revert the scoped implementation commit."
  Findings: "cargo test --offline passed 830 library tests but the deterministic network trace changed with rules 11 and map selection. Repeated sessions matched each other. Refresh the expected trace and rerun the same checks. All stock map lineups passed."
id_source: "generated"
---
## Summary

Randomize multiplayer terrain and hidden starting positions.

## Scope

Rust multiplayer world, network settings, lobby UI, tests and network documentation.

## Plan

Build separated spawn pools for all full-size maps. Synchronize terrain selection and host refresh. Draw terrain only and validate both rosters.

## Verify Steps

Run cargo test --offline, installed terrain checks for both rosters, and git diff --check.

## Verification

Pending local checks.

## Rollback Plan

Revert the scoped implementation commit.

## Findings

cargo test --offline passed 830 library tests but the deterministic network trace changed with rules 11 and map selection. Repeated sessions matched each other. Refresh the expected trace and rerun the same checks. All stock map lineups passed.
