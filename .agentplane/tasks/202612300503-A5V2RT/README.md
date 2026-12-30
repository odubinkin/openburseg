---
id: "202612300503-A5V2RT"
title: "Multiplayer replay library and spectator controls"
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
  updated_at: "2026-12-30T05:03:33.573Z"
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
    body: "Start: Implement approved lobby, replay library, playback controls and camera changes."
events:
  -
    type: "status"
    at: "2026-12-30T05:03:33.956Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement approved lobby, replay library, playback controls and camera changes."
doc_version: 3
doc_updated_at: "2026-12-30T05:03:33.956Z"
doc_updated_by: "CODER"
description: "Simplify multiplayer menus, move music into the match, enable recording, add dated replay library and full playback controls with camera and zoom."
sections:
  Summary: "Simplify multiplayer menus and browse and control recorded matches."
  Scope: "Multiplayer menu, rooms, music setting, recording, native and web replay library, rendering and replay camera, playback input and tests. Preserve filtered seat perspective."
  Plan: "Adjust lobby and match controls, enable automatic recording, list dated recordings newest first and add a spectator camera with seek, speed, zoom and time controls. Exercise offline regression checks."
  Verify Steps: "Run cargo test --offline, cargo test --offline --features graphical --bin openburseg, cargo check --offline --features graphical --bin openburseg, node --check web/network.js and git diff --check."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped implementation commit. Keep local recordings."
  Findings: ""
id_source: "generated"
---
## Summary

Simplify multiplayer menus and browse and control recorded matches.

## Scope

Multiplayer menu, rooms, music setting, recording, native and web replay library, rendering and replay camera, playback input and tests. Preserve filtered seat perspective.

## Plan

Adjust lobby and match controls, enable automatic recording, list dated recordings newest first and add a spectator camera with seek, speed, zoom and time controls. Exercise offline regression checks.

## Verify Steps

Run cargo test --offline, cargo test --offline --features graphical --bin openburseg, cargo check --offline --features graphical --bin openburseg, node --check web/network.js and git diff --check.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped implementation commit. Keep local recordings.

## Findings
