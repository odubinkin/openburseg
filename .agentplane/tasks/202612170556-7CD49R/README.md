---
id: "202612170556-7CD49R"
title: "Simplify graphics settings and stop zoom-out at the map edge"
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
  updated_at: "2026-12-17T05:56:19.101Z"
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
    body: "Start: apply the requested corrections to the approved Extended display work."
events:
  -
    type: "status"
    at: "2026-12-17T05:56:19.486Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: apply the requested corrections to the approved Extended display work."
doc_version: 3
doc_updated_at: "2026-12-17T05:56:19.486Z"
doc_updated_by: "CODER"
description: "Apply the requested follow-up to adaptive Extended zoom. Remove the world zoom menu row and stop zoom-out when the map fills the longer window axis."
sections:
  Summary: |-
    Simplify graphics settings and stop zoom-out at the map edge

    Apply the requested follow-up to adaptive Extended zoom. Remove the world zoom menu row and stop zoom-out when the map fills the longer window axis.
  Scope: |-
    - In scope: Apply the requested follow-up to adaptive Extended zoom. Remove the world zoom menu row and stop zoom-out when the map fills the longer window axis.
    - Out of scope: unrelated refactors not required for "Simplify graphics settings and stop zoom-out at the map edge".
  Plan: "Remove the world zoom control from Graphics. Keep wheel zoom and constrain the zoom-out endpoint to the longer viewport axis. Update affected regression tests and usage documentation."
  Verify Steps: "Run source checks, library and graphical host tests, and the desktop and WebGL render audits. Verify the Graphics rows, both map sizes and the zoom-out limit. Review staged changes and public provenance."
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

Simplify graphics settings and stop zoom-out at the map edge

Apply the requested follow-up to adaptive Extended zoom. Remove the world zoom menu row and stop zoom-out when the map fills the longer window axis.

## Scope

- In scope: Apply the requested follow-up to adaptive Extended zoom. Remove the world zoom menu row and stop zoom-out when the map fills the longer window axis.
- Out of scope: unrelated refactors not required for "Simplify graphics settings and stop zoom-out at the map edge".

## Plan

Remove the world zoom control from Graphics. Keep wheel zoom and constrain the zoom-out endpoint to the longer viewport axis. Update affected regression tests and usage documentation.

## Verify Steps

Run source checks, library and graphical host tests, and the desktop and WebGL render audits. Verify the Graphics rows, both map sizes and the zoom-out limit. Review staged changes and public provenance.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
