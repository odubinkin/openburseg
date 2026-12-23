---
id: "202612231308-2DSCXH"
title: "Show unloading harvesters and give starting yards full health in multiplayer"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "cargo test --offline"
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T13:08:13.496Z"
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
    body: "Start: Restore multiplayer unloading visuals and full starting yard health."
events:
  -
    type: "status"
    at: "2026-12-23T13:08:14.205Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Restore multiplayer unloading visuals and full starting yard health."
doc_version: 3
doc_updated_at: "2026-12-23T13:08:14.205Z"
doc_updated_by: "CODER"
description: "Preserve refinery platform rendering on network seats and start multiplayer yards at full health. Keep solo gameplay intact and use synthetic tests."
sections:
  Summary: "Network refinery display and starting yard health."
  Scope: "Multiplayer projection, seat scene, starting yard initialization and synthetic regression tests only."
  Plan: "Expose the refinery platform pose without restoring map occupancy. Initialize network yards at full health. Test host and guest behavior with synthetic assets and run solo regressions."
  Verify Steps: "Run cargo test --offline for synthetic refinery, starting health and solo regressions. Run git diff --check on the task files."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped implementation commit."
  Findings: "Existing relay edits and dependency updates are unrelated and excluded."
id_source: "generated"
---
## Summary

Network refinery display and starting yard health.

## Scope

Multiplayer projection, seat scene, starting yard initialization and synthetic regression tests only.

## Plan

Expose the refinery platform pose without restoring map occupancy. Initialize network yards at full health. Test host and guest behavior with synthetic assets and run solo regressions.

## Verify Steps

Run cargo test --offline for synthetic refinery, starting health and solo regressions. Run git diff --check on the task files.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped implementation commit.

## Findings

Existing relay edits and dependency updates are unrelated and excluded.
