---
id: "202612170624-BTHSWP"
title: "Apply Extended display filters to the battlefield pixel grid"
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
  updated_at: "2026-12-17T06:24:17.749Z"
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
    body: "Start: correct Extended effect and sampling behavior in the approved display work."
events:
  -
    type: "status"
    at: "2026-12-17T06:24:18.134Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: correct Extended effect and sampling behavior in the approved display work."
doc_version: 3
doc_updated_at: "2026-12-17T06:24:18.134Z"
doc_updated_by: "CODER"
description: "Make the selected sampling and effects visible in Extended gameplay by rendering a bounded filter source for the same world rectangle. Preserve direct rendering when filters are off."
sections:
  Summary: |-
    Apply Extended display filters to the battlefield pixel grid

    Make the selected sampling and effects visible in Extended gameplay by rendering a bounded filter source for the same world rectangle. Preserve direct rendering when filters are off.
  Scope: |-
    - In scope: Make the selected sampling and effects visible in Extended gameplay by rendering a bounded filter source for the same world rectangle. Preserve direct rendering when filters are off.
    - Out of scope: unrelated refactors not required for "Apply Extended display filters to the battlefield pixel grid".
  Plan: "Use world pixel targets when filtering is enabled, preserve the full viewport and HUD placement, bound upscaler inputs and validate normal gameplay and fades."
  Verify Steps: "Run source checks and host tests. Verify Extended sampling, every effect, terrain overlap, and bounded targets in desktop and WebGL audits. Run browser smoke and staged provenance."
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

Apply Extended display filters to the battlefield pixel grid

Make the selected sampling and effects visible in Extended gameplay by rendering a bounded filter source for the same world rectangle. Preserve direct rendering when filters are off.

## Scope

- In scope: Make the selected sampling and effects visible in Extended gameplay by rendering a bounded filter source for the same world rectangle. Preserve direct rendering when filters are off.
- Out of scope: unrelated refactors not required for "Apply Extended display filters to the battlefield pixel grid".

## Plan

Use world pixel targets when filtering is enabled, preserve the full viewport and HUD placement, bound upscaler inputs and validate normal gameplay and fades.

## Verify Steps

Run source checks and host tests. Verify Extended sampling, every effect, terrain overlap, and bounded targets in desktop and WebGL audits. Run browser smoke and staged provenance.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
