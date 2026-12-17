---
id: "202612171000-CZSZB4"
title: "Refactoring 05.3 — Audit final Extended composition and layer costs"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 4
origin:
  system: "manual"
depends_on:
  - "202612171000-F3TX9S"
tags:
  - "code"
verify:
  - "cargo run --locked --release --features graphical,test-support --example render_audit"
  - "cargo test --locked --features graphical,test-support --example render_audit"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T10:11:07.770Z"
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
    at: "2026-12-17T10:11:08.491Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T10:11:08.491Z"
doc_updated_by: "CODER"
description: "Drive the actual final composition in a test target. Add independent expected pixels, role coverage and diagnostic fault cases using authored patterns, and distinguish world work from HUD composition counters."
sections:
  Summary: "Drive the actual final composition in a test target. Add independent expected pixels, role coverage and diagnostic fault cases using authored patterns, and distinguish world work from HUD composition counters."
  Scope: "Shared presentation entry and renderer metrics, synthetic final-composition oracles and workload reporting. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material."
  Plan: "Drive the actual final composition in a test target. Add independent expected pixels, role coverage and diagnostic fault cases using authored patterns, and distinguish world work from HUD composition counters."
  Verify Steps: |-
    - `cargo test --locked --features graphical,test-support --example render_audit`
    - `cargo run --locked --release --features graphical,test-support --example render_audit`
  Verification: "Pending execution and recorded evidence."
  Rollback Plan: "Revert this task's implementation commit if its review gate fails. Keep independent prerequisites and their regression coverage."
  Findings: "Pending implementation review."
id_source: "generated"
---
## Summary

Drive the actual final composition in a test target. Add independent expected pixels, role coverage and diagnostic fault cases using authored patterns, and distinguish world work from HUD composition counters.

## Scope

Shared presentation entry and renderer metrics, synthetic final-composition oracles and workload reporting. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material.

## Plan

Drive the actual final composition in a test target. Add independent expected pixels, role coverage and diagnostic fault cases using authored patterns, and distinguish world work from HUD composition counters.

## Verify Steps

- `cargo test --locked --features graphical,test-support --example render_audit`
- `cargo run --locked --release --features graphical,test-support --example render_audit`

## Verification

Pending execution and recorded evidence.

## Rollback Plan

Revert this task's implementation commit if its review gate fails. Keep independent prerequisites and their regression coverage.

## Findings

Pending implementation review.
