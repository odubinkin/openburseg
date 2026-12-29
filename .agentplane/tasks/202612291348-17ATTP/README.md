---
id: "202612291348-17ATTP"
title: "Validate empty multiplayer join fields"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-29T13:48:13.735Z"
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
    body: "Start: guard the Join game action for both connection modes."
events:
  -
    type: "status"
    at: "2026-12-29T13:48:14.141Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: guard the Join game action for both connection modes."
doc_version: 3
doc_updated_at: "2026-12-29T13:48:14.141Z"
doc_updated_by: "CODER"
description: "Show a mode-specific prompt and focus the missing target before connecting."
sections:
  Summary: "Prevent empty joins from reaching the network."
  Scope: "Multiplayer menu and input tests only."
  Plan: "Validate selected target on Join, focus empty input with a specific prompt and test both modes."
  Verify Steps: "Run cargo test --offline --features graphical --bin openburseg multiplayer_input and cargo build --offline --features graphical and git diff --check."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the join validation commit."
  Findings: "Empty join targets previously reached guest_room."
id_source: "generated"
---
## Summary

Prevent empty joins from reaching the network.

## Scope

Multiplayer menu and input tests only.

## Plan

Validate selected target on Join, focus empty input with a specific prompt and test both modes.

## Verify Steps

Run cargo test --offline --features graphical --bin openburseg multiplayer_input and cargo build --offline --features graphical and git diff --check.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the join validation commit.

## Findings

Empty join targets previously reached guest_room.
