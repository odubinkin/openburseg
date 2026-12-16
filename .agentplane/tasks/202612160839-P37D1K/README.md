---
id: "202612160839-P37D1K"
title: "Isolate remaining world and campaign constraints"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612160839-7293RT"
tags:
  - "code"
  - "refactoring-02"
verify:
  - "Run marker reuse, latches, deployment timing and output, animation boundaries, route order and exterior probes, and field edge and contact tests. Require fixed-stream replay equivalence."
  - "python3 tools/test_coverage.py full --offline"
  - "python3 tools/test_coverage.py public --offline --browser"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T09:54:59.257Z"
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
    at: "2026-12-16T11:06:09.643Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T11:06:09.643Z"
doc_updated_by: "CODER"
description: "Extract marker refresh and transition rules, preserve animation admission and route limits, reuse route storage, profile detour alternatives, and remove temporary field registration snapshots where order remains exact. Keep visible choices subject to separate approval."
sections:
  Summary: |-
    Isolate remaining world and campaign constraints

    Extract marker refresh and transition rules, preserve animation admission and route limits, reuse route storage, profile detour alternatives, and remove temporary field registration snapshots where order remains exact. Keep visible choices subject to separate approval.
  Scope: |-
    - In scope: Extract marker refresh and transition rules, preserve animation admission and route limits, reuse route storage, profile detour alternatives, and remove temporary field registration snapshots where order remains exact. Keep visible choices subject to separate approval.
    - Out of scope: unrelated refactors not required for "Isolate remaining world and campaign constraints".
  Plan: "Separate marker, deployment, terrain admission, routing and field registration work into exact, separately measured changes. Keep the existing display transition rules and choose optional representations only with evidence."
  Verify Steps: |-
    1. Extract and test the marker refresh predicate, including released slots and retained latches. Compare alternate refresh behavior as a test-only option and keep the existing visual rule unless a separate change is approved.
    2. Verify deployment download observation counts, region overlap, partial redraw and zoom sampling. Preserve terrain admission at 162–164, timer ordering and replacement. Record evidence before any incremental counting change.
    3. Reuse route capacity and visit field footprints directly while preserving route limits, signed edges, sentinel and contact order. Profile any proposed alternative to the detour visited set.
    4. Run native reference, source checker, workspace, graphical host, public browser, ignored extractor and full local checks after the changes.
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

Isolate remaining world and campaign constraints

Extract marker refresh and transition rules, preserve animation admission and route limits, reuse route storage, profile detour alternatives, and remove temporary field registration snapshots where order remains exact. Keep visible choices subject to separate approval.

## Scope

- In scope: Extract marker refresh and transition rules, preserve animation admission and route limits, reuse route storage, profile detour alternatives, and remove temporary field registration snapshots where order remains exact. Keep visible choices subject to separate approval.
- Out of scope: unrelated refactors not required for "Isolate remaining world and campaign constraints".

## Plan

Separate marker, deployment, terrain admission, routing and field registration work into exact, separately measured changes. Keep the existing display transition rules and choose optional representations only with evidence.

## Verify Steps

1. Extract and test the marker refresh predicate, including released slots and retained latches. Compare alternate refresh behavior as a test-only option and keep the existing visual rule unless a separate change is approved.
2. Verify deployment download observation counts, region overlap, partial redraw and zoom sampling. Preserve terrain admission at 162–164, timer ordering and replacement. Record evidence before any incremental counting change.
3. Reuse route capacity and visit field footprints directly while preserving route limits, signed edges, sentinel and contact order. Profile any proposed alternative to the detour visited set.
4. Run native reference, source checker, workspace, graphical host, public browser, ignored extractor and full local checks after the changes.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

- The production panel keeps its neighboring-marker suppression rule. An authored comparison bypassed the rule and changed the restored sprite while preserving both latches, the pulse period, and the publication identity. The normal path suppresses again when the blocking slot is reused.
- The territory palette uses its own observation clock. Territory redraws publish the same partial slices, then promote the prepared banks on the final observation. A complete authored deployment checked all nine region removals, region overlap, the region-7 slot, focus clear, partial initial zoom, and all 16 zoom steps and waits.
- An authored queue kernel ran nine rotated, warmed samples of 524,288 installs and consumes. Fresh allocation measured 21.81 ns median (21.09–22.33), retained capacity 6.38 ns (6.12–10.59), and the inline-array kernel 5.47 ns (5.38–6.35). The latter is an isolated comparison and does not establish a mission improvement. The route search retains its signed probes, two phases and guard.
- Registration copies the actor's cell, owner, kind and history before callbacks. Both callers stream footprint probes, including the west-edge borrow and repeated origin rule. Terrain admission still counts eligible clips, with 162–164 cases, same-origin replacement, removal and newest timer verified on authored inputs.
