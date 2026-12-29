---
id: "202612290852-EK7NR4"
title: "Specify the next four battlefield refactoring tracks"
status: "DOING"
priority: "med"
owner: "DOCS"
revision: 5
origin:
  system: "manual"
depends_on: []
tags:
  - "docs"
task_kind: "docs"
mutation_scope: "docs"
verify:
  - "ap doctor"
  - "node .agentplane/policy/check-routing.mjs"
plan_approval:
  state: "approved"
  updated_at: "2026-12-29T08:52:16.446Z"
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
    body: "Start: Specify command, market, session and presentation boundaries with pinned main comparisons for each implementation stage."
events:
  -
    type: "status"
    at: "2026-12-29T08:52:16.820Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: Specify command, market, session and presentation boundaries with pinned main comparisons for each implementation stage."
doc_version: 3
doc_updated_at: "2026-12-29T08:52:16.820Z"
doc_updated_by: "DOCS"
description: "Write docs/specs/refactoring-07.md with staged implementation, boundaries and per-stage regression comparisons to pinned main. Documentation only."
sections:
  Summary: |-
    Specify the next four battlefield refactoring tracks

    Write docs/specs/refactoring-07.md with staged implementation, boundaries and per-stage regression comparisons to pinned main. Documentation only.
  Scope: |-
    - In scope: Write docs/specs/refactoring-07.md with staged implementation, boundaries and per-stage regression comparisons to pinned main. Documentation only.
    - Out of scope: unrelated refactors not required for "Specify the next four battlefield refactoring tracks".
  Plan: "Map the four requested follow-up areas to current callers and pinned references. Write an English specification with ordered delivery, per-stage campaign comparisons and seat checks. Validate links, command references, routing and repository health. No gameplay changes."
  Verify Steps: "Run node .agentplane/policy/check-routing.mjs and ap doctor. Validate relative file links, pinned revisions, runner options and the per-stage gate for all four tracks. Run git diff --cached --check before committing."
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

Specify the next four battlefield refactoring tracks

Write docs/specs/refactoring-07.md with staged implementation, boundaries and per-stage regression comparisons to pinned main. Documentation only.

## Scope

- In scope: Write docs/specs/refactoring-07.md with staged implementation, boundaries and per-stage regression comparisons to pinned main. Documentation only.
- Out of scope: unrelated refactors not required for "Specify the next four battlefield refactoring tracks".

## Plan

Map the four requested follow-up areas to current callers and pinned references. Write an English specification with ordered delivery, per-stage campaign comparisons and seat checks. Validate links, command references, routing and repository health. No gameplay changes.

## Verify Steps

Run node .agentplane/policy/check-routing.mjs and ap doctor. Validate relative file links, pinned revisions, runner options and the per-stage gate for all four tracks. Run git diff --cached --check before committing.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
