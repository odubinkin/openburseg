---
id: "202612161752-82JGP5"
title: "Rendering 09 - Retain panel and campaign scenes through fades"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 4
origin:
  system: "manual"
depends_on:
  - "202612161752-VNQR7J"
  - "202612161752-WFXB2A"
tags:
  - "code"
verify:
  - "cargo test --locked -p openburseg --lib scheduler::replay_tests"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T18:20:18.524Z"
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
    body: "Start: Implement and validate Retain panel and campaign scenes through fades with synthetic resources."
events:
  -
    type: "status"
    at: "2026-12-16T18:20:19.120Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement and validate Retain panel and campaign scenes through fades with synthetic resources."
doc_version: 3
doc_updated_at: "2026-12-16T18:20:19.120Z"
doc_updated_by: "CODER"
description: "Implement docs/specs/refactoring-03.md block 09. Compare all fade steps and routes, timing and restored state without raster snapshots. Preserve data-free distribution."
sections:
  Summary: |-
    Rendering 09 - Retain panel and campaign scenes through fades

    Implement docs/specs/refactoring-03.md block 09. Compare all fade steps and routes, timing and restored state without raster snapshots. Preserve data-free distribution.
  Scope: |-
    - In scope: Implement docs/specs/refactoring-03.md block 09. Compare all fade steps and routes, timing and restored state without raster snapshots. Preserve data-free distribution.
    - Out of scope: unrelated refactors not required for "Rendering 09 - Retain panel and campaign scenes through fades".
  Plan: |-
    1. Implement the change for "Rendering 09 - Retain panel and campaign scenes through fades".
    2. Run required checks and capture verification evidence.
    3. Finalize task findings and finish with traceable commit metadata.
  Verify Steps: |-
    1. Run `python3 -B tools/provenance.py public` and inspect staged changes for embedded data.
    2. Run `cargo test --locked -p openburseg --lib scheduler::replay_tests` and require deterministic replay.
    3. Compare all fade steps and routes, timing and restored state without raster snapshots per block 9 of docs/specs/refactoring-03.md. Record measured coverage and failures separately.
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

Rendering 09 - Retain panel and campaign scenes through fades

Implement docs/specs/refactoring-03.md block 09. Compare all fade steps and routes, timing and restored state without raster snapshots. Preserve data-free distribution.

## Scope

- In scope: Implement docs/specs/refactoring-03.md block 09. Compare all fade steps and routes, timing and restored state without raster snapshots. Preserve data-free distribution.
- Out of scope: unrelated refactors not required for "Rendering 09 - Retain panel and campaign scenes through fades".

## Plan

1. Implement the change for "Rendering 09 - Retain panel and campaign scenes through fades".
2. Run required checks and capture verification evidence.
3. Finalize task findings and finish with traceable commit metadata.

## Verify Steps

1. Run `python3 -B tools/provenance.py public` and inspect staged changes for embedded data.
2. Run `cargo test --locked -p openburseg --lib scheduler::replay_tests` and require deterministic replay.
3. Compare all fade steps and routes, timing and restored state without raster snapshots per block 9 of docs/specs/refactoring-03.md. Record measured coverage and failures separately.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
