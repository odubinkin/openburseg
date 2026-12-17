---
id: "202612171000-F3TX9S"
title: "Refactoring 05.2 — Present the best complete zoom step"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612171000-KECQ3E"
tags:
  - "code"
verify:
  - "cargo test --locked --features graphical,test-support"
  - "cargo test --locked --features graphical,test-support --example render_audit zoom"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T10:06:04.164Z"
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
    at: "2026-12-17T10:06:04.888Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T10:06:04.888Z"
doc_updated_by: "CODER"
description: "Retain the prepared zoom with its publication, coalesce requests and select a compatible supported projection with the published camera. Preserve input and hit latching, transitions, generations, map fit and resize hold. Convert the reproducer to the release gate."
sections:
  Summary: "Retain the prepared zoom with its publication, coalesce requests and select a compatible supported projection with the published camera. Preserve input and hit latching, transitions, generations, map fit and resize hold. Convert the reproducer to the release gate."
  Scope: "Host renderer, gameplay and pointer integration, capture and view metadata, and synthetic zoom tests/audit. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material."
  Plan: "Pin prepared view preferences to each publication. Resolve complete target or intermediate views against the latest published camera and keep input on the displayed pair. Clear stale intent at presentation boundaries. Validate both directions, varying observation schedules, pause and resize behavior, and compare bounded capture lookahead in the audit."
  Verify Steps: |-
    - `cargo test --locked --features graphical,test-support`
    - `cargo test --locked --features graphical,test-support --example render_audit zoom`
  Verification: "Pending execution and recorded evidence."
  Rollback Plan: "Revert this task's implementation commit if its review gate fails. Keep independent prerequisites and their regression coverage."
  Findings: "Pending implementation review."
id_source: "generated"
---
## Summary

Retain the prepared zoom with its publication, coalesce requests and select a compatible supported projection with the published camera. Preserve input and hit latching, transitions, generations, map fit and resize hold. Convert the reproducer to the release gate.

## Scope

Host renderer, gameplay and pointer integration, capture and view metadata, and synthetic zoom tests/audit. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material.

## Plan

Pin prepared view preferences to each publication. Resolve complete target or intermediate views against the latest published camera and keep input on the displayed pair. Clear stale intent at presentation boundaries. Validate both directions, varying observation schedules, pause and resize behavior, and compare bounded capture lookahead in the audit.

## Verify Steps

- `cargo test --locked --features graphical,test-support`
- `cargo test --locked --features graphical,test-support --example render_audit zoom`

## Verification

Pending execution and recorded evidence.

## Rollback Plan

Revert this task's implementation commit if its review gate fails. Keep independent prerequisites and their regression coverage.

## Findings

Pending implementation review.
