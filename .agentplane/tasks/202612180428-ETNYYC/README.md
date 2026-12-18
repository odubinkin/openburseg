---
id: "202612180428-ETNYYC"
title: "Recall the last unit selection and bump game version"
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
  updated_at: "2026-12-18T04:29:27.527Z"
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
    at: "2026-12-18T04:29:30.677Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-18T04:29:30.677Z"
doc_updated_by: "CODER"
description: "Bind recall to gamepad X and keyboard R, restore surviving members of the last unit selection, update both in-game control guides, and set the game version to 0.3.3."
sections:
  Summary: "Recall the last selected unit or group with X or R and bump the game version to 0.3.3."
  Scope: "Mission selection state and keyboard, native gamepad, and browser gamepad input, in-game control guides, Cargo version and lockfile, and focused regression coverage."
  Plan: "Implement session-local selection recall on X and R, update the two in-game control guides, bump the game package to 0.3.3, and run the declared local checks."
  Verify Steps: |-
    1. Run `cargo test --offline --locked --workspace --all-features` for selection recall, partial and total casualties, and ordinary gameplay behavior.
    2. Run `node --test web/gamepad.test.cjs` for standard browser X mapping and existing buttons.
    3. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check` and `git diff --check` for source quality.
    4. Inspect both control guide rows and use `cargo metadata --offline --locked --no-deps --format-version 1` to verify game version 0.3.3 and lockfile consistency.
  Verification: "Pending implementation."
  Rollback Plan: "Revert the task commit to restore the previous bindings, control guides, and package version."
  Findings: "No findings at planning."
id_source: "generated"
---
## Summary

Recall the last selected unit or group with X or R and bump the game version to 0.3.3.

## Scope

Mission selection state and keyboard, native gamepad, and browser gamepad input, in-game control guides, Cargo version and lockfile, and focused regression coverage.

## Plan

Implement session-local selection recall on X and R, update the two in-game control guides, bump the game package to 0.3.3, and run the declared local checks.

## Verify Steps

1. Run `cargo test --offline --locked --workspace --all-features` for selection recall, partial and total casualties, and ordinary gameplay behavior.
2. Run `node --test web/gamepad.test.cjs` for standard browser X mapping and existing buttons.
3. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check` and `git diff --check` for source quality.
4. Inspect both control guide rows and use `cargo metadata --offline --locked --no-deps --format-version 1` to verify game version 0.3.3 and lockfile consistency.

## Verification

Pending implementation.

## Rollback Plan

Revert the task commit to restore the previous bindings, control guides, and package version.

## Findings

No findings at planning.
