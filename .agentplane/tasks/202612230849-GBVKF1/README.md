---
id: "202612230849-GBVKF1"
title: "Normalize workspace Rust formatting"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 4
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T08:50:09.617Z"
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
    body: "Start: Apply workspace formatting and split over-budget modules while preserving behavior."
events:
  -
    type: "status"
    at: "2026-12-23T08:50:09.992Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Apply workspace formatting and split over-budget modules while preserving behavior."
doc_version: 3
doc_updated_at: "2026-12-23T08:50:09.992Z"
doc_updated_by: "CODER"
description: "Apply rustfmt and split files that would exceed the source-check size limit without changing runtime behavior or keeping test-only compatibility wrappers."
sections:
  Summary: "Normalize workspace Rust formatting and retain the source line limit."
  Scope: "Format the Rust workspace, including existing transport code, and split only source or test files pushed over 1,000 lines. Preserve production behavior. Move tests and calls to restructured modules without compatibility entry points. The rustls warning is tracked separately."
  Plan: |-
    1. Apply rustfmt and use source-check diagnostics to locate oversized files.
    2. Move cohesive code or test groups into modules and update their callers.
    3. Verify offline and record a standalone formatting commit.
  Verify Steps: |-
    1. Run `cargo fmt --all -- --check` and `cargo run --offline --locked -p openburseg-source-check`.
    2. Run `cargo test --offline --locked --workspace`, `cargo test --offline --locked -p openburseg --features graphical --bin openburseg`, and `node --test web/*.test.cjs`.
    3. Check the WASM graphical target with offline Cargo, review the decomposition and test imports, and run `git diff --check`, `ap doctor`, and the routing check.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the formatting commit if separately authorized, then rerun validation."
  Findings: ""
id_source: "generated"
---
## Summary

Normalize workspace Rust formatting and retain the source line limit.

## Scope

Format the Rust workspace, including existing transport code, and split only source or test files pushed over 1,000 lines. Preserve production behavior. Move tests and calls to restructured modules without compatibility entry points. The rustls warning is tracked separately.

## Plan

1. Apply rustfmt and use source-check diagnostics to locate oversized files.
2. Move cohesive code or test groups into modules and update their callers.
3. Verify offline and record a standalone formatting commit.

## Verify Steps

1. Run `cargo fmt --all -- --check` and `cargo run --offline --locked -p openburseg-source-check`.
2. Run `cargo test --offline --locked --workspace`, `cargo test --offline --locked -p openburseg --features graphical --bin openburseg`, and `node --test web/*.test.cjs`.
3. Check the WASM graphical target with offline Cargo, review the decomposition and test imports, and run `git diff --check`, `ap doctor`, and the routing check.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the formatting commit if separately authorized, then rerun validation.

## Findings
