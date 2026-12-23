---
id: "202612231154-48J7K6"
title: "Deliver each refinery harvester and keep explored multiplayer cells visible"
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
  updated_at: "2026-12-23T11:54:25.856Z"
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
    body: "Start: Restore refinery delivery and the approved persistent explored-cell visibility rule."
events:
  -
    type: "status"
    at: "2026-12-23T11:54:26.247Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Restore refinery delivery and the approved persistent explored-cell visibility rule."
doc_version: 3
doc_updated_at: "2026-12-23T11:54:26.247Z"
doc_updated_by: "CODER"
description: "Share player placement and delivery with campaign. Persist per-house explored visibility for skirmish projection, combat and orders. Update specs and synthetic regressions without altering campaign rules."
sections:
  Summary: |-
    Deliver each refinery harvester and keep explored multiplayer cells visible

    Share player placement and delivery with campaign. Persist per-house explored visibility for skirmish projection, combat and orders. Update specs and synthetic regressions without altering campaign rules.
  Scope: |-
    - In scope: Share player placement and delivery with campaign. Persist per-house explored visibility for skirmish projection, combat and orders. Update specs and synthetic regressions without altering campaign rules.
    - Out of scope: unrelated refactors not required for "Deliver each refinery harvester and keep explored multiplayer cells visible".
  Plan: "Share campaign placement and initial harvester dispatch in world/control and skirmish. Accumulate exploration per house on the host and reuse the mask in network projection and gameplay. Update network rules and specs and synthetic tests. Preserve campaign behavior."
  Verify Steps: |-
    1. Exercise second refinery delivery and persistent sight after last scout loss with synthetic host, stream and snapshot tests. Confirm unexplored cells remain private.
    2. Run cargo test --offline --lib --bins and cargo test --offline --features graphical --bin openburseg.
    3. Run cargo check --offline --features graphical --bin openburseg for desktop and wasm32-unknown-unknown, cargo fmt --check and git diff --check. Review changed files for asset hygiene.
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

Deliver each refinery harvester and keep explored multiplayer cells visible

Share player placement and delivery with campaign. Persist per-house explored visibility for skirmish projection, combat and orders. Update specs and synthetic regressions without altering campaign rules.

## Scope

- In scope: Share player placement and delivery with campaign. Persist per-house explored visibility for skirmish projection, combat and orders. Update specs and synthetic regressions without altering campaign rules.
- Out of scope: unrelated refactors not required for "Deliver each refinery harvester and keep explored multiplayer cells visible".

## Plan

Share campaign placement and initial harvester dispatch in world/control and skirmish. Accumulate exploration per house on the host and reuse the mask in network projection and gameplay. Update network rules and specs and synthetic tests. Preserve campaign behavior.

## Verify Steps

1. Exercise second refinery delivery and persistent sight after last scout loss with synthetic host, stream and snapshot tests. Confirm unexplored cells remain private.
2. Run cargo test --offline --lib --bins and cargo test --offline --features graphical --bin openburseg.
3. Run cargo check --offline --features graphical --bin openburseg for desktop and wasm32-unknown-unknown, cargo fmt --check and git diff --check. Review changed files for asset hygiene.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
