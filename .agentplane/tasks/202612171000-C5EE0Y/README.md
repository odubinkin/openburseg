---
id: "202612171000-C5EE0Y"
title: "Refactoring 05.6 — Measure world filtering and backing reuse"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 4
origin:
  system: "manual"
depends_on:
  - "202612171000-0KJHTJ"
  - "202612171000-F3TX9S"
tags:
  - "code"
verify:
  - "cargo run --locked --release --features graphical,test-support --example render_audit"
  - "cargo run --locked --release --features graphical,test-support --example render_audit -- --profile-workloads"
  - "cargo test --locked --features graphical,test-support --example render_audit"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T10:39:20.477Z"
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
    at: "2026-12-17T10:39:21.195Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T10:39:21.195Z"
doc_updated_by: "CODER"
description: "Compare direct centered Scale2x/3x Nearest with the capped reference and independent ideal pixels. Measure both sweep directions and cached idle. Test reuse if allocations justify it and retain only qualified paths."
sections:
  Summary: "Compare direct centered Scale2x/3x Nearest with the capped reference and independent ideal pixels. Measure both sweep directions and cached idle. Test reuse if allocations justify it and retain only qualified paths."
  Scope: "Renderer filter experiments, synthetic tests/workloads, and aggregate qualification evidence. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material."
  Plan: "Compare direct centered Scale2x/3x Nearest with the capped reference and independent ideal pixels. Measure both sweep directions and cached idle. Test reuse if allocations justify it and retain only qualified paths."
  Verify Steps: |-
    - `cargo test --locked --features graphical,test-support --example render_audit`
    - `cargo run --locked --release --features graphical,test-support --example render_audit`
    - `cargo run --locked --release --features graphical,test-support --example render_audit -- --profile-workloads`
  Verification: "Pending execution and recorded evidence."
  Rollback Plan: "Revert this task's implementation commit if its review gate fails. Keep independent prerequisites and their regression coverage."
  Findings: "Pending implementation review."
id_source: "generated"
---
## Summary

Compare direct centered Scale2x/3x Nearest with the capped reference and independent ideal pixels. Measure both sweep directions and cached idle. Test reuse if allocations justify it and retain only qualified paths.

## Scope

Renderer filter experiments, synthetic tests/workloads, and aggregate qualification evidence. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material.

## Plan

Compare direct centered Scale2x/3x Nearest with the capped reference and independent ideal pixels. Measure both sweep directions and cached idle. Test reuse if allocations justify it and retain only qualified paths.

## Verify Steps

- `cargo test --locked --features graphical,test-support --example render_audit`
- `cargo run --locked --release --features graphical,test-support --example render_audit`
- `cargo run --locked --release --features graphical,test-support --example render_audit -- --profile-workloads`

## Verification

Pending execution and recorded evidence.

## Rollback Plan

Revert this task's implementation commit if its review gate fails. Keep independent prerequisites and their regression coverage.

## Findings

Pending implementation review.
