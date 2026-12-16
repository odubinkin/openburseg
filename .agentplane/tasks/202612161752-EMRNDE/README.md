---
id: "202612161752-EMRNDE"
title: "Rendering 08 - Scale HUD and expose display settings"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 4
origin:
  system: "manual"
depends_on:
  - "202612161752-THJ7X4"
  - "202612161752-WFXB2A"
tags:
  - "code"
verify:
  - "cargo test --locked -p openburseg --lib scheduler::replay_tests"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T18:16:37.297Z"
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
    body: "Start: Implement and validate Scale HUD and expose display settings with synthetic resources."
events:
  -
    type: "status"
    at: "2026-12-16T18:16:37.932Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement and validate Scale HUD and expose display settings with synthetic resources."
doc_version: 3
doc_updated_at: "2026-12-16T18:16:37.932Z"
doc_updated_by: "CODER"
description: "Implement docs/specs/refactoring-03.md block 08. Check radar, independent scaling, focus, saves and paused switching. Preserve data-free distribution."
sections:
  Summary: |-
    Rendering 08 - Scale HUD and expose display settings

    Implement docs/specs/refactoring-03.md block 08. Check radar, independent scaling, focus, saves and paused switching. Preserve data-free distribution.
  Scope: |-
    - In scope: Implement docs/specs/refactoring-03.md block 08. Check radar, independent scaling, focus, saves and paused switching. Preserve data-free distribution.
    - Out of scope: unrelated refactors not required for "Rendering 08 - Scale HUD and expose display settings".
  Plan: |-
    1. Implement the change for "Rendering 08 - Scale HUD and expose display settings".
    2. Run required checks and capture verification evidence.
    3. Finalize task findings and finish with traceable commit metadata.
  Verify Steps: |-
    1. Run `python3 -B tools/provenance.py public` and inspect staged changes for embedded data.
    2. Run `cargo test --locked -p openburseg --lib scheduler::replay_tests` and require deterministic replay.
    3. Check radar, independent scaling, focus, saves and paused switching per block 8 of docs/specs/refactoring-03.md. Record measured coverage and failures separately.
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

Rendering 08 - Scale HUD and expose display settings

Implement docs/specs/refactoring-03.md block 08. Check radar, independent scaling, focus, saves and paused switching. Preserve data-free distribution.

## Scope

- In scope: Implement docs/specs/refactoring-03.md block 08. Check radar, independent scaling, focus, saves and paused switching. Preserve data-free distribution.
- Out of scope: unrelated refactors not required for "Rendering 08 - Scale HUD and expose display settings".

## Plan

1. Implement the change for "Rendering 08 - Scale HUD and expose display settings".
2. Run required checks and capture verification evidence.
3. Finalize task findings and finish with traceable commit metadata.

## Verify Steps

1. Run `python3 -B tools/provenance.py public` and inspect staged changes for embedded data.
2. Run `cargo test --locked -p openburseg --lib scheduler::replay_tests` and require deterministic replay.
3. Check radar, independent scaling, focus, saves and paused switching per block 8 of docs/specs/refactoring-03.md. Record measured coverage and failures separately.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
