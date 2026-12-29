---
id: "202612290612-WR8RXH"
title: "Detail campaign refactoring from concrete main differences"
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
  updated_at: "2026-12-29T06:13:01.989Z"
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
    body: "Start: Compare concrete rule changes and specify implementation slices."
events:
  -
    type: "status"
    at: "2026-12-29T06:13:02.777Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: Compare concrete rule changes and specify implementation slices."
doc_version: 3
doc_updated_at: "2026-12-29T06:18:37.061Z"
doc_updated_by: "DOCS"
description: "Replace discovery and historical audit requirements with evidence-backed implementation work in docs/specs/refactoring-06.md"
sections:
  Summary: |-
    Detail campaign refactoring from concrete main differences

    Replace discovery and historical audit requirements with evidence-backed implementation work in docs/specs/refactoring-06.md
  Scope: |-
    - In scope: Replace discovery and historical audit requirements with evidence-backed implementation work in docs/specs/refactoring-06.md.
    - Out of scope: unrelated refactors not required for "Detail campaign refactoring from concrete main differences".
  Plan: "Compare main paths and current implementations, replace discovery with concrete fixes, keep forward-only ROM hygiene, check links and docs."
  Verify Steps: "Check main evidence and paired acceptance cases, remove retrospective audit and discovery tasks, verify relative links, run node .agentplane/policy/check-routing.mjs and ap doctor."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    Command: node .agentplane/policy/check-routing.mjs
    Result: pass
    Evidence: policy routing OK
    Command: ap doctor
    Result: pass
    Evidence: zero warnings and errors
    Command: git diff --check
    Result: pass
    Evidence: no whitespace errors. Checked main 624b6e8 against network source. S1-S4 and N1-N8 present. Static behavior comparison only. No claim of runtime parity.
    Scope: docs/specs/refactoring-06.md
    Links: 41 relative targets resolved including network.md and gameplay modules. Removed historical audit requirements.
id_source: "generated"
---
## Summary

Detail campaign refactoring from concrete main differences

Replace discovery and historical audit requirements with evidence-backed implementation work in docs/specs/refactoring-06.md

## Scope

- In scope: Replace discovery and historical audit requirements with evidence-backed implementation work in docs/specs/refactoring-06.md.
- Out of scope: unrelated refactors not required for "Detail campaign refactoring from concrete main differences".

## Plan

Compare main paths and current implementations, replace discovery with concrete fixes, keep forward-only ROM hygiene, check links and docs.

## Verify Steps

Check main evidence and paired acceptance cases, remove retrospective audit and discovery tasks, verify relative links, run node .agentplane/policy/check-routing.mjs and ap doctor.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Command: node .agentplane/policy/check-routing.mjs
Result: pass
Evidence: policy routing OK
Command: ap doctor
Result: pass
Evidence: zero warnings and errors
Command: git diff --check
Result: pass
Evidence: no whitespace errors. Checked main 624b6e8 against network source. S1-S4 and N1-N8 present. Static behavior comparison only. No claim of runtime parity.
Scope: docs/specs/refactoring-06.md
Links: 41 relative targets resolved including network.md and gameplay modules. Removed historical audit requirements.
