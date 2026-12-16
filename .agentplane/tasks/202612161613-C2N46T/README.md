---
id: "202612161613-C2N46T"
title: "Use shared desktop asset storage and open dropped ROMs in 0.2.5"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 11
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
blueprint_request: "code.direct"
verify:
  - "cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown"
  - "cargo run --offline --locked -p openburseg-source-check"
  - "cargo test --offline --locked --features graphical"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T16:23:17.950Z"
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
    body: "Start: Implement the approved OpenBurseg 0.2.5 CLI, native asset discovery, ROM drop startup and desktop packages."
events:
  -
    type: "status"
    at: "2026-12-16T16:14:41.259Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the approved OpenBurseg 0.2.5 CLI, native asset discovery, ROM drop startup and desktop packages."
doc_version: 3
doc_updated_at: "2026-12-16T16:23:16.719Z"
doc_updated_by: "CODER"
description: "Update the standalone extractor CLI and native startup, support dropping a ROM onto the desktop game, package the extractor and macOS document launcher, and set the local game version to 0.2.5."
sections:
  Summary: "Align native assets with mission saves, accept dropped ROM paths in the extractor and game, and set the local game version to 0.2.5."
  Scope: "Shared storage, game launch arguments, CLI and Windows wait, desktop packaging and Finder document delivery, original derivative icon, targeted tests and user instructions. Local commits. The game version is deferred until the separate autosave task is complete."
  Plan: "Route native asset discovery and standalone extraction to shared per-user storage, accept positional ROMs and Finder drops, and package the extractor with an icon derived from the game icon. The application version bump follows the separate autosave task."
  Verify Steps: |-
    1. Run `cargo test --offline --locked --features graphical` and the opt-in extractor CLI test for the locally supplied ROM.
    2. Run `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown`.
    3. Build the macOS package and exercise Finder document dispatch for a ROM path. Run the Windows package and console checks where tooling permits and record any remaining gaps.
    4. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check`. Verify that package metadata matches the existing game version and that local ROMs and exports are absent from Git.
  Verification: "Pending."
  Rollback Plan: "Revert the scoped local commits."
  Findings: "Local version update only. The release target is 0.2.5 with no tag. The active incident registry is empty."
id_source: "generated"
---
## Summary

Align native assets with mission saves, accept dropped ROM paths in the extractor and game, and set the local game version to 0.2.5.

## Scope

Shared storage, game launch arguments, CLI and Windows wait, desktop packaging and Finder document delivery, original derivative icon, targeted tests and user instructions. Local commits. The game version is deferred until the separate autosave task is complete.

## Plan

Route native asset discovery and standalone extraction to shared per-user storage, accept positional ROMs and Finder drops, and package the extractor with an icon derived from the game icon. The application version bump follows the separate autosave task.

## Verify Steps

1. Run `cargo test --offline --locked --features graphical` and the opt-in extractor CLI test for the locally supplied ROM.
2. Run `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown`.
3. Build the macOS package and exercise Finder document dispatch for a ROM path. Run the Windows package and console checks where tooling permits and record any remaining gaps.
4. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check`. Verify that package metadata matches the existing game version and that local ROMs and exports are absent from Git.

## Verification

Pending.

## Rollback Plan

Revert the scoped local commits.

## Findings

Local version update only. The release target is 0.2.5 with no tag. The active incident registry is empty.
