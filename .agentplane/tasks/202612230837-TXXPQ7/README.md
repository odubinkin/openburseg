---
id: "202612230837-TXXPQ7"
title: "Resolve source-check violations on network"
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
  updated_at: "2026-12-23T08:37:52.433Z"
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
    body: "Start: Resolve documented source quality violations within the approved offline scope."
events:
  -
    type: "status"
    at: "2026-12-23T08:37:52.811Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Resolve documented source quality violations within the approved offline scope."
doc_version: 3
doc_updated_at: "2026-12-23T08:37:52.811Z"
doc_updated_by: "CODER"
description: "Complete Rustdoc coverage, preserve direct call paths when splitting files, split bundled notices losslessly, and validate the generated Cargo lockfile with Cargo rather than the source line cap."
sections:
  Summary: "Remove the existing source-check violations on the network branch."
  Scope: "Document flagged Rust declarations, arguments, and returns. Keep TLS and authentication edits limited to comments. Split any authored files exceeding the line cap after documentation and update callers and tests to use the actual new locations. Split the notices bundle without losing text and ship all pieces. Exempt only the generated root Cargo.lock from the source line budget and keep locked Cargo verification."
  Plan: |-
    1. Apply accurate documentation and check file sizes. Move implementation and tests together when needed and update imports.
    2. Split notices, update references and packaging, and define the narrow lockfile line-budget exception.
    3. Run offline checks, record evidence and close the task locally.
  Verify Steps: |-
    1. Run `cargo run --offline --locked -p openburseg-source-check` with zero violations.
    2. Run `cargo test --offline --locked --workspace` and `cargo test --offline --locked -p openburseg --features graphical --bin openburseg`.
    3. Run `cargo fmt --all -- --check`, `git diff --check`, and verify that displaced functions have no test-only compatibility entry points.
    4. Run `node --test web/*.test.cjs` and package a fresh offline debug WASM distribution. Verify all notices are present and their concatenated contents match the original file.
    5. Run `node .agentplane/policy/check-routing.mjs`, `ap doctor`, and check final Git status.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped commits if separately authorized, then rerun the source and packaging checks."
  Findings: ""
id_source: "generated"
---
## Summary

Remove the existing source-check violations on the network branch.

## Scope

Document flagged Rust declarations, arguments, and returns. Keep TLS and authentication edits limited to comments. Split any authored files exceeding the line cap after documentation and update callers and tests to use the actual new locations. Split the notices bundle without losing text and ship all pieces. Exempt only the generated root Cargo.lock from the source line budget and keep locked Cargo verification.

## Plan

1. Apply accurate documentation and check file sizes. Move implementation and tests together when needed and update imports.
2. Split notices, update references and packaging, and define the narrow lockfile line-budget exception.
3. Run offline checks, record evidence and close the task locally.

## Verify Steps

1. Run `cargo run --offline --locked -p openburseg-source-check` with zero violations.
2. Run `cargo test --offline --locked --workspace` and `cargo test --offline --locked -p openburseg --features graphical --bin openburseg`.
3. Run `cargo fmt --all -- --check`, `git diff --check`, and verify that displaced functions have no test-only compatibility entry points.
4. Run `node --test web/*.test.cjs` and package a fresh offline debug WASM distribution. Verify all notices are present and their concatenated contents match the original file.
5. Run `node .agentplane/policy/check-routing.mjs`, `ap doctor`, and check final Git status.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped commits if separately authorized, then rerun the source and packaging checks.

## Findings
