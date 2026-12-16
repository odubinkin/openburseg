---
id: "202612160315-06WHZV"
title: "Draw the white pointer inside the game window"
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
  - "cargo build --offline --locked -p openburseg --features graphical --bin openburseg"
  - "cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown"
  - "cargo run --offline --locked -p openburseg-source-check"
  - "cargo test --offline --locked -p openburseg --features graphical --bin openburseg -- --include-ignored"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T03:16:01.990Z"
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
    at: "2026-12-16T03:16:06.251Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T03:16:06.251Z"
doc_updated_by: "CODER"
description: "Hide the system pointer over the entire game window. Draw a white game arrow in neutral modes, yield to published targeting and construction artwork, and preserve retained mouse input and scrolling outside the window."
sections:
  Summary: |-
    Draw the white pointer inside the game window

    Hide the system pointer over the entire game window. Draw a white game arrow in neutral modes, yield to published targeting and construction artwork, and preserve retained mouse input and scrolling outside the window.
  Scope: |-
    - In scope: Hide the system pointer over the entire game window. Draw a white game arrow in neutral modes, yield to published targeting and construction artwork, and preserve retained mouse input and scrolling outside the window.
    - Out of scope: unrelated refactors not required for "Draw the white pointer inside the game window".
  Plan: |-
    1. Use the physical window bounds to select the system cursor, and preserve logical picture bounds for input and retained hover.
    2. Draw the neutral white arrow after the game picture only when the presented frame has no battlefield cursor.
    3. Check the pointer transitions and retained scrolling locally and record the verification evidence.
  Verify Steps: |-
    1. Run `cargo test --offline --locked -p openburseg --features graphical --bin openburseg -- --include-ignored`. The pointer tests must distinguish the unclipped window from the letterboxed game picture and cover the neutral arrow, targeting, construction, window exit, reentry, and retained edge scrolling.
    2. Run `cargo build --offline --locked -p openburseg --features graphical --bin openburseg` to verify the native renderer and `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown` to verify the browser renderer.
    3. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check` to validate the source layout and patch.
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

Draw the white pointer inside the game window

Hide the system pointer over the entire game window. Draw a white game arrow in neutral modes, yield to published targeting and construction artwork, and preserve retained mouse input and scrolling outside the window.

## Scope

- In scope: Hide the system pointer over the entire game window. Draw a white game arrow in neutral modes, yield to published targeting and construction artwork, and preserve retained mouse input and scrolling outside the window.
- Out of scope: unrelated refactors not required for "Draw the white pointer inside the game window".

## Plan

1. Use the physical window bounds to select the system cursor, and preserve logical picture bounds for input and retained hover.
2. Draw the neutral white arrow after the game picture only when the presented frame has no battlefield cursor.
3. Check the pointer transitions and retained scrolling locally and record the verification evidence.

## Verify Steps

1. Run `cargo test --offline --locked -p openburseg --features graphical --bin openburseg -- --include-ignored`. The pointer tests must distinguish the unclipped window from the letterboxed game picture and cover the neutral arrow, targeting, construction, window exit, reentry, and retained edge scrolling.
2. Run `cargo build --offline --locked -p openburseg --features graphical --bin openburseg` to verify the native renderer and `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown` to verify the browser renderer.
3. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check` to validate the source layout and patch.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
