---
id: "202612171300-WRVC49"
title: "Match modern group selection to battlefield graphics"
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
  updated_at: "2026-12-17T13:00:39.474Z"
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
    body: "Start: Update modern selection visuals and cover the new HUD behavior with synthetic tests."
events:
  -
    type: "status"
    at: "2026-12-17T13:00:40.147Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Update modern selection visuals and cover the new HUD behavior with synthetic tests."
doc_version: 3
doc_updated_at: "2026-12-17T13:00:40.147Z"
doc_updated_by: "CODER"
description: "Use radar stroke for drag, stock selection markers and command cursor, and an in-game count next to the portrait. Synthetic tests without ROM assets."
sections:
  Summary: |-
    Match modern group selection to battlefield graphics

    Use radar stroke for drag, stock selection markers and command cursor, and an in-game count next to the portrait. Synthetic tests without ROM assets.
  Scope: |-
    - In scope: Use radar stroke for drag, stock selection markers and command cursor, and an in-game count next to the portrait. Synthetic tests without ROM assets.
    - Out of scope: unrelated refactors not required for "Match modern group selection to battlefield graphics".
  Plan: "Reuse radar outline style, emit native selection pieces for the group, restore command cursor and use HUD digits for live group size. Validate both projection paths on synthetic inputs."
  Verify Steps: |-
    1. Run cargo test --offline --locked -p openburseg --features graphical --lib --bins for synthetic frame, HUD, pointer and regression checks.
    2. Run cargo check --offline --locked -p openburseg --features graphical --bins for native rendering.
    3. Check git diff --cached --check and staged paths for source only, no ROM content.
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

Match modern group selection to battlefield graphics

Use radar stroke for drag, stock selection markers and command cursor, and an in-game count next to the portrait. Synthetic tests without ROM assets.

## Scope

- In scope: Use radar stroke for drag, stock selection markers and command cursor, and an in-game count next to the portrait. Synthetic tests without ROM assets.
- Out of scope: unrelated refactors not required for "Match modern group selection to battlefield graphics".

## Plan

Reuse radar outline style, emit native selection pieces for the group, restore command cursor and use HUD digits for live group size. Validate both projection paths on synthetic inputs.

## Verify Steps

1. Run cargo test --offline --locked -p openburseg --features graphical --lib --bins for synthetic frame, HUD, pointer and regression checks.
2. Run cargo check --offline --locked -p openburseg --features graphical --bins for native rendering.
3. Check git diff --cached --check and staged paths for source only, no ROM content.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
