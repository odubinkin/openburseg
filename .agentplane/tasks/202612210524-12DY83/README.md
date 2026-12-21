---
id: "202612210524-12DY83"
title: "Bump OpenBurseg patch version to 0.4.2"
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
  updated_at: "2026-12-21T05:24:37.636Z"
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
    body: "Start: Apply the approved local patch bump and validate Cargo version parity."
events:
  -
    type: "status"
    at: "2026-12-21T05:24:38.579Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Apply the approved local patch bump and validate Cargo version parity."
doc_version: 3
doc_updated_at: "2026-12-21T05:24:38.579Z"
doc_updated_by: "CODER"
description: "Update only the openburseg package version in Cargo.toml and Cargo.lock and check parity offline. No publication or tagging."
sections:
  Summary: |-
    Bump OpenBurseg patch version to 0.4.2

    Update only the openburseg package version in Cargo.toml and Cargo.lock and check parity offline. No publication or tagging.
  Scope: |-
    - In scope: Update only the openburseg package version in Cargo.toml and Cargo.lock and check parity offline. No publication or tagging.
    - Out of scope: unrelated refactors not required for "Bump OpenBurseg patch version to 0.4.2".
  Plan: "Release plan: version=0.4.2, tag=none, scope=local Cargo version bump only. Verify package metadata and unchanged dependencies."
  Verify Steps: |-
    1. Run cargo metadata --offline --locked --format-version 1 --no-deps and confirm openburseg 0.4.2.
    2. Compare both Cargo files with HEAD for a single version substitution each and run git diff --check.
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

Bump OpenBurseg patch version to 0.4.2

Update only the openburseg package version in Cargo.toml and Cargo.lock and check parity offline. No publication or tagging.

## Scope

- In scope: Update only the openburseg package version in Cargo.toml and Cargo.lock and check parity offline. No publication or tagging.
- Out of scope: unrelated refactors not required for "Bump OpenBurseg patch version to 0.4.2".

## Plan

Release plan: version=0.4.2, tag=none, scope=local Cargo version bump only. Verify package metadata and unchanged dependencies.

## Verify Steps

1. Run cargo metadata --offline --locked --format-version 1 --no-deps and confirm openburseg 0.4.2.
2. Compare both Cargo files with HEAD for a single version substitution each and run git diff --check.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
