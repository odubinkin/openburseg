---
id: "202612311057-CP09F4"
title: "Publish OpenBurseg v0.5.1 from dev on main"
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
  updated_at: "2026-12-31T13:18:40.858Z"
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
    body: "Start: Repair source quality and verify the approved patch release on main."
events:
  -
    type: "status"
    at: "2026-12-31T13:18:41.363Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Repair source quality and verify the approved patch release on main."
doc_version: 3
doc_updated_at: "2026-12-31T13:18:41.363Z"
doc_updated_by: "CODER"
description: "Merge dev into main, bump Cargo version, publish concise notes and annotated tag, verify release."
sections:
  Summary: |-
    Publish OpenBurseg v0.5.1 from dev on main

    Merge dev into main, bump Cargo version, publish concise notes and annotated tag, verify release.
  Scope: |-
    - In scope: Merge dev into main, bump Cargo version, publish concise notes and annotated tag, verify release.
    - Out of scope: unrelated refactors not required for "Publish OpenBurseg v0.5.1 from dev on main".
  Plan: "Release plan: version=0.5.1, tag=v0.5.1, scope=repair dev CI, merge dev into main with Cargo bump and concise changelog, push main and annotated tag, monitor GitHub release."
  Verify Steps: "Run locked source-check, formatting and parity tests, verify dev CI, merge parents, Cargo version and concise release notes. Check main CI before pushing the annotated tag. Verify Desktop release and six archives."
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

Publish OpenBurseg v0.5.1 from dev on main

Merge dev into main, bump Cargo version, publish concise notes and annotated tag, verify release.

## Scope

- In scope: Merge dev into main, bump Cargo version, publish concise notes and annotated tag, verify release.
- Out of scope: unrelated refactors not required for "Publish OpenBurseg v0.5.1 from dev on main".

## Plan

Release plan: version=0.5.1, tag=v0.5.1, scope=repair dev CI, merge dev into main with Cargo bump and concise changelog, push main and annotated tag, monitor GitHub release.

## Verify Steps

Run locked source-check, formatting and parity tests, verify dev CI, merge parents, Cargo version and concise release notes. Check main CI before pushing the annotated tag. Verify Desktop release and six archives.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
