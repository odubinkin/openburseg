---
id: "202612160758-TCGSNC"
title: "Separate the random stream from range behavior in the refactoring plan"
status: "DOING"
priority: "med"
owner: "DOCS"
revision: 6
origin:
  system: "manual"
depends_on: []
tags:
  - "docs"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T07:59:04.778Z"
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
    at: "2026-12-16T07:59:18.522Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T07:59:18.522Z"
doc_updated_by: "DOCS"
description: "Refine the approved refactoring specification with a modern seeded generator, preserved one-byte range semantics, practical caller effects and bounded retry checks. Documentation only."
sections:
  Summary: |-
    Separate the random stream from range behavior in the refactoring plan

    Refine the approved refactoring specification with a modern seeded generator, preserved one-byte range semantics, practical caller effects and bounded retry checks. Documentation only.
  Scope: "Update only docs/specs/refactoring-02.md and task records. No changes to engine, tests, dependencies or assets."
  Plan: "Record the selected stream replacement and retention of byte mapping, check game effects and identify retry dependencies. Validate the updated specification and close the docs task."
  Verify Steps: "Audit range call sites and RNG cycle dependencies. Check distributions across all 256 possible bytes, links, no data literals, and scoped changes. Run git diff --check, node .agentplane/policy/check-routing.mjs and ap doctor, then inspect final status."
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

Separate the random stream from range behavior in the refactoring plan

Refine the approved refactoring specification with a modern seeded generator, preserved one-byte range semantics, practical caller effects and bounded retry checks. Documentation only.

## Scope

Update only docs/specs/refactoring-02.md and task records. No changes to engine, tests, dependencies or assets.

## Plan

Record the selected stream replacement and retention of byte mapping, check game effects and identify retry dependencies. Validate the updated specification and close the docs task.

## Verify Steps

Audit range call sites and RNG cycle dependencies. Check distributions across all 256 possible bytes, links, no data literals, and scoped changes. Run git diff --check, node .agentplane/policy/check-routing.mjs and ap doctor, then inspect final status.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
