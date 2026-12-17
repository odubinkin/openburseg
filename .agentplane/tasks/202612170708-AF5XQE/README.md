---
id: "202612170708-AF5XQE"
title: "Specify battlefield rendering parity and shared radar in Refactoring 04"
status: "DOING"
priority: "med"
owner: "DOCS"
revision: 5
origin:
  system: "manual"
depends_on: []
tags:
  - "docs"
verify:
  - "ap doctor"
  - "git diff --cached --check -- docs/specs/refactoring-04.md"
  - "node .agentplane/policy/check-routing.mjs"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T07:08:47.090Z"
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
    at: "2026-12-17T07:08:55.257Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T07:08:55.257Z"
doc_updated_by: "DOCS"
description: "Document a single procedural radar outline, consistent modern terrain and animation semantics across both Classic renderers and Extended, with measurable parity and optimization gates. Documentation only."
sections:
  Summary: |-
    Specify battlefield rendering parity and shared radar in Refactoring 04

    Document a single procedural radar outline, consistent modern terrain and animation semantics across both Classic renderers and Extended, with measurable parity and optimization gates. Documentation only.
  Scope: |-
    - In scope: Document a single procedural radar outline, consistent modern terrain and animation semantics across both Classic renderers and Extended, with measurable parity and optimization gates. Documentation only.
    - Out of scope: unrelated refactors not required for "Specify battlefield rendering parity and shared radar in Refactoring 04".
  Plan: |-
    1. Trace current draw paths and the separate radar pointer, terrain coverage and audit boundaries.
    2. Specify a common visual contract, migration sequence, conformance tests and measured optimizations in docs/specs/refactoring-04.md.
    3. Validate links, scope and repository checks. Record verification and commit the document with task metadata only.
  Verify Steps: |-
    1. Run node .agentplane/policy/check-routing.mjs and ap doctor. Both must succeed.
    2. Check the relative links and read docs/specs/refactoring-04.md against the three rendering paths. Verify the sole radar outline, cursor asset retirement, unified terrain, transition and performance acceptance criteria.
    3. Run git diff --cached --check -- docs/specs/refactoring-04.md and inspect the staged paths. Only the English specification and this task record may be committed. Exclude all game data and generated asset evidence.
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

Specify battlefield rendering parity and shared radar in Refactoring 04

Document a single procedural radar outline, consistent modern terrain and animation semantics across both Classic renderers and Extended, with measurable parity and optimization gates. Documentation only.

## Scope

- In scope: Document a single procedural radar outline, consistent modern terrain and animation semantics across both Classic renderers and Extended, with measurable parity and optimization gates. Documentation only.
- Out of scope: unrelated refactors not required for "Specify battlefield rendering parity and shared radar in Refactoring 04".

## Plan

1. Trace current draw paths and the separate radar pointer, terrain coverage and audit boundaries.
2. Specify a common visual contract, migration sequence, conformance tests and measured optimizations in docs/specs/refactoring-04.md.
3. Validate links, scope and repository checks. Record verification and commit the document with task metadata only.

## Verify Steps

1. Run node .agentplane/policy/check-routing.mjs and ap doctor. Both must succeed.
2. Check the relative links and read docs/specs/refactoring-04.md against the three rendering paths. Verify the sole radar outline, cursor asset retirement, unified terrain, transition and performance acceptance criteria.
3. Run git diff --cached --check -- docs/specs/refactoring-04.md and inspect the staged paths. Only the English specification and this task record may be committed. Exclude all game data and generated asset evidence.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
