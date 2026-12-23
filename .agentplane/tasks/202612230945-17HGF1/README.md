---
id: "202612230945-17HGF1"
title: "Restore multiplayer animations and placement feedback"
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
  updated_at: "2026-12-23T09:45:48.463Z"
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
    body: "Start: Restore campaign animation and placement semantics on filtered multiplayer seats with focused regression coverage."
events:
  -
    type: "status"
    at: "2026-12-23T09:45:48.859Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Restore campaign animation and placement semantics on filtered multiplayer seats with focused regression coverage."
doc_version: 3
doc_updated_at: "2026-12-23T09:45:48.859Z"
doc_updated_by: "CODER"
description: "Refresh campaign sprites and display clocks from seat updates, replicate observed terrain ownership and test placement against authoritative state."
sections:
  Summary: |-
    Restore multiplayer animations and placement feedback

    Refresh campaign sprites and display clocks from seat updates, replicate observed terrain ownership and test placement against authoritative state.
  Scope: |-
    - In scope: Refresh campaign sprites and display clocks from seat updates, replicate observed terrain ownership and test placement against authoritative state.
    - Out of scope: unrelated refactors not required for "Restore multiplayer animations and placement feedback".
  Plan: "Project observed terrain ownership. Restore unit descriptors and campaign visual clocks for live seats and replay. Compare host placement to replica feedback and test animation changes offline."
  Verify Steps: |-
    1. Run cargo test --offline --lib --bins for network wire round trips, visual timing, unit sprite updates and authoritative placement comparisons.
    2. Run cargo check --offline --features graphical --bin openburseg for desktop and with --target wasm32-unknown-unknown for browser compatibility.
    3. Run cargo fmt --check and git diff --check.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: ""
id_source: "generated"
---
## Summary

Restore multiplayer animations and placement feedback

Refresh campaign sprites and display clocks from seat updates, replicate observed terrain ownership and test placement against authoritative state.

## Scope

- In scope: Refresh campaign sprites and display clocks from seat updates, replicate observed terrain ownership and test placement against authoritative state.
- Out of scope: unrelated refactors not required for "Restore multiplayer animations and placement feedback".

## Plan

Project observed terrain ownership. Restore unit descriptors and campaign visual clocks for live seats and replay. Compare host placement to replica feedback and test animation changes offline.

## Verify Steps

1. Run cargo test --offline --lib --bins for network wire round trips, visual timing, unit sprite updates and authoritative placement comparisons.
2. Run cargo check --offline --features graphical --bin openburseg for desktop and with --target wasm32-unknown-unknown for browser compatibility.
3. Run cargo fmt --check and git diff --check.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
