---
id: "202612161212-Q1WDZA"
title: "Fix initial deployment zoom coverage classification"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 6
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "git diff --check"
  - "python3 tools/test_coverage.py public --offline --browser"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T12:12:56.411Z"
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
    at: "2026-12-16T12:12:59.876Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T12:12:59.876Z"
doc_updated_by: "CODER"
description: "Move the coverage exclusion from the initial scale call to its unreachable error return so the public coverage report counts successful zoom initialization."
sections:
  Summary: |-
    Fix initial deployment zoom coverage classification

    Move the coverage exclusion from the initial scale call to its unreachable error return so the public coverage report counts successful zoom initialization.
  Scope: |-
    - In scope: Move the coverage exclusion from the initial scale call to its unreachable error return so the public coverage report counts successful zoom initialization.
    - Out of scope: unrelated refactors not required for "Fix initial deployment zoom coverage classification".
  Plan: "Replace the initial scale call’s inline error propagation with an explicit error return and move the exclusion to that return. Preserve the error value and verify the existing public coverage and browser checks offline."
  Verify Steps: |-
    1. Run `python3 tools/test_coverage.py public --offline --browser` and confirm it publishes its coverage report and passes the browser smoke test. Inspect `target/coverage/public/lines.lcov` and the summary to confirm the initial scale call records hits while only the error return is excluded.
    2. Run `git diff --check` to verify whitespace.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the task implementation commit to restore the original inline error propagation."
  Findings: ""
id_source: "generated"
---
## Summary

Fix initial deployment zoom coverage classification

Move the coverage exclusion from the initial scale call to its unreachable error return so the public coverage report counts successful zoom initialization.

## Scope

- In scope: Move the coverage exclusion from the initial scale call to its unreachable error return so the public coverage report counts successful zoom initialization.
- Out of scope: unrelated refactors not required for "Fix initial deployment zoom coverage classification".

## Plan

Replace the initial scale call’s inline error propagation with an explicit error return and move the exclusion to that return. Preserve the error value and verify the existing public coverage and browser checks offline.

## Verify Steps

1. Run `python3 tools/test_coverage.py public --offline --browser` and confirm it publishes its coverage report and passes the browser smoke test. Inspect `target/coverage/public/lines.lcov` and the summary to confirm the initial scale call records hits while only the error return is excluded.
2. Run `git diff --check` to verify whitespace.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the task implementation commit to restore the original inline error propagation.

## Findings
