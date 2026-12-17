---
id: "202612170533-5V5TWR"
title: "Default to Extended with adaptive zoom, percentage HUD and stable pause fades"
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
  updated_at: "2026-12-17T05:34:06.795Z"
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
    body: "Start: apply the approved pause projection and adaptive world and HUD preferences."
  -
    author: "CODER"
    body: "Blocked: Synthetic whole-map capture exposed an extra border pixel after outward rounding."
  -
    author: "CODER"
    body: "Start: clip whole-map capture to the playable extent and repeat device checks."
events:
  -
    type: "status"
    at: "2026-12-17T05:34:07.183Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: apply the approved pause projection and adaptive world and HUD preferences."
  -
    type: "status"
    at: "2026-12-17T05:41:02.978Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Synthetic whole-map capture exposed an extra border pixel after outward rounding."
  -
    type: "status"
    at: "2026-12-17T05:41:03.943Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: clip whole-map capture to the playable extent and repeat device checks."
doc_version: 3
doc_updated_at: "2026-12-17T05:41:03.943Z"
doc_updated_by: "CODER"
description: "Keep battlefield projection during pause and resume, default to native Extended, fit world between whole map and Classic, derive 50 to 150 percent HUD from Classic, verify native and WebGL behavior without embedding pack content."
sections:
  Summary: |-
    Default to Extended with adaptive zoom, percentage HUD and stable pause fades

    Keep battlefield projection during pause and resume, default to native Extended, fit world between whole map and Classic, derive 50 to 150 percent HUD from Classic, verify native and WebGL behavior without embedding pack content.
  Scope: |-
    - In scope: Keep battlefield projection during pause and resume, default to native Extended, fit world between whole map and Classic, derive 50 to 150 percent HUD from Classic, verify native and WebGL behavior without embedding pack content.
    - Out of scope: unrelated refactors not required for "Default to Extended with adaptive zoom, percentage HUD and stable pause fades".
  Plan: "Use Classic fit as the default and maximum world zoom, fit the playable map at minimum, scale HUD from 50 to 150 percent in five point steps, keep Extended on pause and resume, update settings and tests."
  Verify Steps: |-
    1. Check source rules, run library and graphical host tests for map fit, HUD percentages, zoom, pause and reset.
    2. Run release desktop and WebGL render audits plus default browser smoke through the existing loader.
    3. Review staged text and run python3 -B tools/provenance.py public.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    Command: target/cargo/release/examples/render_audit
    Result: fail
    Evidence: Whole-map projection rounded the exclusive edge up to 2017 instead of 2016.
    Scope: Bound outward capture to the playable cells of each region.
id_source: "generated"
---
## Summary

Default to Extended with adaptive zoom, percentage HUD and stable pause fades

Keep battlefield projection during pause and resume, default to native Extended, fit world between whole map and Classic, derive 50 to 150 percent HUD from Classic, verify native and WebGL behavior without embedding pack content.

## Scope

- In scope: Keep battlefield projection during pause and resume, default to native Extended, fit world between whole map and Classic, derive 50 to 150 percent HUD from Classic, verify native and WebGL behavior without embedding pack content.
- Out of scope: unrelated refactors not required for "Default to Extended with adaptive zoom, percentage HUD and stable pause fades".

## Plan

Use Classic fit as the default and maximum world zoom, fit the playable map at minimum, scale HUD from 50 to 150 percent in five point steps, keep Extended on pause and resume, update settings and tests.

## Verify Steps

1. Check source rules, run library and graphical host tests for map fit, HUD percentages, zoom, pause and reset.
2. Run release desktop and WebGL render audits plus default browser smoke through the existing loader.
3. Review staged text and run python3 -B tools/provenance.py public.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Command: target/cargo/release/examples/render_audit
Result: fail
Evidence: Whole-map projection rounded the exclusive edge up to 2017 instead of 2016.
Scope: Bound outward capture to the playable cells of each region.
