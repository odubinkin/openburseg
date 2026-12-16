---
id: "202612160254-3GE2CG"
title: "Restore the mouse pointer and retain offscreen hover"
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
  - "cargo run --offline --locked -p openburseg-source-check"
  - "cargo test --offline --locked -p openburseg --features graphical --bin openburseg"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T02:54:53.567Z"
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
    at: "2026-12-16T02:55:02.829Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T02:55:02.829Z"
doc_updated_by: "CODER"
description: "Show the standard pointer when a gameplay cursor is absent and preserve the last in-picture hover after leaving the picture or window without accepting offscreen clicks."
sections:
  Summary: |-
    Restore the mouse pointer and retain offscreen hover

    Show the standard pointer when a gameplay cursor is absent and preserve the last in-picture hover after leaving the picture or window without accepting offscreen clicks.
  Scope: |-
    - In scope: Show the standard pointer when a gameplay cursor is absent and preserve the last in-picture hover after leaving the picture or window without accepting offscreen clicks.
    - Out of scope: unrelated refactors not required for "Restore the mouse pointer and retain offscreen hover".
  Plan: |-
    1. Retain the last valid logical pointer position in the graphical host and preserve a separate hit-test for live mouse buttons.
    2. Show the system pointer where custom gameplay cursors are absent or the mouse is outside the picture.
    3. Exercise the changes through the graphical host tests, run source and patch checks, and close the task with local commit evidence.
  Verify Steps: |-
    1. Run `cargo test --offline --locked -p openburseg --features graphical --bin openburseg`. The host regressions must cover retaining a pointer in the scroll zone beyond the picture and window, resuming live tracking on reentry, suppressing offscreen clicks, and selecting system pointer visibility by cursor mode and pointer position.
    2. Run `cargo run --offline --locked -p openburseg-source-check` to validate the source structure and documentation.
    3. Run `git diff --check` to check the task patch for whitespace errors.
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

Restore the mouse pointer and retain offscreen hover

Show the standard pointer when a gameplay cursor is absent and preserve the last in-picture hover after leaving the picture or window without accepting offscreen clicks.

## Scope

- In scope: Show the standard pointer when a gameplay cursor is absent and preserve the last in-picture hover after leaving the picture or window without accepting offscreen clicks.
- Out of scope: unrelated refactors not required for "Restore the mouse pointer and retain offscreen hover".

## Plan

1. Retain the last valid logical pointer position in the graphical host and preserve a separate hit-test for live mouse buttons.
2. Show the system pointer where custom gameplay cursors are absent or the mouse is outside the picture.
3. Exercise the changes through the graphical host tests, run source and patch checks, and close the task with local commit evidence.

## Verify Steps

1. Run `cargo test --offline --locked -p openburseg --features graphical --bin openburseg`. The host regressions must cover retaining a pointer in the scroll zone beyond the picture and window, resuming live tracking on reentry, suppressing offscreen clicks, and selecting system pointer visibility by cursor mode and pointer position.
2. Run `cargo run --offline --locked -p openburseg-source-check` to validate the source structure and documentation.
3. Run `git diff --check` to check the task patch for whitespace errors.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
