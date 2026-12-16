---
id: "202612161744-K00RDW"
title: "Specify the native Macroquad rendering migration"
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
  - "git diff --cached --check"
  - "node .agentplane/policy/check-routing.mjs"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T17:45:05.450Z"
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
    at: "2026-12-16T17:45:10.118Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T17:45:10.118Z"
doc_updated_by: "DOCS"
description: "Write docs/specs/refactoring-03.md against main at 662893b on graphics-refactoring. Detail staged rendering changes, parity, extended view, input, verification, rollback and safeguards against committing game data. Documentation only."
sections:
  Summary: |-
    Specify the native Macroquad rendering migration

    Write docs/specs/refactoring-03.md against main at 662893b on graphics-refactoring. Detail staged rendering changes, parity, extended view, input, verification, rollback and safeguards against committing game data. Documentation only.
  Scope: |-
    - In scope: Write docs/specs/refactoring-03.md against main at 662893b on graphics-refactoring. Detail staged rendering changes, parity, extended view, input, verification, rollback and safeguards against committing game data. Documentation only.
    - Out of scope: unrelated refactors not required for "Specify the native Macroquad rendering migration".
  Plan: "1. Review the rendering and viewport boundaries at 662893b and distinguish the separate display filter branch. 2. Write a numbered English specification in docs/specs/refactoring-03.md with dependencies, compatibility, validation, data handling and rollback per delivery block. 3. Validate references, provenance and documentation checks, review the staged text and close the task locally."
  Verify Steps: |-
    1. Check relative links and line anchors against the checkout and review ordered work blocks for acceptance, rollback, visibility and local-only data rules.
    2. Run node .agentplane/policy/check-routing.mjs, ap doctor and python3 -B tools/provenance.py public. Require success and separately inspect documentation outside the scan.
    3. Stage only the spec and this task record. Check git diff --cached --check, review staged paths and content for data and confirm git status --short --untracked-files=all after closure.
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

Specify the native Macroquad rendering migration

Write docs/specs/refactoring-03.md against main at 662893b on graphics-refactoring. Detail staged rendering changes, parity, extended view, input, verification, rollback and safeguards against committing game data. Documentation only.

## Scope

- In scope: Write docs/specs/refactoring-03.md against main at 662893b on graphics-refactoring. Detail staged rendering changes, parity, extended view, input, verification, rollback and safeguards against committing game data. Documentation only.
- Out of scope: unrelated refactors not required for "Specify the native Macroquad rendering migration".

## Plan

1. Review the rendering and viewport boundaries at 662893b and distinguish the separate display filter branch. 2. Write a numbered English specification in docs/specs/refactoring-03.md with dependencies, compatibility, validation, data handling and rollback per delivery block. 3. Validate references, provenance and documentation checks, review the staged text and close the task locally.

## Verify Steps

1. Check relative links and line anchors against the checkout and review ordered work blocks for acceptance, rollback, visibility and local-only data rules.
2. Run node .agentplane/policy/check-routing.mjs, ap doctor and python3 -B tools/provenance.py public. Require success and separately inspect documentation outside the scan.
3. Stage only the spec and this task record. Check git diff --cached --check, review staged paths and content for data and confirm git status --short --untracked-files=all after closure.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
