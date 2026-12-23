---
id: "202612231316-DCP03R"
title: "Allow building entry with friendly attacks disabled and release 0.4.4"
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
  updated_at: "2026-12-23T13:17:00.510Z"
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
    body: "Start: Preserve valid facility orders in both control schemes, test protection and publish the approved patch tag."
events:
  -
    type: "status"
    at: "2026-12-23T13:17:00.900Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Preserve valid facility orders in both control schemes, test protection and publish the approved patch tag."
doc_version: 3
doc_updated_at: "2026-12-23T13:17:00.900Z"
doc_updated_by: "CODER"
description: "Keep valid refinery, repair and capture orders while blocking friendly attacks. Test controls and publish v0.4.4."
sections:
  Summary: |-
    Allow building entry with friendly attacks disabled and release 0.4.4

    Keep valid refinery, repair and capture orders while blocking friendly attacks. Test controls and publish v0.4.4.
  Scope: |-
    - In scope: Keep valid refinery, repair and capture orders while blocking friendly attacks. Test controls and publish v0.4.4.
    - Out of scope: unrelated refactors not required for "Allow building entry with friendly attacks disabled and release 0.4.4".
  Plan: "Use existing entry rules in both input paths. Cover mixed groups and capture. Release plan: version=0.4.4, tag=v0.4.4, scope=OpenBurseg Cargo package, desktop release notes and Git tag."
  Verify Steps: |-
    1. Run cargo test --offline --locked --workspace --features graphical to check facility orders, capture, mixed groups and protected buildings.
    2. Check Cargo metadata, release notes, git diff --check and remote v0.4.4 tag parity.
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

Allow building entry with friendly attacks disabled and release 0.4.4

Keep valid refinery, repair and capture orders while blocking friendly attacks. Test controls and publish v0.4.4.

## Scope

- In scope: Keep valid refinery, repair and capture orders while blocking friendly attacks. Test controls and publish v0.4.4.
- Out of scope: unrelated refactors not required for "Allow building entry with friendly attacks disabled and release 0.4.4".

## Plan

Use existing entry rules in both input paths. Cover mixed groups and capture. Release plan: version=0.4.4, tag=v0.4.4, scope=OpenBurseg Cargo package, desktop release notes and Git tag.

## Verify Steps

1. Run cargo test --offline --locked --workspace --features graphical to check facility orders, capture, mixed groups and protected buildings.
2. Check Cargo metadata, release notes, git diff --check and remote v0.4.4 tag parity.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
