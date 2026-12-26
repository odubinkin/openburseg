---
id: "202612260630-17BE7B"
title: "Match adaptive pointer size and contrast to the game HUD"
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
  updated_at: "2026-12-26T06:31:02.019Z"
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
    body: "Start: Prepare original white cursor artwork and local approval previews, with no commits until approved."
events:
  -
    type: "status"
    at: "2026-12-26T06:31:02.404Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Prepare original white cursor artwork and local approval previews, with no commits until approved."
doc_version: 3
doc_updated_at: "2026-12-26T06:31:02.404Z"
doc_updated_by: "CODER"
description: "Author larger white move and entry pointers, check synthetic rendering and present local comparisons for user review before any commit."
sections:
  Summary: |-
    Match adaptive pointer size and contrast to the game HUD

    Author larger white move and entry pointers, check synthetic rendering and present local comparisons for user review before any commit.
  Scope: |-
    - In scope: Author larger white move and entry pointers, check synthetic rendering and present local comparisons for user review before any commit.
    - Out of scope: unrelated refactors not required for "Match adaptive pointer size and contrast to the game HUD".
  Plan: "Redraw both contextual icons as 32px white pointers with dark contours. Verify projected tiles, show local comparisons and wait for approval before any git commit."
  Verify Steps: |-
    1. Run offline synthetic cursor and pointer tests. Verify 32px frame, hotspot, palette and tile coverage.
    2. Compare local original cursors with authored art at 1x and enlarged on light and dark backgrounds. Keep comparisons ignored and require user approval before committing.
    3. Check git diff --check and status for asset exclusion.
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

Match adaptive pointer size and contrast to the game HUD

Author larger white move and entry pointers, check synthetic rendering and present local comparisons for user review before any commit.

## Scope

- In scope: Author larger white move and entry pointers, check synthetic rendering and present local comparisons for user review before any commit.
- Out of scope: unrelated refactors not required for "Match adaptive pointer size and contrast to the game HUD".

## Plan

Redraw both contextual icons as 32px white pointers with dark contours. Verify projected tiles, show local comparisons and wait for approval before any git commit.

## Verify Steps

1. Run offline synthetic cursor and pointer tests. Verify 32px frame, hotspot, palette and tile coverage.
2. Compare local original cursors with authored art at 1x and enlarged on light and dark backgrounds. Keep comparisons ignored and require user approval before committing.
3. Check git diff --check and status for asset exclusion.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
