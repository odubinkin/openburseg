---
id: "202612180444-ZT80ZN"
title: "Persist desktop fullscreen mode and bump OpenBurseg to 0.3.4"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "cargo check --offline --locked -p openburseg --features graphical --bin openburseg"
  - "cargo test --offline --locked -p openburseg --features graphical"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-18T04:44:23.864Z"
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
    body: "Start: continue direct-mode task in current checkout."
events:
  -
    type: "status"
    at: "2026-12-18T04:44:27.241Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-18T04:44:27.241Z"
doc_updated_by: "CODER"
description: "Add native fullscreen control to Graphics and persist window mode in settings.ini. Bump the game version after implementing and verifying window behavior."
sections:
  Summary: "Add a persistent desktop window mode control and prepare OpenBurseg 0.3.4."
  Scope: "Graphics menu, desktop window integration, settings.ini, related regression coverage, and the game package version. No publishing."
  Plan: "Implement and verify desktop window mode, then bump the game package and lockfile to 0.3.4 and verify again."
  Verify Steps: |-
    1. Run `cargo test --offline --locked -p openburseg --features graphical` for menu input, both window modes, and fallback when the INI key is absent.
    2. Run `cargo check --offline --locked -p openburseg --features graphical --bin openburseg` to check the production desktop entry point.
    3. Run `git diff --check` and review Git status and package version metadata.
  Verification: "Pending."
  Rollback Plan: "Revert the scoped feature changes and package version bump. Older builds ignore an unknown INI key."
  Findings: "None yet."
id_source: "generated"
---
## Summary

Add a persistent desktop window mode control and prepare OpenBurseg 0.3.4.

## Scope

Graphics menu, desktop window integration, settings.ini, related regression coverage, and the game package version. No publishing.

## Plan

Implement and verify desktop window mode, then bump the game package and lockfile to 0.3.4 and verify again.

## Verify Steps

1. Run `cargo test --offline --locked -p openburseg --features graphical` for menu input, both window modes, and fallback when the INI key is absent.
2. Run `cargo check --offline --locked -p openburseg --features graphical --bin openburseg` to check the production desktop entry point.
3. Run `git diff --check` and review Git status and package version metadata.

## Verification

Pending.

## Rollback Plan

Revert the scoped feature changes and package version bump. Older builds ignore an unknown INI key.

## Findings

None yet.
