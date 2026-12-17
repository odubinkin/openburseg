---
id: "202612170637-YKC4JC"
title: "Persist pause menu preferences and reorganize options"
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
  updated_at: "2026-12-17T06:37:27.999Z"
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
    body: "Start: implement the approved pause layout and desktop preferences with focused tests."
events:
  -
    type: "status"
    at: "2026-12-17T06:37:32.081Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: implement the approved pause layout and desktop preferences with focused tests."
doc_version: 3
doc_updated_at: "2026-12-17T06:37:32.081Z"
doc_updated_by: "CODER"
description: "Move Radar to Graphics, put Graphics and Sound last, and persist actual user settings beside assets and saves."
sections:
  Summary: "Reorganize Options and persist pause preferences across desktop launches."
  Scope: "Pause menu and presentation, the graphical host and native configuration store, mission preference application, and focused tests. Use the existing user data directory without new dependencies or network access. Preserve the active renderer task changes."
  Plan: "Reorder Options and move Radar to Graphics. Persist changed preferences in a settings.ini beside desktop saves and assets and restore them through the host startup and mission load paths. Verify with graphical package tests, production check and diff validation."
  Verify Steps: |-
    - Run `cargo test --offline --locked -p openburseg --features graphical` for pause menu navigation, settings persistence and graphical host integration.
    - Run `cargo check --offline --locked -p openburseg --features graphical --bin openburseg` for the production desktop path.
    - Run `git diff --check` and inspect full Git status for unrelated changes.
  Verification: "Pending implementation."
  Rollback Plan: "Revert the task commit. Existing mission saves remain readable and the settings file can be removed independently."
  Findings: "The checkout contains in-progress changes for task 202612170624-BTHSWP."
id_source: "generated"
---
## Summary

Reorganize Options and persist pause preferences across desktop launches.

## Scope

Pause menu and presentation, the graphical host and native configuration store, mission preference application, and focused tests. Use the existing user data directory without new dependencies or network access. Preserve the active renderer task changes.

## Plan

Reorder Options and move Radar to Graphics. Persist changed preferences in a settings.ini beside desktop saves and assets and restore them through the host startup and mission load paths. Verify with graphical package tests, production check and diff validation.

## Verify Steps

- Run `cargo test --offline --locked -p openburseg --features graphical` for pause menu navigation, settings persistence and graphical host integration.
- Run `cargo check --offline --locked -p openburseg --features graphical --bin openburseg` for the production desktop path.
- Run `git diff --check` and inspect full Git status for unrelated changes.

## Verification

Pending implementation.

## Rollback Plan

Revert the task commit. Existing mission saves remain readable and the settings file can be removed independently.

## Findings

The checkout contains in-progress changes for task 202612170624-BTHSWP.
