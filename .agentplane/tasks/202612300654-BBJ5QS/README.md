---
id: "202612300654-BBJ5QS"
title: "Remove software renderer and adopt Hardware Classic as reference"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612300654-1JVA87"
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-30T06:54:57.123Z"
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
    body: "Start: continue direct-mode task in current checkout."
events:
  -
    type: "status"
    at: "2026-12-30T07:06:10.253Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-30T07:06:10.253Z"
doc_updated_by: "CODER"
description: "Only after successful exact pixel parity on all scenarios remove CPU renderer including fallback and test compositor, migrate audits to Classic and validate desktop and web."
sections:
  Summary: |-
    Remove software renderer and adopt Hardware Classic as reference

    Only after successful exact pixel parity on all scenarios remove CPU renderer including fallback and test compositor, migrate audits to Classic and validate desktop and web.
  Scope: |-
    - In scope: Only after successful exact pixel parity on all scenarios remove CPU renderer including fallback and test compositor, migrate audits to Classic and validate desktop and web.
    - Out of scope: unrelated refactors not required for "Remove software renderer and adopt Hardware Classic as reference".
  Plan: "After full parity remove software renderer, fallback, reference compositor and overrides. Retain source preparation, migrate tests, docs and tools to Classic, verify desktop and Web."
  Verify Steps: "Run locked offline Rust tests and desktop and Web render audits. Verify no software mode or CPU reference renderer remains and Extended matches Classic on shared content."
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

Remove software renderer and adopt Hardware Classic as reference

Only after successful exact pixel parity on all scenarios remove CPU renderer including fallback and test compositor, migrate audits to Classic and validate desktop and web.

## Scope

- In scope: Only after successful exact pixel parity on all scenarios remove CPU renderer including fallback and test compositor, migrate audits to Classic and validate desktop and web.
- Out of scope: unrelated refactors not required for "Remove software renderer and adopt Hardware Classic as reference".

## Plan

After full parity remove software renderer, fallback, reference compositor and overrides. Retain source preparation, migrate tests, docs and tools to Classic, verify desktop and Web.

## Verify Steps

Run locked offline Rust tests and desktop and Web render audits. Verify no software mode or CPU reference renderer remains and Extended matches Classic on shared content.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
