---
id: "202612231219-FV5EF2"
title: "Restore campaign orders and audio for every multiplayer seat"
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
  updated_at: "2026-12-23T12:20:05.017Z"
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
    body: "Start: Restore seven campaign paths and validate player symmetry using synthetic fixtures."
events:
  -
    type: "status"
    at: "2026-12-23T12:20:05.423Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Restore seven campaign paths and validate player symmetry using synthetic fixtures."
doc_version: 3
doc_updated_at: "2026-12-23T12:20:05.423Z"
doc_updated_by: "CODER"
description: "Document and correct seven audited discrepancies across combat, routing, projectile orders, base attacks, destruction, contact and delivery. Preserve campaign behavior and use synthetic fixtures without extracted data."
sections:
  Summary: |-
    Restore campaign orders and audio for every multiplayer seat

    Document and correct seven audited discrepancies across combat, routing, projectile orders, base attacks, destruction, contact and delivery. Preserve campaign behavior and use synthetic fixtures without extracted data.
  Scope: |-
    - In scope: Document and correct seven audited discrepancies across combat, routing, projectile orders, base attacks, destruction, contact and delivery. Preserve campaign behavior and use synthetic fixtures without extracted data.
    - Out of scope: unrelated refactors not required for "Restore campaign orders and audio for every multiplayer seat".
  Plan: "Write docs/specs plan. Reuse manual ownership and shared simulation behavior for retaliation, blocked movement and projectile initialization. Deliver owner and visible observer audio for attacks, destruction, contacts and cargo. Update rules and specs, add synthetic parity checks and run offline verification."
  Verify Steps: "Exercise all seven paths with synthetic data and both seat orders. Run cargo test --offline --lib --bins and cargo test --offline --features graphical --bin openburseg. Run cargo check --offline --features graphical --bin openburseg on native and wasm32-unknown-unknown, cargo fmt --check and git diff --cached --check. Review staged changes for asset hygiene."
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

Restore campaign orders and audio for every multiplayer seat

Document and correct seven audited discrepancies across combat, routing, projectile orders, base attacks, destruction, contact and delivery. Preserve campaign behavior and use synthetic fixtures without extracted data.

## Scope

- In scope: Document and correct seven audited discrepancies across combat, routing, projectile orders, base attacks, destruction, contact and delivery. Preserve campaign behavior and use synthetic fixtures without extracted data.
- Out of scope: unrelated refactors not required for "Restore campaign orders and audio for every multiplayer seat".

## Plan

Write docs/specs plan. Reuse manual ownership and shared simulation behavior for retaliation, blocked movement and projectile initialization. Deliver owner and visible observer audio for attacks, destruction, contacts and cargo. Update rules and specs, add synthetic parity checks and run offline verification.

## Verify Steps

Exercise all seven paths with synthetic data and both seat orders. Run cargo test --offline --lib --bins and cargo test --offline --features graphical --bin openburseg. Run cargo check --offline --features graphical --bin openburseg on native and wasm32-unknown-unknown, cargo fmt --check and git diff --cached --check. Review staged changes for asset hygiene.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
