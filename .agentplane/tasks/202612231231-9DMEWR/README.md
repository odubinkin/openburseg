---
id: "202612231231-9DMEWR"
title: "Adjust title menu and multiplayer campaign maps, starts and upgrades"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "cargo test --offline"
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T12:31:51.664Z"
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
    body: "Start: Implement approved title and multiplayer changes with solo regression coverage."
events:
  -
    type: "status"
    at: "2026-12-23T12:31:52.300Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement approved title and multiplayer changes with solo regression coverage."
doc_version: 3
doc_updated_at: "2026-12-23T12:31:52.300Z"
doc_updated_by: "CODER"
description: "Shift the title menu up one row. Use campaign terrain and a yard with three quads per seat, and enable manual upgrades in multiplayer only. Preserve solo gameplay."
sections:
  Summary: "Title layout and multiplayer setup and progression."
  Scope: "Title UI, network terrain and roster, building upgrades, related tests. Preserve solo rules."
  Plan: "Move title rows and cursor up one stride. Source multiplayer terrain from campaign maps, place a yard and three Quads per seat, and expose upgrades from level zero. Test solo isolation."
  Verify Steps: "Run cargo test --offline for title, network setup, upgrades and solo regression coverage. Run git diff --check for whitespace."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped implementation commit."
  Findings: "Pending verification."
id_source: "generated"
---
## Summary

Title layout and multiplayer setup and progression.

## Scope

Title UI, network terrain and roster, building upgrades, related tests. Preserve solo rules.

## Plan

Move title rows and cursor up one stride. Source multiplayer terrain from campaign maps, place a yard and three Quads per seat, and expose upgrades from level zero. Test solo isolation.

## Verify Steps

Run cargo test --offline for title, network setup, upgrades and solo regression coverage. Run git diff --check for whitespace.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped implementation commit.

## Findings

Pending verification.
