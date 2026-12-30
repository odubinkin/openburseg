---
id: "202612300514-6JPTNJ"
title: "Stream host-only omniscient multiplayer replays and serve them after results"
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
  updated_at: "2026-12-30T05:15:02.932Z"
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
    body: "Start: Implement the approved host-only streaming replay and results download plan with isolated visibility and compatibility tests."
events:
  -
    type: "status"
    at: "2026-12-30T05:15:03.325Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the approved host-only streaming replay and results download plan with isolated visibility and compatibility tests."
doc_version: 3
doc_updated_at: "2026-12-30T05:15:03.325Z"
doc_updated_by: "CODER"
description: "Bound replay memory, support desktop and browser storage, guest download on demand, seeking and legacy playback."
sections:
  Summary: |-
    Stream host-only omniscient multiplayer replays and serve them after results

    Bound replay memory, support desktop and browser storage, guest download on demand, seeking and legacy playback.
  Scope: |-
    - In scope: Bound replay memory, support desktop and browser storage, guest download on demand, seeking and legacy playback.
    - Out of scope: unrelated refactors not required for "Stream host-only omniscient multiplayer replays and serve them after results".
  Plan: "Capture unfiltered host projection separately, spool OBSR blocks on native and web with indexed playback, deliver only completed matches to guests on demand, update UI and test compatibility, confidentiality and bounded storage."
  Verify Steps: "Run cargo test --offline --lib network, cargo check --offline --bins, node --check web/network.js and git diff --check. Cover two and three seats, result gating, integrity, long recording and seeking."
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

Stream host-only omniscient multiplayer replays and serve them after results

Bound replay memory, support desktop and browser storage, guest download on demand, seeking and legacy playback.

## Scope

- In scope: Bound replay memory, support desktop and browser storage, guest download on demand, seeking and legacy playback.
- Out of scope: unrelated refactors not required for "Stream host-only omniscient multiplayer replays and serve them after results".

## Plan

Capture unfiltered host projection separately, spool OBSR blocks on native and web with indexed playback, deliver only completed matches to guests on demand, update UI and test compatibility, confidentiality and bounded storage.

## Verify Steps

Run cargo test --offline --lib network, cargo check --offline --bins, node --check web/network.js and git diff --check. Cover two and three seats, result gating, integrity, long recording and seeking.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
