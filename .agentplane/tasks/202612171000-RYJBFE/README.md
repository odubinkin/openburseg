---
id: "202612171000-RYJBFE"
title: "Refactoring 05.4 — Filter transparent HUD groups on the GPU"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 4
origin:
  system: "manual"
depends_on:
  - "202612171000-CZSZB4"
tags:
  - "code"
verify:
  - "cargo run --locked --release --features graphical,test-support --example render_audit"
  - "cargo test --locked --features graphical,test-support --example render_audit"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T10:16:55.273Z"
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
    at: "2026-12-17T10:16:56.093Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T10:16:56.093Z"
doc_updated_by: "CODER"
description: "Resolve accepted HUD groups independently of placement with transparent coverage, shared backing limits, invalidation, effects, and fallback. Integrate group pixel verification and transfer checks."
sections:
  Summary: "Resolve accepted HUD groups independently of placement with transparent coverage, shared backing limits, invalidation, effects, and fallback. Integrate group pixel verification and transfer checks."
  Scope: "Renderer HUD groups, palette resolve, layer filters, metrics, and composition audit. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material."
  Plan: "Resolve accepted HUD groups independently of placement with transparent coverage, shared backing limits, invalidation, effects, and fallback. Integrate group pixel verification and transfer checks."
  Verify Steps: |-
    - `cargo test --locked --features graphical,test-support --example render_audit`
    - `cargo run --locked --release --features graphical,test-support --example render_audit`
  Verification: "Pending execution and recorded evidence."
  Rollback Plan: "Revert this task's implementation commit if its review gate fails. Keep independent prerequisites and their regression coverage."
  Findings: "Pending implementation review."
id_source: "generated"
---
## Summary

Resolve accepted HUD groups independently of placement with transparent coverage, shared backing limits, invalidation, effects, and fallback. Integrate group pixel verification and transfer checks.

## Scope

Renderer HUD groups, palette resolve, layer filters, metrics, and composition audit. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material.

## Plan

Resolve accepted HUD groups independently of placement with transparent coverage, shared backing limits, invalidation, effects, and fallback. Integrate group pixel verification and transfer checks.

## Verify Steps

- `cargo test --locked --features graphical,test-support --example render_audit`
- `cargo run --locked --release --features graphical,test-support --example render_audit`

## Verification

Pending execution and recorded evidence.

## Rollback Plan

Revert this task's implementation commit if its review gate fails. Keep independent prerequisites and their regression coverage.

## Findings

Pending implementation review.
