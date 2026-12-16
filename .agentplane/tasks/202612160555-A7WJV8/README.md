---
id: "202612160555-A7WJV8"
title: "Use the system pointer and reuse unchanged production frames"
status: "DOING"
priority: "high"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612160545-YT6WZJ"
tags:
  - "code"
  - "refactoring-01"
task_kind: "code"
mutation_scope: "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T05:55:50.465Z"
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
    at: "2026-12-16T05:55:51.093Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T05:55:51.093Z"
doc_updated_by: "CODER"
description: "Address pointer latency reported in structure menus during the approved frame-publication refactor. Keep the animated selector and the existing modal input and sound path."
sections:
  Summary: |-
    Use the system pointer and reuse unchanged production frames

    Address pointer latency reported in structure menus during the approved frame-publication refactor. Keep the animated selector and the existing modal input and sound path.
  Scope: |-
    - In scope: Address pointer latency reported in structure menus during the approved frame-publication refactor. Keep the animated selector and the existing modal input and sound path.
    - Out of scope: unrelated refactors not required for "Use the system pointer and reuse unchanged production frames".
  Plan: |-
    1. Show the system pointer in production and Starport panels so pointer motion is independent of the game's delivered frames.
    2. Keep the uploaded picture between panel observations and invalidate on new observations or transitions.
    3. Verify both pointer modes, upload counts, retained selection and full native and browser suites.
  Verify Steps: |-
    1. Exercise the active panel on short frames, with a moving mouse and no display observation. Expect the native pointer, unchanged pixels and no extra uploads. Exercise the next observation, a selected card and the return to battlefield.
    2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures.
    3. Run the offline WASM build, node --test web/audio.test.cjs, and Chromium smoke, including the production panel and audio.
    4. Run the source checker and git diff --check. Inspect staged code and tests for proprietary data.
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

Use the system pointer and reuse unchanged production frames

Address pointer latency reported in structure menus during the approved frame-publication refactor. Keep the animated selector and the existing modal input and sound path.

## Scope

- In scope: Address pointer latency reported in structure menus during the approved frame-publication refactor. Keep the animated selector and the existing modal input and sound path.
- Out of scope: unrelated refactors not required for "Use the system pointer and reuse unchanged production frames".

## Plan

1. Show the system pointer in production and Starport panels so pointer motion is independent of the game's delivered frames.
2. Keep the uploaded picture between panel observations and invalidate on new observations or transitions.
3. Verify both pointer modes, upload counts, retained selection and full native and browser suites.

## Verify Steps

1. Exercise the active panel on short frames, with a moving mouse and no display observation. Expect the native pointer, unchanged pixels and no extra uploads. Exercise the next observation, a selected card and the return to battlefield.
2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures.
3. Run the offline WASM build, node --test web/audio.test.cjs, and Chromium smoke, including the production panel and audio.
4. Run the source checker and git diff --check. Inspect staged code and tests for proprietary data.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
