---
id: "202612151124-XNVN32"
title: "Reach complete native Rust line coverage"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-15T11:24:34.127Z"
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
    at: "2026-12-15T11:24:37.709Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-15T11:24:37.709Z"
doc_updated_by: "CODER"
description: "Cover all lines measured by the full suite, using generated fixtures wherever possible. Keep tests that require local stock data excluded from public runs."
sections:
  Summary: |-
    Reach complete native Rust line coverage

    Cover all lines measured by the full suite, using generated fixtures wherever possible. Keep tests that require local stock data excluded from public runs.
  Scope: |-
    - In scope: Cover all lines measured by the full suite, using generated fixtures wherever possible. Keep tests that require local stock data excluded from public runs.
    - Out of scope: unrelated refactors not required for "Reach complete native Rust line coverage".
  Plan: "Measure the offline full-suite baseline, then use LLVM line data to guide tests across the native Rust workspace. Prefer generated assets, and mark tests that require stock game data as ignored with an explicit reason. Verify exact line coverage and the browser smoke in full mode, then run public with game data unavailable."
  Verify Steps: |-
    1. Run python3 tools/test_coverage.py full --offline. Check summary.json for exactly 100% native Rust line coverage with unchanged source scope and confirm browser smoke success.
    2. Run python3 tools/test_coverage.py public --offline with local game data unavailable. Check that all public tests pass and proprietary integration tests are ignored.
    3. Run cargo fmt --all --check, cargo run --locked --offline -p openburseg-source-check, and git diff --check. Review test fixtures and ignore reasons for compliance.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: ""
id_source: "generated"
---
## Summary

Reach complete native Rust line coverage

Cover all lines measured by the full suite, using generated fixtures wherever possible. Keep tests that require local stock data excluded from public runs.

## Scope

- In scope: Cover all lines measured by the full suite, using generated fixtures wherever possible. Keep tests that require local stock data excluded from public runs.
- Out of scope: unrelated refactors not required for "Reach complete native Rust line coverage".

## Plan

Measure the offline full-suite baseline, then use LLVM line data to guide tests across the native Rust workspace. Prefer generated assets, and mark tests that require stock game data as ignored with an explicit reason. Verify exact line coverage and the browser smoke in full mode, then run public with game data unavailable.

## Verify Steps

1. Run python3 tools/test_coverage.py full --offline. Check summary.json for exactly 100% native Rust line coverage with unchanged source scope and confirm browser smoke success.
2. Run python3 tools/test_coverage.py public --offline with local game data unavailable. Check that all public tests pass and proprietary integration tests are ignored.
3. Run cargo fmt --all --check, cargo run --locked --offline -p openburseg-source-check, and git diff --check. Review test fixtures and ignore reasons for compliance.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
