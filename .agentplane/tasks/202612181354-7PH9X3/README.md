---
id: "202612181354-7PH9X3"
title: "Fix pointer handoff and friendly group recall for 0.3.5"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-18T13:54:38.330Z"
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
    body: "Start: implement approved host input and group recall changes with local patch bump."
  -
    author: "CODER"
    body: "Blocked: public CI cannot compile the existing render_audit zoom example. Waiting for approval to adapt four calls outside the approved input changes."
  -
    author: "CODER"
    body: "Start: resume after explicit approval to repair render audit wheel calls and rerun local CI."
events:
  -
    type: "status"
    at: "2026-12-18T13:54:44.341Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: implement approved host input and group recall changes with local patch bump."
  -
    type: "status"
    at: "2026-12-18T14:05:45.386Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: public CI cannot compile the existing render_audit zoom example. Waiting for approval to adapt four calls outside the approved input changes."
  -
    type: "status"
    at: "2026-12-18T14:09:12.895Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: resume after explicit approval to repair render audit wheel calls and rerun local CI."
doc_version: 3
doc_updated_at: "2026-12-18T14:09:21.835Z"
doc_updated_by: "CODER"
description: "Hide menu pointer until motion and on gamepad input, enlarge arrow and show during gamepad selection, center initial cursor, restrict recall to friendly units and bump local patch."
sections:
  Summary: "Improve mouse and gamepad transitions and friendly recall in 0.3.5."
  Scope: "Host pointer input and rendering, stationary menu focus, native and browser gamepad masks, friendly selection memory, tests and Cargo metadata. User approved adapting four render_audit zoom calls and repeating local CI. No publication."
  Plan: "Implement pointer visibility, larger selection arrow and centered start, friendly-only recall, offline regression tests and local version 0.3.5."
  Verify Steps: "Run cargo test --offline -p openburseg --features graphical --lib --bin openburseg for cursor and selection regressions. Check Cargo version parity and git diff --check."
  Verification: "Pending execution."
  Rollback Plan: "Revert the implementation commit to restore 0.3.4 and prior controls."
  Findings: |-
    Command: cargo test --offline -p openburseg --features graphical --lib --bin openburseg
    Result: pass
    Evidence: 722 library and 65 host tests passed, 94 ignored by default.
    Scope: cursor, controller, menu focus and friendly recall.
    Command: cargo check --offline -p openburseg --features graphical --bin openburseg
    Result: pass
    Evidence: graphical client compiled.
    Scope: native renderer and controller bindings.
    Command: node --test web/gamepad.test.cjs
    Result: pass
    Evidence: 3 tests passed.
    Scope: browser gamepad bindings.
    Command: git diff --check
    Result: pass
    Evidence: no whitespace errors. Cargo.toml and Cargo.lock match 0.3.5.
    Scope: changed paths and version.
    Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
    Result: pass
    Evidence: 1080 project paths validated after documenting parameters and returns.
    Scope: CI source quality.
    Command: CARGO_TARGET_DIR=target/7PH9X3-docs RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items
    Result: pass
    Evidence: workspace documentation generated in an isolated build directory after concurrent cache eviction. The interrupted cache was preserved in target/7PH9X3-interrupted-cache.
    Scope: CI documentation.
    Command: CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --offline --browser
    Result: fail
    Evidence: examples/render_audit/zoom.rs uses three floating point deltas and omits the new awaiting_anchor argument. Separate run_browser("public") passed with cargo metadata --filter-platform wasm32-unknown-unknown because cfg_aliases 0.2.2 was missing offline.
    Scope: public CI and browser coverage. No remote runs or publication.
id_source: "generated"
---
## Summary

Improve mouse and gamepad transitions and friendly recall in 0.3.5.

## Scope

Host pointer input and rendering, stationary menu focus, native and browser gamepad masks, friendly selection memory, tests and Cargo metadata. User approved adapting four render_audit zoom calls and repeating local CI. No publication.

## Plan

Implement pointer visibility, larger selection arrow and centered start, friendly-only recall, offline regression tests and local version 0.3.5.

## Verify Steps

Run cargo test --offline -p openburseg --features graphical --lib --bin openburseg for cursor and selection regressions. Check Cargo version parity and git diff --check.

## Verification

Pending execution.

## Rollback Plan

Revert the implementation commit to restore 0.3.4 and prior controls.

## Findings

Command: cargo test --offline -p openburseg --features graphical --lib --bin openburseg
Result: pass
Evidence: 722 library and 65 host tests passed, 94 ignored by default.
Scope: cursor, controller, menu focus and friendly recall.
Command: cargo check --offline -p openburseg --features graphical --bin openburseg
Result: pass
Evidence: graphical client compiled.
Scope: native renderer and controller bindings.
Command: node --test web/gamepad.test.cjs
Result: pass
Evidence: 3 tests passed.
Scope: browser gamepad bindings.
Command: git diff --check
Result: pass
Evidence: no whitespace errors. Cargo.toml and Cargo.lock match 0.3.5.
Scope: changed paths and version.
Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
Result: pass
Evidence: 1080 project paths validated after documenting parameters and returns.
Scope: CI source quality.
Command: CARGO_TARGET_DIR=target/7PH9X3-docs RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items
Result: pass
Evidence: workspace documentation generated in an isolated build directory after concurrent cache eviction. The interrupted cache was preserved in target/7PH9X3-interrupted-cache.
Scope: CI documentation.
Command: CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --offline --browser
Result: fail
Evidence: examples/render_audit/zoom.rs uses three floating point deltas and omits the new awaiting_anchor argument. Separate run_browser("public") passed with cargo metadata --filter-platform wasm32-unknown-unknown because cfg_aliases 0.2.2 was missing offline.
Scope: public CI and browser coverage. No remote runs or publication.
