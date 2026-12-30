---
id: "202612300542-CB494W"
title: "Finish multiplayer destruction and ceremony before results and replay close"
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
  updated_at: "2026-12-30T05:42:43.276Z"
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
    body: "Start: Implement the approved multiplayer last-building, destruction, ceremony, results and replay sequence and verify it across seats."
events:
  -
    type: "status"
    at: "2026-12-30T05:42:43.726Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the approved multiplayer last-building, destruction, ceremony, results and replay sequence and verify it across seats."
doc_version: 3
doc_updated_at: "2026-12-30T05:42:43.726Z"
doc_updated_by: "CODER"
description: "Match campaign base survival, test windtrap and final destruction, synchronize ceremony and final replay for duels, three seats, draw and surrender."
sections:
  Summary: |-
    Finish multiplayer destruction and ceremony before results and replay close

    Match campaign base survival, test windtrap and final destruction, synchronize ceremony and final replay for duels, three seats, draw and surrender.
  Scope: |-
    - In scope: Match campaign base survival, test windtrap and final destruction, synchronize ceremony and final replay for duels, three seats, draw and surrender.
    - Out of scope: unrelated refactors not required for "Finish multiplayer destruction and ceremony before results and replay close".
  Plan: "Test and share campaign structure eligibility, retain natural destruction, synchronize locked finishing ticks and flag ceremony, record terminal frames and verify gameplay, clients and playback."
  Verify Steps: "Run cargo test --offline --lib network, cargo check --offline --features graphical --bin openburseg for native and wasm32-unknown-unknown, git diff --check. Test windtrap, last structure destruction, host loss, draw, surrender, legacy playback and ceremony."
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

Finish multiplayer destruction and ceremony before results and replay close

Match campaign base survival, test windtrap and final destruction, synchronize ceremony and final replay for duels, three seats, draw and surrender.

## Scope

- In scope: Match campaign base survival, test windtrap and final destruction, synchronize ceremony and final replay for duels, three seats, draw and surrender.
- Out of scope: unrelated refactors not required for "Finish multiplayer destruction and ceremony before results and replay close".

## Plan

Test and share campaign structure eligibility, retain natural destruction, synchronize locked finishing ticks and flag ceremony, record terminal frames and verify gameplay, clients and playback.

## Verify Steps

Run cargo test --offline --lib network, cargo check --offline --features graphical --bin openburseg for native and wasm32-unknown-unknown, git diff --check. Test windtrap, last structure destruction, host loss, draw, surrender, legacy playback and ceremony.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
