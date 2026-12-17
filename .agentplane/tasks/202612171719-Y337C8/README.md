---
id: "202612171719-Y337C8"
title: "Integrate gamepad into main and push OpenBurseg 0.3.2"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 6
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
mutation_scope: "code"
verify:
  - "cargo build --offline --locked -p openburseg --features graphical --bin openburseg"
  - "cargo build --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown"
  - "cargo pkgid --offline --locked -p openburseg"
  - "cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check"
  - "cargo test --offline --locked -p openburseg --features graphical --bin openburseg --lib"
  - "git merge-base --is-ancestor gamepad main && git diff --check c990a15 main"
  - "node web/gamepad.test.cjs"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T17:19:15.757Z"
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
    body: "Start: Integrate the approved gamepad commits and prepare the 0.3.2 Cargo update on main for push."
events:
  -
    type: "status"
    at: "2026-12-17T17:19:16.363Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Integrate the approved gamepad commits and prepare the 0.3.2 Cargo update on main for push."
doc_version: 3
doc_updated_at: "2026-12-17T17:19:16.363Z"
doc_updated_by: "CODER"
description: "Fast-forward main to gamepad, bump Cargo package and lockfile to 0.3.2, verify native and web builds, and push only main to origin without a tag or GitHub release."
sections:
  Summary: |-
    Integrate gamepad into main and push OpenBurseg 0.3.2

    Fast-forward main to gamepad, bump Cargo package and lockfile to 0.3.2, verify native and web builds, and push only main to origin without a tag or GitHub release.
  Scope: |-
    OpenBurseg 0.3.2 changes

    - G8GGYW adds desktop and browser gamepad navigation, cursor movement, game actions and zoom.
    - G7XKTC adds keyboard, mouse and gamepad references in the startup and pause menus.
    - GQW0CX returns the camera smoothly to the construction yard with H or Y.
    - KJA7BC adds gamepad group selection, Start for pause, right-stick panning and held trigger zoom including DualShock 4 support.
    - 1QQ3ZR smooths trigger zoom between simulation ticks.
    - CWWSZ0 prevents small pointer and stick movements from replacing squad orders with box selection.
    - PPGA5E restores the battlefield cursor until mouse box selection begins.
    - R5QCH4 cycles friendly buildings or units with LB and RB and centers the camera smoothly.

    Push main only. No tag or release publication.
  Plan: "Release plan: version=0.3.2, tag=none, scope=integrate gamepad on main by fast-forward, bump only Cargo package metadata, verify locked builds and tests, push origin main only and confirm the remote revision."
  Verify Steps: |-
    - cargo pkgid --offline --locked -p openburseg
    - cargo test --offline --locked -p openburseg --features graphical --bin openburseg --lib
    - node web/gamepad.test.cjs
    - cargo build --offline --locked -p openburseg --features graphical --bin openburseg
    - cargo build --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
    - cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
    - git merge-base --is-ancestor gamepad main && git diff --check c990a15 main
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

Integrate gamepad into main and push OpenBurseg 0.3.2

Fast-forward main to gamepad, bump Cargo package and lockfile to 0.3.2, verify native and web builds, and push only main to origin without a tag or GitHub release.

## Scope

OpenBurseg 0.3.2 changes

- G8GGYW adds desktop and browser gamepad navigation, cursor movement, game actions and zoom.
- G7XKTC adds keyboard, mouse and gamepad references in the startup and pause menus.
- GQW0CX returns the camera smoothly to the construction yard with H or Y.
- KJA7BC adds gamepad group selection, Start for pause, right-stick panning and held trigger zoom including DualShock 4 support.
- 1QQ3ZR smooths trigger zoom between simulation ticks.
- CWWSZ0 prevents small pointer and stick movements from replacing squad orders with box selection.
- PPGA5E restores the battlefield cursor until mouse box selection begins.
- R5QCH4 cycles friendly buildings or units with LB and RB and centers the camera smoothly.

Push main only. No tag or release publication.

## Plan

Release plan: version=0.3.2, tag=none, scope=integrate gamepad on main by fast-forward, bump only Cargo package metadata, verify locked builds and tests, push origin main only and confirm the remote revision.

## Verify Steps

- cargo pkgid --offline --locked -p openburseg
- cargo test --offline --locked -p openburseg --features graphical --bin openburseg --lib
- node web/gamepad.test.cjs
- cargo build --offline --locked -p openburseg --features graphical --bin openburseg
- cargo build --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
- cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
- git merge-base --is-ancestor gamepad main && git diff --check c990a15 main

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
