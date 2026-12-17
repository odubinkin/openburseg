---
id: "202612171000-KECQ3E"
title: "Refactoring 05.1 — Reproduce delayed outward wheel coverage"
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
  - "cargo run --locked --release --features graphical,test-support --example render_audit -- --profile-workloads"
  - "cargo test --locked --features graphical,test-support --example render_audit zoom"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T10:00:28.957Z"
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
    body: "Start: Reproduce wheel hold through shared production projection and authored refresh schedules."
events:
  -
    type: "status"
    at: "2026-12-17T10:00:29.693Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Reproduce wheel hold through shared production projection and authored refresh schedules."
doc_version: 3
doc_updated_at: "2026-12-17T10:00:29.693Z"
doc_updated_by: "CODER"
description: "Extract the current wheel accumulator and complete-observation decision as shared host code. Drive authored publish-then-prepare refresh schedules, register a growing-capture workload, and report the baseline hold and its timing independently from rendering."
sections:
  Summary: "Extract the current wheel accumulator and complete-observation decision as shared host code. Drive authored publish-then-prepare refresh schedules, register a growing-capture workload, and report the baseline hold and its timing independently from rendering."
  Scope: "Host projection, synthetic audit fixture and workload driver, and audit baseline evidence. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material."
  Plan: "Share the current host zoom decision with the synthetic audit, reproduce delayed outward coverage with publish-before-prepare and measure growing capture against the existing warm workloads."
  Verify Steps: |-
    - `cargo test --locked --features graphical,test-support --example render_audit zoom`
    - `cargo run --locked --release --features graphical,test-support --example render_audit -- --profile-workloads`
  Verification: "Pending execution and recorded evidence."
  Rollback Plan: "Revert this task's implementation commit if its review gate fails. Keep independent prerequisites and their regression coverage."
  Findings: "Pending implementation review."
id_source: "generated"
---
## Summary

Extract the current wheel accumulator and complete-observation decision as shared host code. Drive authored publish-then-prepare refresh schedules, register a growing-capture workload, and report the baseline hold and its timing independently from rendering.

## Scope

Host projection, synthetic audit fixture and workload driver, and audit baseline evidence. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material.

## Plan

Share the current host zoom decision with the synthetic audit, reproduce delayed outward coverage with publish-before-prepare and measure growing capture against the existing warm workloads.

## Verify Steps

- `cargo test --locked --features graphical,test-support --example render_audit zoom`
- `cargo run --locked --release --features graphical,test-support --example render_audit -- --profile-workloads`

## Verification

Pending execution and recorded evidence.

## Rollback Plan

Revert this task's implementation commit if its review gate fails. Keep independent prerequisites and their regression coverage.

## Findings

Pending implementation review.
