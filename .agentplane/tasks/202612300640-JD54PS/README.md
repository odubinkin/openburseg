---
id: "202612300640-JD54PS"
title: "Localize game timestamps and improve macOS fullscreen and pointer behavior"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 8
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-30T06:41:06.449Z"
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
    body: "Start: implement local calendar labels and macOS game window fixes."
  -
    author: "CODER"
    body: "Blocked: commit-msg requires the code scope on the implementation commit."
  -
    author: "CODER"
    body: "Start: use the required code scope for the verified implementation."
events:
  -
    type: "status"
    at: "2026-12-30T06:41:13.360Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: implement local calendar labels and macOS game window fixes."
  -
    type: "status"
    at: "2026-12-30T06:47:01.113Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: commit-msg requires the code scope on the implementation commit."
  -
    type: "status"
    at: "2026-12-30T06:47:09.107Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: use the required code scope for the verified implementation."
doc_version: 3
doc_updated_at: "2026-12-30T06:47:09.107Z"
doc_updated_by: "CODER"
description: "Show local save and replay dates, shorten Continue and suppress macOS system UI and duplicate pointers during play."
sections:
  Summary: "Improve local game timestamps, menu text and native macOS presentation."
  Scope: "Save and replay labels on native and web, Continue choice, macOS fullscreen and game pointer. Preserve stored timestamps and OS preferences."
  Plan: "Localize save and replay dates without altering storage, shorten Continue, scope macOS presentation and cursor recovery, and test native and browser paths."
  Verify Steps: |-
    - cargo test --features graphical --lib --bin openburseg (local date and native state regression coverage)
    - cargo build --features graphical --bin openburseg (native linkage)
    - cargo check --target wasm32-unknown-unknown --features graphical --bin openburseg (browser path)
    - git diff --check
  Verification: "Pending CODER checks."
  Rollback Plan: "Revert the scoped implementation commit. No save migration is needed."
  Findings: |-
    The commit hook required scope code instead of game. Retain the same implementation allowlist and correct the subject.
    - Command: cargo test --features graphical --lib --bin openburseg
    - Result: pass
    - Evidence: 959 passed, 120 ignored by default, zero failures. Includes winter, summer, leap day and year rollover.
    - Scope: library, graphical host and extractor.
    - Command: cargo build --features graphical --bin openburseg
    - Result: pass
    - Evidence: native binary linked on macOS arm64. AppKit probe simulated focus, fullscreen, cursor replacement and exit successfully. Physical Dock hover was not exercised.
    - Scope: graphical desktop.
    - Command: cargo check --target wasm32-unknown-unknown --features graphical --bin openburseg
    - Result: pass
    - Evidence: browser target checked. Node tested the browser calendar in America/New_York.
    - Scope: browser.
    - Command: git diff --check
    - Result: pass
    - Evidence: no whitespace errors.
    - Scope: task files.
    - Command: target/cargo/debug/openburseg-source-check
    - Result: fail
    - Evidence: seven existing documentation diagnostics in unchanged src/bin/multiplayer/input.rs, lines 369 and 373.
    - Scope: additional repository-wide inspection.
id_source: "generated"
---
## Summary

Improve local game timestamps, menu text and native macOS presentation.

## Scope

Save and replay labels on native and web, Continue choice, macOS fullscreen and game pointer. Preserve stored timestamps and OS preferences.

## Plan

Localize save and replay dates without altering storage, shorten Continue, scope macOS presentation and cursor recovery, and test native and browser paths.

## Verify Steps

- cargo test --features graphical --lib --bin openburseg (local date and native state regression coverage)
- cargo build --features graphical --bin openburseg (native linkage)
- cargo check --target wasm32-unknown-unknown --features graphical --bin openburseg (browser path)
- git diff --check

## Verification

Pending CODER checks.

## Rollback Plan

Revert the scoped implementation commit. No save migration is needed.

## Findings

The commit hook required scope code instead of game. Retain the same implementation allowlist and correct the subject.
- Command: cargo test --features graphical --lib --bin openburseg
- Result: pass
- Evidence: 959 passed, 120 ignored by default, zero failures. Includes winter, summer, leap day and year rollover.
- Scope: library, graphical host and extractor.
- Command: cargo build --features graphical --bin openburseg
- Result: pass
- Evidence: native binary linked on macOS arm64. AppKit probe simulated focus, fullscreen, cursor replacement and exit successfully. Physical Dock hover was not exercised.
- Scope: graphical desktop.
- Command: cargo check --target wasm32-unknown-unknown --features graphical --bin openburseg
- Result: pass
- Evidence: browser target checked. Node tested the browser calendar in America/New_York.
- Scope: browser.
- Command: git diff --check
- Result: pass
- Evidence: no whitespace errors.
- Scope: task files.
- Command: target/cargo/debug/openburseg-source-check
- Result: fail
- Evidence: seven existing documentation diagnostics in unchanged src/bin/multiplayer/input.rs, lines 369 and 373.
- Scope: additional repository-wide inspection.
