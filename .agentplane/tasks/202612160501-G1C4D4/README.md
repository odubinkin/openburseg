---
id: "202612160501-G1C4D4"
title: "Keep the battlefield fault test effective with cached repaints"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612160441-7BN7BV"
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T05:01:37.993Z"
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
    at: "2026-12-16T05:01:38.644Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T05:01:38.644Z"
doc_updated_by: "CODER"
description: "Invalidate the cached texture in the host test when injecting invalid live resources, then run all Rust and browser suites."
sections:
  Summary: "The full test run exposed a fault injection that needs a fresh raster after replacing fixed host resources."
  Scope: "src/bin/host/tests.rs and task artifacts. Use the existing local asset harness."
  Plan: "Invalidate the cached resource during test-only fault injection and run the full suite."
  Verify Steps: |-
    1. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect the host fault and all other tests to pass.
    2. Run node --test web/audio.test.cjs and the packaged WASM browser smoke test. Expect audio and native-compatible input behavior.
    3. Run git diff --check and verify that only the fault injection and task records changed.
  Verification: "Pending."
  Rollback Plan: "Revert the scoped regression test change."
  Findings: "Pending verification."
id_source: "generated"
---
## Summary

The full test run exposed a fault injection that needs a fresh raster after replacing fixed host resources.

## Scope

src/bin/host/tests.rs and task artifacts. Use the existing local asset harness.

## Plan

Invalidate the cached resource during test-only fault injection and run the full suite.

## Verify Steps

1. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect the host fault and all other tests to pass.
2. Run node --test web/audio.test.cjs and the packaged WASM browser smoke test. Expect audio and native-compatible input behavior.
3. Run git diff --check and verify that only the fault injection and task records changed.

## Verification

Pending.

## Rollback Plan

Revert the scoped regression test change.

## Findings

Pending verification.
