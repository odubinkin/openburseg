---
id: "202612160717-B66B2K"
title: "Plan the second Rust engine refactoring"
status: "DOING"
priority: "med"
owner: "DOCS"
revision: 7
origin:
  system: "manual"
depends_on: []
tags:
  - "docs"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T07:17:31.422Z"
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
    author: "DOCS"
    body: "Start: continue direct-mode task in current checkout."
events:
  -
    type: "status"
    at: "2026-12-16T07:17:37.615Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T07:17:37.615Z"
doc_updated_by: "DOCS"
description: "Audit the current code and tests, identify performance and legacy platform constraints, and document a prioritized Rust refactoring plan with a strict no-embedded-game-data boundary in docs/specs/refactoring-02.md."
sections:
  Summary: |-
    Plan the second Rust engine refactoring

    Audit the current code and tests, identify performance and legacy platform constraints, and document a prioritized Rust refactoring plan with a strict no-embedded-game-data boundary in docs/specs/refactoring-02.md.
  Scope: "Only docs/specs/refactoring-02.md and task records. Read current sources, tests and benchmark evidence locally. No code changes, publication, copied game data or new profiling runs."
  Plan: "1. Compare current Rust code and performance evidence with the previous specification. 2. Trace resource boundaries, legacy arithmetic and remaining costs. 3. Write a staged plan with verification criteria, check all references and record documentation checks."
  Verify Steps: "1. Check each local Markdown link and line anchor against this checkout, check the 1000 line limit and run git diff --cached --check. 2. Review the plan for concrete Rust math alternatives, data-free tests and packaging, measured versus inferred costs and rollback criteria. Confirm no raw data or changes to runtime or test code. 3. Run node .agentplane/policy/check-routing.mjs and ap doctor. Record results and inspect git status --short --untracked-files=all."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: "The earlier specification predates the benchmark. Preserve the distinction between measured and proposed changes and document the limits of fragment detection."
id_source: "generated"
---
## Summary

Plan the second Rust engine refactoring

Audit the current code and tests, identify performance and legacy platform constraints, and document a prioritized Rust refactoring plan with a strict no-embedded-game-data boundary in docs/specs/refactoring-02.md.

## Scope

Only docs/specs/refactoring-02.md and task records. Read current sources, tests and benchmark evidence locally. No code changes, publication, copied game data or new profiling runs.

## Plan

1. Compare current Rust code and performance evidence with the previous specification. 2. Trace resource boundaries, legacy arithmetic and remaining costs. 3. Write a staged plan with verification criteria, check all references and record documentation checks.

## Verify Steps

1. Check each local Markdown link and line anchor against this checkout, check the 1000 line limit and run git diff --cached --check. 2. Review the plan for concrete Rust math alternatives, data-free tests and packaging, measured versus inferred costs and rollback criteria. Confirm no raw data or changes to runtime or test code. 3. Run node .agentplane/policy/check-routing.mjs and ap doctor. Record results and inspect git status --short --untracked-files=all.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

The earlier specification predates the benchmark. Preserve the distinction between measured and proposed changes and document the limits of fragment detection.
