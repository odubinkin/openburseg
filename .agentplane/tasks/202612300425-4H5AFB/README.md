---
id: "202612300425-4H5AFB"
title: "Unify campaign and multiplayer gameplay rules without changing campaign behavior"
status: "DOING"
priority: "high"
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
  updated_at: "2026-12-30T04:25:36.318Z"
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
    body: "Start: Implement the approved shared gameplay refactor using campaign behavior as reference."
events:
  -
    type: "status"
    at: "2026-12-30T04:25:37.065Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the approved shared gameplay refactor using campaign behavior as reference."
doc_version: 3
doc_updated_at: "2026-12-30T04:25:37.065Z"
doc_updated_by: "CODER"
description: "Audit mode branches, share command execution, visibility, reactions and player controls, and compare modes against campaign behavior."
sections:
  Summary: "Share gameplay decisions between campaign and network clients and authority, preserving campaign timing, inputs and results."
  Scope: "World control, skirmish execution, sight, combat feedback, audio, host input and equivalence tests. Keep transport, seat authorization, fog filtering and scenario setup distinct."
  Plan: "Audit differences, share player commands, exploration, feedback and UI decisions, then add paired tests and run campaign, network, graphical and stock checks."
  Verify Steps: |-
    1. Run cargo test --offline before and after, including authored campaign replay checks and loopback networking.
    2. Run cargo check --offline --features graphical --bin openburseg and cargo test --offline --features graphical --bin openburseg.
    3. Run stock ornithopter visibility test against extracted assets and git diff --check.
  Verification: "Pending."
  Rollback Plan: "Revert the scoped implementation commit."
  Findings: "Pending audit."
id_source: "generated"
---
## Summary

Share gameplay decisions between campaign and network clients and authority, preserving campaign timing, inputs and results.

## Scope

World control, skirmish execution, sight, combat feedback, audio, host input and equivalence tests. Keep transport, seat authorization, fog filtering and scenario setup distinct.

## Plan

Audit differences, share player commands, exploration, feedback and UI decisions, then add paired tests and run campaign, network, graphical and stock checks.

## Verify Steps

1. Run cargo test --offline before and after, including authored campaign replay checks and loopback networking.
2. Run cargo check --offline --features graphical --bin openburseg and cargo test --offline --features graphical --bin openburseg.
3. Run stock ornithopter visibility test against extracted assets and git diff --check.

## Verification

Pending.

## Rollback Plan

Revert the scoped implementation commit.

## Findings

Pending audit.
