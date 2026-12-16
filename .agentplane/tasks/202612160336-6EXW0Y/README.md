---
id: "202612160336-6EXW0Y"
title: "Fix the capture coverage exclusion in public CI"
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
  - "cargo run --locked --offline -p openburseg-source-check"
  - "git diff --check"
  - "python3 tools/test_coverage.py public --offline"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T03:36:33.025Z"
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
    at: "2026-12-16T03:36:38.642Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T03:36:38.642Z"
doc_updated_by: "CODER"
description: "Separate the building capture reveal error return from the successful call so LLVM coverage can count the call consistently while retaining the unreachable error return exclusion."
sections:
  Summary: "Fix the coverage reporting failure after a successful building capture."
  Scope: "Change the error propagation and exclusion placement in src/world/construction/lifecycle.rs. Keep the coverage checker strict and preserve capture behavior."
  Plan: "Split the capture reveal error return from the successful call, retain the justified exclusion on the error return, and verify public coverage and source quality offline."
  Verify Steps: |-
    1. Run `python3 tools/test_coverage.py public --offline` and confirm it writes the public coverage report without rejecting the capture exclusion.
    2. Run `cargo run --locked --offline -p openburseg-source-check` and verify source layout and Rustdoc checks pass.
    3. Run `git diff --check` to detect patch whitespace errors.
  Verification: "Pending execution."
  Rollback Plan: "Revert the scoped source change to restore the previous capture expression and marker."
  Findings: "Linux CI counted the marked question-mark line as covered. The existing macOS report assigned that line zero hits."
id_source: "generated"
---
## Summary

Fix the coverage reporting failure after a successful building capture.

## Scope

Change the error propagation and exclusion placement in src/world/construction/lifecycle.rs. Keep the coverage checker strict and preserve capture behavior.

## Plan

Split the capture reveal error return from the successful call, retain the justified exclusion on the error return, and verify public coverage and source quality offline.

## Verify Steps

1. Run `python3 tools/test_coverage.py public --offline` and confirm it writes the public coverage report without rejecting the capture exclusion.
2. Run `cargo run --locked --offline -p openburseg-source-check` and verify source layout and Rustdoc checks pass.
3. Run `git diff --check` to detect patch whitespace errors.

## Verification

Pending execution.

## Rollback Plan

Revert the scoped source change to restore the previous capture expression and marker.

## Findings

Linux CI counted the marked question-mark line as covered. The existing macOS report assigned that line zero hits.
