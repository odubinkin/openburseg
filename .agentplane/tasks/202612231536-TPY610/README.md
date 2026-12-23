---
id: "202612231536-TPY610"
title: "Unify multiplayer orders, capacity, vision, combat and market with campaign rules"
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
  updated_at: "2026-12-23T15:37:09.754Z"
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
    body: "Start: Apply approved multiplayer parity audit using common campaign logic."
events:
  -
    type: "status"
    at: "2026-12-23T15:37:10.385Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Apply approved multiplayer parity audit using common campaign logic."
doc_version: 3
doc_updated_at: "2026-12-23T15:37:10.385Z"
doc_updated_by: "CODER"
description: "Apply the approved parity audit across campaign and multiplayer houses. Share gameplay paths, keep camera independence and fog isolation, cover host and guest regressions."
sections:
  Summary: "Unify gameplay rules across the campaign and network seats, preserving hidden information."
  Scope: "World controls, production and construction, visibility and combat, scheduler, Starport, skirmish, network view, protocol compatibility, bot and related tests. Keep camera-independent network simulation and local campaign saves."
  Plan: "Share facility orders, limits, campaign stage-nine production and upgrade rules, sight events, targeting and market. Preserve camera-independent network timing. Test campaign and multiple seats offline."
  Verify Steps: |-
    1. Run cargo test --offline -p openburseg --lib and require passing order, economy, sight, turret, market and technology regressions.
    2. Run cargo check --offline -p openburseg --features graphical and git diff --check. Inspect changes for hidden contact disclosure.
  Verification: "Pending execution."
  Rollback Plan: "Revert the scoped implementation commit together on all peers."
  Findings: "Initial audit found selected-house assumptions and independently computed client rules."
id_source: "generated"
---
## Summary

Unify gameplay rules across the campaign and network seats, preserving hidden information.

## Scope

World controls, production and construction, visibility and combat, scheduler, Starport, skirmish, network view, protocol compatibility, bot and related tests. Keep camera-independent network simulation and local campaign saves.

## Plan

Share facility orders, limits, campaign stage-nine production and upgrade rules, sight events, targeting and market. Preserve camera-independent network timing. Test campaign and multiple seats offline.

## Verify Steps

1. Run cargo test --offline -p openburseg --lib and require passing order, economy, sight, turret, market and technology regressions.
2. Run cargo check --offline -p openburseg --features graphical and git diff --check. Inspect changes for hidden contact disclosure.

## Verification

Pending execution.

## Rollback Plan

Revert the scoped implementation commit together on all peers.

## Findings

Initial audit found selected-house assumptions and independently computed client rules.
