---
id: "202612231033-61RF9R"
title: "Restore campaign behavior across multiplayer commands and presentation"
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
  updated_at: "2026-12-23T10:33:59.766Z"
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
    body: "Start: Implement the approved 17-point audit with synthetic data and preserve campaign behavior."
events:
  -
    type: "status"
    at: "2026-12-23T10:34:00.148Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the approved 17-point audit with synthetic data and preserve campaign behavior."
doc_version: 3
doc_updated_at: "2026-12-23T10:34:00.148Z"
doc_updated_by: "CODER"
description: "Document and implement all 17 audited gaps using shared campaign paths, synthetic tests and seat-safe replication. Preserve campaign behavior and exclude ROM data."
sections:
  Summary: |-
    Restore campaign behavior across multiplayer commands and presentation

    Document and implement all 17 audited gaps using shared campaign paths, synthetic tests and seat-safe replication. Preserve campaign behavior and exclude ROM data.
  Scope: |-
    - In scope: Document and implement all 17 audited gaps using shared campaign paths, synthetic tests and seat-safe replication. Preserve campaign behavior and exclude ROM data.
    - Out of scope: unrelated refactors not required for "Restore campaign behavior across multiplayer commands and presentation".
  Plan: "Write docs/specs multiplayer parity specification first. Reuse campaign dispatch and production in skirmish, project authorized facility and unit effects, deliver sound and shake and partial receipts through multiplayer and replay. Update protocol compatibility and synthetic tests across src/world, network, presentation, audio and graphical clients. Check campaign isolation and artifact hygiene."
  Verify Steps: |-
    1. Check all 17 spec items against synthetic regressions, shared call sites and visibility boundaries. Review the diff for ROM data.
    2. Run cargo test --offline --lib --bins and cargo test --offline --features graphical --bin openburseg.
    3. Run cargo check --offline --features graphical --bin openburseg for native and wasm32-unknown-unknown, cargo fmt --check and git diff --check.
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

Restore campaign behavior across multiplayer commands and presentation

Document and implement all 17 audited gaps using shared campaign paths, synthetic tests and seat-safe replication. Preserve campaign behavior and exclude ROM data.

## Scope

- In scope: Document and implement all 17 audited gaps using shared campaign paths, synthetic tests and seat-safe replication. Preserve campaign behavior and exclude ROM data.
- Out of scope: unrelated refactors not required for "Restore campaign behavior across multiplayer commands and presentation".

## Plan

Write docs/specs multiplayer parity specification first. Reuse campaign dispatch and production in skirmish, project authorized facility and unit effects, deliver sound and shake and partial receipts through multiplayer and replay. Update protocol compatibility and synthetic tests across src/world, network, presentation, audio and graphical clients. Check campaign isolation and artifact hygiene.

## Verify Steps

1. Check all 17 spec items against synthetic regressions, shared call sites and visibility boundaries. Review the diff for ROM data.
2. Run cargo test --offline --lib --bins and cargo test --offline --features graphical --bin openburseg.
3. Run cargo check --offline --features graphical --bin openburseg for native and wasm32-unknown-unknown, cargo fmt --check and git diff --check.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
