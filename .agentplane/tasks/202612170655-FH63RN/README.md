---
id: "202612170655-FH63RN"
title: "Show the white pointer over the clickable radar"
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
  - "cargo check --offline --locked --features graphical --bin openburseg"
  - "cargo test --offline --locked --features graphical --bin openburseg host::tests::pointer"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T06:56:16.270Z"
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
    at: "2026-12-17T06:56:20.568Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T06:56:20.568Z"
doc_updated_by: "CODER"
description: "Use the existing radar hit test to show the white mouse arrow over the clickable Extended battlefield radar and restore the gameplay cursor outside it. Keep radar camera clicks and other pointer behavior intact."
sections:
  Summary: |-
    Show the white pointer over the clickable radar

    Use the existing radar hit test to show the white mouse arrow over the clickable Extended battlefield radar and restore the gameplay cursor outside it. Keep radar camera clicks and other pointer behavior intact.
  Scope: |-
    - In scope: Use the existing radar hit test to show the white mouse arrow over the clickable Extended battlefield radar and restore the gameplay cursor outside it. Keep radar camera clicks and other pointer behavior intact.
    - Out of scope: unrelated refactors not required for "Show the white pointer over the clickable radar".
  Plan: "1. Use the current Extended radar hit to select the white pointer and preserve the camera click. 2. Verify entry, exit, and visibility against a published radar and compile the graphical host."
  Verify Steps: |-
    1. Run `cargo test --offline --locked --features graphical --bin openburseg host::tests::pointer`. The radar regression must cover entry, exit, and a hidden radar using synthetic resources.
    2. Run `cargo check --offline --locked --features graphical --bin openburseg` to compile the native overlay integration.
    3. Run `git diff --check` to verify patch whitespace.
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

Show the white pointer over the clickable radar

Use the existing radar hit test to show the white mouse arrow over the clickable Extended battlefield radar and restore the gameplay cursor outside it. Keep radar camera clicks and other pointer behavior intact.

## Scope

- In scope: Use the existing radar hit test to show the white mouse arrow over the clickable Extended battlefield radar and restore the gameplay cursor outside it. Keep radar camera clicks and other pointer behavior intact.
- Out of scope: unrelated refactors not required for "Show the white pointer over the clickable radar".

## Plan

1. Use the current Extended radar hit to select the white pointer and preserve the camera click. 2. Verify entry, exit, and visibility against a published radar and compile the graphical host.

## Verify Steps

1. Run `cargo test --offline --locked --features graphical --bin openburseg host::tests::pointer`. The radar regression must cover entry, exit, and a hidden radar using synthetic resources.
2. Run `cargo check --offline --locked --features graphical --bin openburseg` to compile the native overlay integration.
3. Run `git diff --check` to verify patch whitespace.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
