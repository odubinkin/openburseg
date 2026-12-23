---
id: "202612230535-V1TDRC"
title: "Gate web intro on Web Audio activation"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 6
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T05:35:21.813Z"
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
    body: "Start: Gate web startup on audio activation and test immediate and blocked playback."
events:
  -
    type: "status"
    at: "2026-12-23T05:35:28.254Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Gate web startup on audio activation and test immediate and blocked playback."
doc_version: 3
doc_updated_at: "2026-12-23T05:36:30.586Z"
doc_updated_by: "CODER"
description: "Attempt immediate audio startup and show Click to start before the intro when autoplay is blocked."
sections:
  Summary: |-
    Gate web intro on Web Audio activation

    Attempt immediate audio startup and show Click to start before the intro when autoplay is blocked.
  Scope: |-
    - In scope: Attempt immediate audio startup and show Click to start before the intro when autoplay is blocked.
    - Out of scope: unrelated refactors not required for "Gate web intro on Web Audio activation".
  Plan: "CODER will resume the browser audio context immediately, wait before intro playback if suspended, provide Click to start and cover both paths with local tests."
  Verify Steps: |-
    1. Run node --test web/*.test.cjs for automatic startup, suspended audio and gesture recovery.
    2. Run node --check tools/smoke_web.cjs and git diff --check for integration and patch hygiene. Review startup order and Rust formatting if touched.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: "Formatting review: rustfmt --edition 2021 --check src/bin/audio_output/web.rs reports the same render call wrap on HEAD and working copy. Normalize that line during the file formatting check."
id_source: "generated"
---
## Summary

Gate web intro on Web Audio activation

Attempt immediate audio startup and show Click to start before the intro when autoplay is blocked.

## Scope

- In scope: Attempt immediate audio startup and show Click to start before the intro when autoplay is blocked.
- Out of scope: unrelated refactors not required for "Gate web intro on Web Audio activation".

## Plan

CODER will resume the browser audio context immediately, wait before intro playback if suspended, provide Click to start and cover both paths with local tests.

## Verify Steps

1. Run node --test web/*.test.cjs for automatic startup, suspended audio and gesture recovery.
2. Run node --check tools/smoke_web.cjs and git diff --check for integration and patch hygiene. Review startup order and Rust formatting if touched.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Formatting review: rustfmt --edition 2021 --check src/bin/audio_output/web.rs reports the same render call wrap on HEAD and working copy. Normalize that line during the file formatting check.
