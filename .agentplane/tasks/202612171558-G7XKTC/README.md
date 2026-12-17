---
id: "202612171558-G7XKTC"
title: "Add keyboard, mouse and gamepad reference pages to Controls"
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
  updated_at: "2026-12-17T15:58:57.678Z"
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
    body: "Start: Add both reference pages to the shared Controls submenu and test navigation."
events:
  -
    type: "status"
    at: "2026-12-17T15:58:58.286Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Add both reference pages to the shared Controls submenu and test navigation."
doc_version: 3
doc_updated_at: "2026-12-17T15:58:58.286Z"
doc_updated_by: "CODER"
description: "Keep existing preferences and add read-only control glossaries for startup and pause with Back navigation."
sections:
  Summary: "Provide two read-only Controls reference pages."
  Scope: "Shared startup and pause settings model, rendering and tests. Preserve both mouse options."
  Plan: "Add two read-only Controls references to both menu contexts, preserve existing preferences and verify navigation, rendering and host behavior."
  Verify Steps: |-
    - cargo test --locked -p openburseg --lib pause::
    - cargo test --locked -p openburseg --features graphical --bin openburseg
    - cargo run --locked --target-dir target/source-check -p openburseg-source-check
    - git diff --check
  Verification: "Pending tests and checks."
  Rollback Plan: "Revert the reference page implementation commit."
  Findings: "Use the existing menu font, colors and logical viewport."
id_source: "generated"
---
## Summary

Provide two read-only Controls reference pages.

## Scope

Shared startup and pause settings model, rendering and tests. Preserve both mouse options.

## Plan

Add two read-only Controls references to both menu contexts, preserve existing preferences and verify navigation, rendering and host behavior.

## Verify Steps

- cargo test --locked -p openburseg --lib pause::
- cargo test --locked -p openburseg --features graphical --bin openburseg
- cargo run --locked --target-dir target/source-check -p openburseg-source-check
- git diff --check

## Verification

Pending tests and checks.

## Rollback Plan

Revert the reference page implementation commit.

## Findings

Use the existing menu font, colors and logical viewport.
