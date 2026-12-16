---
id: "202612161209-GAM1PN"
title: "Keep the game pointer in building menus"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 6
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "git diff --check"
  - "python3 tools/cargo_guard.py check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown"
  - "python3 tools/cargo_guard.py test --offline --locked -p openburseg --features graphical --bin openburseg"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T12:09:59.392Z"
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
    at: "2026-12-16T12:10:03.075Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T12:10:03.075Z"
doc_updated_by: "CODER"
description: "Use the existing game pointer across production and Starport panel transitions and cached presentation frames."
sections:
  Summary: |-
    Keep the game pointer in building menus

    Use the existing game pointer across production and Starport panel transitions and cached presentation frames.
  Scope: |-
    - In scope: Use the existing game pointer across production and Starport panel transitions and cached presentation frames.
    - Out of scope: unrelated refactors not required for "Keep the game pointer in building menus".
  Plan: "Route both presentation phases through the shared frame pointer renderer and remove the system-cursor override. Keep cursor drawing independent of panel texture updates and preserve battlefield cursor precedence. Update the authored production-panel regression and run the declared local checks."
  Verify Steps: |-
    1. Run `python3 tools/cargo_guard.py test --offline --locked -p openburseg --features graphical --bin openburseg`. The authored panel regression must cover opening, active and cached frames, and closing with a hidden system cursor and a white arrow that follows the pointer. It must also check that the cached raster is reused and the battlefield returns promptly.
    2. Run `python3 tools/cargo_guard.py check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown` to compile the shared browser host.
    3. Run `git diff --check` to verify whitespace.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the task implementation commit to restore the prior panel pointer behavior."
  Findings: ""
id_source: "generated"
---
## Summary

Keep the game pointer in building menus

Use the existing game pointer across production and Starport panel transitions and cached presentation frames.

## Scope

- In scope: Use the existing game pointer across production and Starport panel transitions and cached presentation frames.
- Out of scope: unrelated refactors not required for "Keep the game pointer in building menus".

## Plan

Route both presentation phases through the shared frame pointer renderer and remove the system-cursor override. Keep cursor drawing independent of panel texture updates and preserve battlefield cursor precedence. Update the authored production-panel regression and run the declared local checks.

## Verify Steps

1. Run `python3 tools/cargo_guard.py test --offline --locked -p openburseg --features graphical --bin openburseg`. The authored panel regression must cover opening, active and cached frames, and closing with a hidden system cursor and a white arrow that follows the pointer. It must also check that the cached raster is reused and the battlefield returns promptly.
2. Run `python3 tools/cargo_guard.py check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown` to compile the shared browser host.
3. Run `git diff --check` to verify whitespace.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the task implementation commit to restore the prior panel pointer behavior.

## Findings
