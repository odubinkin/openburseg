---
id: "202612161752-THJ7X4"
title: "Rendering 07 - Capture Extended terrain and world pieces"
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
  updated_at: "2026-12-16T18:12:49.022Z"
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
    body: "Start: Implement and validate Capture Extended terrain and world pieces with synthetic resources."
events:
  -
    type: "status"
    at: "2026-12-16T18:12:49.636Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement and validate Capture Extended terrain and world pieces with synthetic resources."
doc_version: 3
doc_updated_at: "2026-12-16T18:12:49.636Z"
doc_updated_by: "CODER"
description: "Implement docs/specs/refactoring-03.md block 07. Verify 640 by 360 coverage at 3x, four margins, clipping, zoom and picking. Preserve data-free distribution."
sections:
  Summary: |-
    Rendering 07 - Capture Extended terrain and world pieces

    Implement docs/specs/refactoring-03.md block 07. Verify 640 by 360 coverage at 3x, four margins, clipping, zoom and picking. Preserve data-free distribution.
  Scope: |-
    - In scope: Implement docs/specs/refactoring-03.md block 07. Verify 640 by 360 coverage at 3x, four margins, clipping, zoom and picking. Preserve data-free distribution.
    - Out of scope: unrelated refactors not required for "Rendering 07 - Capture Extended terrain and world pieces".
  Plan: |-
    1. Implement the change for "Rendering 07 - Capture Extended terrain and world pieces".
    2. Run required checks and capture verification evidence.
    3. Finalize task findings and finish with traceable commit metadata.
  Verify Steps: |-
    1. Run `python3 -B tools/provenance.py public` and inspect staged changes for embedded data.
    2. Run `cargo test --locked -p openburseg --lib scheduler::replay_tests` and require deterministic replay.
    3. Verify 640 by 360 coverage at 3x, four margins, clipping, zoom and picking per block 7 of docs/specs/refactoring-03.md. Record measured coverage and failures separately.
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

Rendering 07 - Capture Extended terrain and world pieces

Implement docs/specs/refactoring-03.md block 07. Verify 640 by 360 coverage at 3x, four margins, clipping, zoom and picking. Preserve data-free distribution.

## Scope

- In scope: Implement docs/specs/refactoring-03.md block 07. Verify 640 by 360 coverage at 3x, four margins, clipping, zoom and picking. Preserve data-free distribution.
- Out of scope: unrelated refactors not required for "Rendering 07 - Capture Extended terrain and world pieces".

## Plan

1. Implement the change for "Rendering 07 - Capture Extended terrain and world pieces".
2. Run required checks and capture verification evidence.
3. Finalize task findings and finish with traceable commit metadata.

## Verify Steps

1. Run `python3 -B tools/provenance.py public` and inspect staged changes for embedded data.
2. Run `cargo test --locked -p openburseg --lib scheduler::replay_tests` and require deterministic replay.
3. Verify 640 by 360 coverage at 3x, four margins, clipping, zoom and picking per block 7 of docs/specs/refactoring-03.md. Record measured coverage and failures separately.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
