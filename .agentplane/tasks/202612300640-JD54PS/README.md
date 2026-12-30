---
id: "202612300640-JD54PS"
title: "Localize game timestamps and improve macOS fullscreen and pointer behavior"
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
events:
  -
    type: "status"
    at: "2026-12-30T06:41:13.360Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: implement local calendar labels and macOS game window fixes."
doc_version: 3
doc_updated_at: "2026-12-30T06:41:13.360Z"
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
  Findings: "Interactive macOS behavior requires a graphical session."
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

Interactive macOS behavior requires a graphical session.
