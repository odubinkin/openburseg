---
id: "202612290625-W1CWFF"
title: "Preserve the network title menu in the campaign specification"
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
  updated_at: "2026-12-29T06:25:23.638Z"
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
    body: "Start: Retain the current menu and clarify the campaign comparison boundary."
events:
  -
    type: "status"
    at: "2026-12-29T06:25:24.259Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: Retain the current menu and clarify the campaign comparison boundary."
doc_version: 3
doc_updated_at: "2026-12-29T06:25:50.445Z"
doc_updated_by: "DOCS"
description: "Update refactoring-06.md to retain the current main menu and require exact main parity for the single-player campaign."
sections:
  Summary: |-
    Preserve the network title menu in the campaign specification

    Update refactoring-06.md to retain the current main menu and require exact main parity for the single-player campaign.
  Scope: |-
    - In scope: Update refactoring-06.md to retain the current main menu and require exact main parity for the single-player campaign.
    - Out of scope: unrelated refactors not required for "Preserve the network title menu in the campaign specification".
  Plan: "Preserve network menu, update S1 and acceptance gates, check links and documentation."
  Verify Steps: "Check S1 and steps 01-02 for preserved menu and exact campaign parity. Validate links, git diff --check, node .agentplane/policy/check-routing.mjs and ap doctor."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    Command: git diff --check
    Result: pass
    Evidence: S1 preserves the existing menu and steps 01-02 retain campaign parity.
    Command: node .agentplane/policy/check-routing.mjs
    Result: pass
    Evidence: policy routing OK.
    Command: ap doctor
    Result: pass
    Evidence: no errors or warnings.
    Scope: docs/specs/refactoring-06.md
    Links: all 39 relative targets exist.
id_source: "generated"
---
## Summary

Preserve the network title menu in the campaign specification

Update refactoring-06.md to retain the current main menu and require exact main parity for the single-player campaign.

## Scope

- In scope: Update refactoring-06.md to retain the current main menu and require exact main parity for the single-player campaign.
- Out of scope: unrelated refactors not required for "Preserve the network title menu in the campaign specification".

## Plan

Preserve network menu, update S1 and acceptance gates, check links and documentation.

## Verify Steps

Check S1 and steps 01-02 for preserved menu and exact campaign parity. Validate links, git diff --check, node .agentplane/policy/check-routing.mjs and ap doctor.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Command: git diff --check
Result: pass
Evidence: S1 preserves the existing menu and steps 01-02 retain campaign parity.
Command: node .agentplane/policy/check-routing.mjs
Result: pass
Evidence: policy routing OK.
Command: ap doctor
Result: pass
Evidence: no errors or warnings.
Scope: docs/specs/refactoring-06.md
Links: all 39 relative targets exist.
