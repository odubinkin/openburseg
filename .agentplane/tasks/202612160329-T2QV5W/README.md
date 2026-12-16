---
id: "202612160329-T2QV5W"
title: "Hide the white arrow behind the stock square cursor"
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
  updated_at: "2026-12-16T03:30:06.562Z"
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
    at: "2026-12-16T03:30:10.729Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T03:30:10.729Z"
doc_updated_by: "CODER"
description: "Follow up on the approved single-pointer behavior. Identify every rendered battlefield cursor by its published artwork, including the stock square, and keep the white fallback for frames without cursor artwork."
sections:
  Summary: |-
    Hide the white arrow behind the stock square cursor

    Follow up on the approved single-pointer behavior. Identify every rendered battlefield cursor by its published artwork, including the stock square, and keep the white fallback for frames without cursor artwork.
  Scope: |-
    - In scope: Follow up on the approved single-pointer behavior. Identify every rendered battlefield cursor by its published artwork, including the stock square, and keep the white fallback for frames without cursor artwork.
    - Out of scope: unrelated refactors not required for "Hide the white arrow behind the stock square cursor".
  Plan: |-
    1. Inspect the same published cursor tile data used by the raster so the white fallback yields to the stock square and other visible cursors.
    2. Exercise the stock square and a genuinely transparent cursor in host tests, alongside targeting, construction, and boundary behavior.
    3. Run the approved local build and verification checks and record their results.
  Verify Steps: |-
    1. Run `cargo test --offline --locked -p openburseg --features graphical --bin openburseg -- --include-ignored`. Verify that a stock square suppresses the white arrow, transparent artwork allows it, and targeting, construction, window exit, and retained edge scrolling retain their approved behavior.
    2. Run `cargo build --offline --locked -p openburseg --features graphical --bin openburseg` and `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown`.
    3. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check`.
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

Hide the white arrow behind the stock square cursor

Follow up on the approved single-pointer behavior. Identify every rendered battlefield cursor by its published artwork, including the stock square, and keep the white fallback for frames without cursor artwork.

## Scope

- In scope: Follow up on the approved single-pointer behavior. Identify every rendered battlefield cursor by its published artwork, including the stock square, and keep the white fallback for frames without cursor artwork.
- Out of scope: unrelated refactors not required for "Hide the white arrow behind the stock square cursor".

## Plan

1. Inspect the same published cursor tile data used by the raster so the white fallback yields to the stock square and other visible cursors.
2. Exercise the stock square and a genuinely transparent cursor in host tests, alongside targeting, construction, and boundary behavior.
3. Run the approved local build and verification checks and record their results.

## Verify Steps

1. Run `cargo test --offline --locked -p openburseg --features graphical --bin openburseg -- --include-ignored`. Verify that a stock square suppresses the white arrow, transparent artwork allows it, and targeting, construction, window exit, and retained edge scrolling retain their approved behavior.
2. Run `cargo build --offline --locked -p openburseg --features graphical --bin openburseg` and `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown`.
3. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check`.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
