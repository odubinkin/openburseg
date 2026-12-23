---
id: "202612230912-PS9HSZ"
title: "Support host-ready mixed multiplayer rosters and native menu entry"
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
  updated_at: "2026-12-23T09:13:10.964Z"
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
    body: "Start: Implement the approved multiplayer roster, title and connection changes with local regression coverage."
  -
    author: "CODER"
    body: "Blocked: Two new regression tests exposed the existing two-human constraint in world setup. Resolve inside approved multiplayer scope."
  -
    author: "CODER"
    body: "Start: Apply the same approved roster requirement in world setup and rerun regression checks."
events:
  -
    type: "status"
    at: "2026-12-23T09:13:11.596Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the approved multiplayer roster, title and connection changes with local regression coverage."
  -
    type: "status"
    at: "2026-12-23T09:16:19.208Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Two new regression tests exposed the existing two-human constraint in world setup. Resolve inside approved multiplayer scope."
  -
    type: "status"
    at: "2026-12-23T09:16:24.561Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: Apply the same approved roster requirement in world setup and rerun regression checks."
doc_version: 3
doc_updated_at: "2026-12-23T09:16:24.561Z"
doc_updated_by: "CODER"
description: "Allow one or two bot or human opponents, explicit ready and host confirmation, title menu, game font and optional LAN port."
sections:
  Summary: |-
    Support host-ready mixed multiplayer rosters and native menu entry

    Allow one or two bot or human opponents, explicit ready and host confirmation, title menu, game font and optional LAN port.
  Scope: |-
    - In scope: Allow one or two bot or human opponents, explicit ready and host confirmation, title menu, game font and optional LAN port.
    - Out of scope: unrelated refactors not required for "Support host-ready mixed multiplayer rosters and native menu entry".
  Plan: "Implement mixed rosters, explicit host readiness and confirmed exclusion, integrate menu, font and LAN parsing, test locally and commit."
  Verify Steps: "Run cargo test --offline for roster, start validation, menu and address coverage. Run cargo check --offline --bin play for UI integration and git diff --check for whitespace. Review confirmation and cancel paths."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: "Initial cargo test --offline passed 746 cases and failed both new host-only human scenarios in Server::prepare. The world constructor still requires two humans. Replace that check with two occupied seats and rerun. Cargo.toml names the graphical binary openburseg, so the UI check uses cargo check --offline --features graphical --bin openburseg."
id_source: "generated"
---
## Summary

Support host-ready mixed multiplayer rosters and native menu entry

Allow one or two bot or human opponents, explicit ready and host confirmation, title menu, game font and optional LAN port.

## Scope

- In scope: Allow one or two bot or human opponents, explicit ready and host confirmation, title menu, game font and optional LAN port.
- Out of scope: unrelated refactors not required for "Support host-ready mixed multiplayer rosters and native menu entry".

## Plan

Implement mixed rosters, explicit host readiness and confirmed exclusion, integrate menu, font and LAN parsing, test locally and commit.

## Verify Steps

Run cargo test --offline for roster, start validation, menu and address coverage. Run cargo check --offline --bin play for UI integration and git diff --check for whitespace. Review confirmation and cancel paths.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Initial cargo test --offline passed 746 cases and failed both new host-only human scenarios in Server::prepare. The world constructor still requires two humans. Replace that check with two occupied seats and rerun. Cargo.toml names the graphical binary openburseg, so the UI check uses cargo check --offline --features graphical --bin openburseg.
