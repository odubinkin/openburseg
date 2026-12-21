---
id: "202612210556-JP5XBV"
title: "Fix browser gamepad WASM linking"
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
  - "Build the release web distribution and inspect the gamepad import."
  - "Run the gamepad plugin tests and source checker."
plan_approval:
  state: "approved"
  updated_at: "2026-12-21T05:57:25.149Z"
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
    at: "2026-12-21T05:57:31.815Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-21T05:57:31.815Z"
doc_updated_by: "CODER"
description: "Declare the existing browser gamepad function as a WASM import and verify the packaged release distribution."
sections:
  Summary: "Fix the release WebAssembly link failure for the browser gamepad bridge."
  Scope: "Declare the existing JavaScript gamepad function as an env import in src/bin/host/gamepad.rs."
  Plan: "Use the existing env WebAssembly import pattern for the browser gamepad bridge. Package and inspect the release build, then run the plugin and source checks."
  Verify Steps: |-
    1. Run `python3 tools/build_web.py --output target/web-gamepad-ci-202612210556-JP5XBV` and confirm the release distribution builds.
    2. Inspect the packaged module with Node's WebAssembly.Module.imports API and require a function import named env.openburseg_gamepad.
    3. Run `node --test web/gamepad.test.cjs` to verify the existing JavaScript provider.
    4. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check` and `git diff --check`.
  Verification: "Pending implementation."
  Rollback Plan: "Revert the gamepad WebAssembly import declaration change."
  Findings: "The JavaScript plugin already provides env.openburseg_gamepad. Rust currently declares the symbol without a WebAssembly import module."
id_source: "generated"
---
## Summary

Fix the release WebAssembly link failure for the browser gamepad bridge.

## Scope

Declare the existing JavaScript gamepad function as an env import in src/bin/host/gamepad.rs.

## Plan

Use the existing env WebAssembly import pattern for the browser gamepad bridge. Package and inspect the release build, then run the plugin and source checks.

## Verify Steps

1. Run `python3 tools/build_web.py --output target/web-gamepad-ci-202612210556-JP5XBV` and confirm the release distribution builds.
2. Inspect the packaged module with Node's WebAssembly.Module.imports API and require a function import named env.openburseg_gamepad.
3. Run `node --test web/gamepad.test.cjs` to verify the existing JavaScript provider.
4. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check` and `git diff --check`.

## Verification

Pending implementation.

## Rollback Plan

Revert the gamepad WebAssembly import declaration change.

## Findings

The JavaScript plugin already provides env.openburseg_gamepad. Rust currently declares the symbol without a WebAssembly import module.
