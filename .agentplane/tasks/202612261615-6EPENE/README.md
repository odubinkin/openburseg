---
id: "202612261615-6EPENE"
title: "Support controller navigation and SteamOS text entry in multiplayer"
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
  updated_at: "2026-12-26T16:16:17.761Z"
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
    body: "Start: Wire controller navigation and SteamOS text input across multiplayer settings and lobby."
events:
  -
    type: "status"
    at: "2026-12-26T16:16:23.490Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Wire controller navigation and SteamOS text input across multiplayer settings and lobby."
doc_version: 3
doc_updated_at: "2026-12-26T16:16:23.490Z"
doc_updated_by: "CODER"
description: "Connect multiplayer menus and lobby to gamepad input and request a SteamOS keyboard for room codes."
sections:
  Summary: "Make multiplayer usable with a controller and text input on SteamOS."
  Scope: "Graphical multiplayer setup, guest and host menus, controller sampling and all three editable fields."
  Plan: "Implement controller focus, confirm and back in setup and lobby, support the SteamOS keyboard for LAN, relay and code fields, test and commit locally."
  Verify Steps: |-
    1. Run cargo test --offline --features graphical --bin openburseg for navigation and input regressions.
    2. Run cargo check --offline --features graphical --bin openburseg and git diff --check. Review SteamOS integration and document hardware limitations.
  Verification: "Pending local checks."
  Rollback Plan: "Revert the implementation commit."
  Findings: "SteamOS hardware testing is unavailable on this macOS checkout."
id_source: "generated"
---
## Summary

Make multiplayer usable with a controller and text input on SteamOS.

## Scope

Graphical multiplayer setup, guest and host menus, controller sampling and all three editable fields.

## Plan

Implement controller focus, confirm and back in setup and lobby, support the SteamOS keyboard for LAN, relay and code fields, test and commit locally.

## Verify Steps

1. Run cargo test --offline --features graphical --bin openburseg for navigation and input regressions.
2. Run cargo check --offline --features graphical --bin openburseg and git diff --check. Review SteamOS integration and document hardware limitations.

## Verification

Pending local checks.

## Rollback Plan

Revert the implementation commit.

## Findings

SteamOS hardware testing is unavailable on this macOS checkout.
