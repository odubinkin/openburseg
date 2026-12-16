---
id: "202612161428-MH8MFH"
title: "Set local application version to 0.2.4"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612161428-FRTHBB"
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T14:43:30.465Z"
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
    body: "Start: Release plan: version=0.2.4, tag=none, scope=local application manifest and lockfile parity without publication"
events:
  -
    type: "status"
    at: "2026-12-16T14:43:30.841Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Release plan: version=0.2.4, tag=none, scope=local application manifest and lockfile parity without publication"
doc_version: 3
doc_updated_at: "2026-12-16T14:43:30.841Z"
doc_updated_by: "CODER"
description: "Set local application version to 0.2.4 in the saves branch, without publication or embedded game data."
sections:
  Summary: "Release plan: version=0.2.4, tag=none, scope=local application manifest and lockfile parity without publication"
  Scope: "Local saves branch, application and synthetic tests only. No ROM data."
  Plan: "Release plan: version=0.2.4, tag=none, scope=local application manifest and lockfile parity without publication"
  Verify Steps: |-
    1. Run `cargo test --offline --locked -p openburseg --features graphical` and check for regressions.
    2. Review changes for this acceptance criterion: Release plan: version=0.2.4, tag=none, scope=local application manifest and lockfile parity without publication. Check that no game data was embedded.
  Verification: "Pending execution."
  Rollback Plan: "Revert the scoped commit."
  Findings: "No issues identified during planning."
id_source: "generated"
---
## Summary

Release plan: version=0.2.4, tag=none, scope=local application manifest and lockfile parity without publication

## Scope

Local saves branch, application and synthetic tests only. No ROM data.

## Plan

Release plan: version=0.2.4, tag=none, scope=local application manifest and lockfile parity without publication

## Verify Steps

1. Run `cargo test --offline --locked -p openburseg --features graphical` and check for regressions.
2. Review changes for this acceptance criterion: Release plan: version=0.2.4, tag=none, scope=local application manifest and lockfile parity without publication. Check that no game data was embedded.

## Verification

Pending execution.

## Rollback Plan

Revert the scoped commit.

## Findings

No issues identified during planning.
