---
id: "202612171000-V1AFRV"
title: "Refactoring 05.7 — Qualify and review Extended rendering and rollback"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 4
origin:
  system: "manual"
depends_on:
  - "202612171000-C5EE0Y"
tags:
  - "code"
verify:
  - "cargo build --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown"
  - "cargo run --locked --release --features graphical,test-support --example render_audit"
  - "cargo run --locked --release --features graphical,test-support --example render_audit -- --profile-workloads"
  - "cargo test --locked --features graphical,test-support"
  - "cargo test --locked --features graphical,test-support --example render_audit"
  - "git diff --check"
  - "node tools/render_audit.cjs target/audit-loader/mq_js_bundle.js"
  - "python3 -B tools/build_web.py --output target/audit-loader"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T10:45:25.313Z"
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
    at: "2026-12-17T10:45:26.043Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T10:45:26.043Z"
doc_updated_by: "CODER"
description: "Exercise desktop and WASM checks, window and DPI matrix, wheel, replay, layer pixels, transfer limits, failure injection, backing and recovery. Review and correct meaningful gaps, document evidence and independent rollback boundaries."
sections:
  Summary: "Exercise desktop and WASM checks, window and DPI matrix, wheel, replay, layer pixels, transfer limits, failure injection, backing and recovery. Review and correct meaningful gaps, document evidence and independent rollback boundaries."
  Scope: "Ordinary audit/launcher and renderer fixes within preceding feature scope, controls and aggregate audit results. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material."
  Plan: "Exercise desktop and WASM checks, window and DPI matrix, wheel, replay, layer pixels, transfer limits, failure injection, backing and recovery. Review and correct meaningful gaps, document evidence and independent rollback boundaries."
  Verify Steps: |-
    - `cargo test --locked --features graphical,test-support`
    - `cargo test --locked --features graphical,test-support --example render_audit`
    - `cargo run --locked --release --features graphical,test-support --example render_audit`
    - `cargo run --locked --release --features graphical,test-support --example render_audit -- --profile-workloads`
    - `cargo build --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown`
    - `python3 -B tools/build_web.py --output target/audit-loader`
    - `node tools/render_audit.cjs target/audit-loader/mq_js_bundle.js`
    - `python3 -B tools/provenance.py public`
    - `git diff --check`
  Verification: "Pending execution and recorded evidence."
  Rollback Plan: "Revert this task's implementation commit if its review gate fails. Keep independent prerequisites and their regression coverage."
  Findings: "Pending implementation review."
id_source: "generated"
---
## Summary

Exercise desktop and WASM checks, window and DPI matrix, wheel, replay, layer pixels, transfer limits, failure injection, backing and recovery. Review and correct meaningful gaps, document evidence and independent rollback boundaries.

## Scope

Ordinary audit/launcher and renderer fixes within preceding feature scope, controls and aggregate audit results. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material.

## Plan

Exercise desktop and WASM checks, window and DPI matrix, wheel, replay, layer pixels, transfer limits, failure injection, backing and recovery. Review and correct meaningful gaps, document evidence and independent rollback boundaries.

## Verify Steps

- `cargo test --locked --features graphical,test-support`
- `cargo test --locked --features graphical,test-support --example render_audit`
- `cargo run --locked --release --features graphical,test-support --example render_audit`
- `cargo run --locked --release --features graphical,test-support --example render_audit -- --profile-workloads`
- `cargo build --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown`
- `python3 -B tools/build_web.py --output target/audit-loader`
- `node tools/render_audit.cjs target/audit-loader/mq_js_bundle.js`
- `python3 -B tools/provenance.py public`
- `git diff --check`

## Verification

Pending execution and recorded evidence.

## Rollback Plan

Revert this task's implementation commit if its review gate fails. Keep independent prerequisites and their regression coverage.

## Findings

Pending implementation review.
