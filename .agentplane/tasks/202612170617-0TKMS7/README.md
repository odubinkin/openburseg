---
id: "202612170617-0TKMS7"
title: "Use Fit and retain sampling and effects across pause"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 8
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T06:17:48.889Z"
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
    body: "Start: correct the approved Graphics settings and retain selections across pause."
  -
    author: "CODER"
    body: "Blocked: the device harness still referenced the removed Integer setting."
  -
    author: "CODER"
    body: "Start: update the synthetic device fit check and repeat the approved verification."
events:
  -
    type: "status"
    at: "2026-12-17T06:17:49.271Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: correct the approved Graphics settings and retain selections across pause."
  -
    type: "status"
    at: "2026-12-17T06:19:32.094Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: the device harness still referenced the removed Integer setting."
  -
    type: "status"
    at: "2026-12-17T06:19:32.602Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: update the synthetic device fit check and repeat the approved verification."
doc_version: 3
doc_updated_at: "2026-12-17T06:19:32.602Z"
doc_updated_by: "CODER"
description: "Remove the redundant alignment setting. Retain selected sampling and effect when a frame exceeds the effect budget, with automatic recovery at supported sizes."
sections:
  Summary: |-
    Use Fit and retain sampling and effects across pause

    Remove the redundant alignment setting. Retain selected sampling and effect when a frame exceeds the effect budget, with automatic recovery at supported sizes.
  Scope: |-
    - In scope: Remove the redundant alignment setting. Retain selected sampling and effect when a frame exceeds the effect budget, with automatic recovery at supported sizes.
    - Out of scope: unrelated refactors not required for "Use Fit and retain sampling and effects across pause".
  Plan: "Keep Fit for display geometry. Separate requested effect and sampler from frame-local fallback, reuse failure state until the target or effect changes, and verify menu and rendering behavior."
  Verify Steps: "Run source checks, library and graphical host tests. Run desktop and WebGL render audits for effect fallback and recovery. Run browser smoke for updated Graphics rows and check staged provenance."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: "The first release audit build found an obsolete integer preference in the synthetic fit check. Updated it to assert the Fixed Fit projection and reran the audit."
id_source: "generated"
---
## Summary

Use Fit and retain sampling and effects across pause

Remove the redundant alignment setting. Retain selected sampling and effect when a frame exceeds the effect budget, with automatic recovery at supported sizes.

## Scope

- In scope: Remove the redundant alignment setting. Retain selected sampling and effect when a frame exceeds the effect budget, with automatic recovery at supported sizes.
- Out of scope: unrelated refactors not required for "Use Fit and retain sampling and effects across pause".

## Plan

Keep Fit for display geometry. Separate requested effect and sampler from frame-local fallback, reuse failure state until the target or effect changes, and verify menu and rendering behavior.

## Verify Steps

Run source checks, library and graphical host tests. Run desktop and WebGL render audits for effect fallback and recovery. Run browser smoke for updated Graphics rows and check staged provenance.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

The first release audit build found an obsolete integer preference in the synthetic fit check. Updated it to assert the Fixed Fit projection and reran the audit.
