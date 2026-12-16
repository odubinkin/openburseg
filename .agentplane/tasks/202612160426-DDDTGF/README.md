---
id: "202612160426-DDDTGF"
title: "Audit runtime and plan refactoring"
status: "DOING"
priority: "med"
owner: "DOCS"
revision: 5
origin:
  system: "manual"
depends_on: []
tags:
  - "docs"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T04:27:16.168Z"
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
    body: "Start: Trace source and test evidence for the approved refactoring plan."
events:
  -
    type: "status"
    at: "2026-12-16T04:27:21.660Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: Trace source and test evidence for the approved refactoring plan."
doc_version: 3
doc_updated_at: "2026-12-16T04:27:21.660Z"
doc_updated_by: "DOCS"
description: "Document code risks, legacy platform constraints and a staged verification plan in docs/specs/refactoring-01.md."
sections:
  Summary: "Audit current Rust and web paths and prioritize refactoring with evidence."
  Scope: "Only docs/specs/refactoring-01.md and task records. No game changes or network."
  Plan: "Trace runtime and tests, classify hardware assumptions, document phases and acceptance gates, then validate links and documentation."
  Verify Steps: |-
    1. Review docs/specs/refactoring-01.md for source evidence, priorities, compatibility and measurements.
    2. Resolve relative links and run git diff --cached --check for formatting.
    3. Run node .agentplane/policy/check-routing.mjs and ap doctor. Expect success.
  Verification: "Pending documentation checks."
  Rollback Plan: "Revert the specification commit while retaining task history."
  Findings: "Static review only. No benchmark results assumed."
id_source: "generated"
---
## Summary

Audit current Rust and web paths and prioritize refactoring with evidence.

## Scope

Only docs/specs/refactoring-01.md and task records. No game changes or network.

## Plan

Trace runtime and tests, classify hardware assumptions, document phases and acceptance gates, then validate links and documentation.

## Verify Steps

1. Review docs/specs/refactoring-01.md for source evidence, priorities, compatibility and measurements.
2. Resolve relative links and run git diff --cached --check for formatting.
3. Run node .agentplane/policy/check-routing.mjs and ap doctor. Expect success.

## Verification

Pending documentation checks.

## Rollback Plan

Revert the specification commit while retaining task history.

## Findings

Static review only. No benchmark results assumed.
