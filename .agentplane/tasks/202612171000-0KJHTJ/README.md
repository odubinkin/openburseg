---
id: "202612171000-0KJHTJ"
title: "Refactoring 05.5 — Split Extended pixel and display effects"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 4
origin:
  system: "manual"
depends_on:
  - "202612171000-RYJBFE"
tags:
  - "code"
verify:
  - "cargo run --locked --release --features graphical,test-support --example render_audit"
  - "cargo test --locked --features graphical,test-support"
  - "cargo test --locked --features graphical,test-support --example render_audit"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T10:24:51.681Z"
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
    at: "2026-12-17T10:24:52.413Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T10:24:52.413Z"
doc_updated_by: "CODER"
description: "Apply a stationary whole-picture mask before the cursor. Add independent Extended options and desktop migration, preserve the single fixed-screen effect and browser session values, and document controls."
sections:
  Summary: "Apply a stationary whole-picture mask before the cursor. Add independent Extended options and desktop migration, preserve the single fixed-screen effect and browser session values, and document controls."
  Scope: "Renderer output, graphics menu and host settings, README controls, effect and suspension audits. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material."
  Plan: "Apply a stationary whole-picture mask before the cursor. Add independent Extended options and desktop migration, preserve the single fixed-screen effect and browser session values, and document controls."
  Verify Steps: |-
    - `cargo test --locked --features graphical,test-support`
    - `cargo test --locked --features graphical,test-support --example render_audit`
    - `cargo run --locked --release --features graphical,test-support --example render_audit`
  Verification: "Pending execution and recorded evidence."
  Rollback Plan: "Revert this task's implementation commit if its review gate fails. Keep independent prerequisites and their regression coverage."
  Findings: "Pending implementation review."
id_source: "generated"
---
## Summary

Apply a stationary whole-picture mask before the cursor. Add independent Extended options and desktop migration, preserve the single fixed-screen effect and browser session values, and document controls.

## Scope

Renderer output, graphics menu and host settings, README controls, effect and suspension audits. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material.

## Plan

Apply a stationary whole-picture mask before the cursor. Add independent Extended options and desktop migration, preserve the single fixed-screen effect and browser session values, and document controls.

## Verify Steps

- `cargo test --locked --features graphical,test-support`
- `cargo test --locked --features graphical,test-support --example render_audit`
- `cargo run --locked --release --features graphical,test-support --example render_audit`

## Verification

Pending execution and recorded evidence.

## Rollback Plan

Revert this task's implementation commit if its review gate fails. Keep independent prerequisites and their regression coverage.

## Findings

Pending implementation review.
