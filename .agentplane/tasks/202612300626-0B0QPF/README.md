---
id: "202612300626-0B0QPF"
title: "Restore mouse map navigation during replay playback"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 7
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-30T06:26:39.962Z"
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
    body: "Start: Trace playback mouse handling and restore spectator navigation with regression coverage."
events:
  -
    type: "status"
    at: "2026-12-30T06:26:40.590Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Trace playback mouse handling and restore spectator navigation with regression coverage."
doc_version: 3
doc_updated_at: "2026-12-30T06:28:32.177Z"
doc_updated_by: "CODER"
description: "Allow spectator camera movement with the mouse while keeping replay gameplay controls read-only."
sections:
  Summary: |-
    Restore mouse map navigation during replay playback

    Allow spectator camera movement with the mouse while keeping replay gameplay controls read-only.
  Scope: |-
    - In scope: Allow spectator camera movement with the mouse while keeping replay gameplay controls read-only.
    - Out of scope: unrelated refactors not required for "Restore mouse map navigation during replay playback".
  Plan: "Trace replay input and rendering, restore mouse navigation without affecting gameplay, add regression coverage and verify offline."
  Verify Steps: |-
    1. Run cargo test --offline --features graphical --bin openburseg replay to check playback navigation and replay controls.
    2. Run git diff --check and inspect camera input isolation from simulation commands.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: "Replay skipped the live edge policy and rounded each frame independently. Camera deltas now retain fractional motion and exclude captured input from edge scrolling. No simulation commands were added. No interactive playback check was performed. The commit hook required code scope instead of replay, corrected in the subject."
id_source: "generated"
---
## Summary

Restore mouse map navigation during replay playback

Allow spectator camera movement with the mouse while keeping replay gameplay controls read-only.

## Scope

- In scope: Allow spectator camera movement with the mouse while keeping replay gameplay controls read-only.
- Out of scope: unrelated refactors not required for "Restore mouse map navigation during replay playback".

## Plan

Trace replay input and rendering, restore mouse navigation without affecting gameplay, add regression coverage and verify offline.

## Verify Steps

1. Run cargo test --offline --features graphical --bin openburseg replay to check playback navigation and replay controls.
2. Run git diff --check and inspect camera input isolation from simulation commands.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Replay skipped the live edge policy and rounded each frame independently. Camera deltas now retain fractional motion and exclude captured input from edge scrolling. No simulation commands were added. No interactive playback check was performed. The commit hook required code scope instead of replay, corrected in the subject.
