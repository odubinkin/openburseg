---
id: "202612210521-6A4F2K"
title: "Stabilize Windows waveOut streaming"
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
  updated_at: "2026-12-21T05:21:22.922Z"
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
    body: "Start: Stabilize Windows playback under delayed device notifications and test queue timing."
events:
  -
    type: "status"
    at: "2026-12-21T05:21:27.394Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Stabilize Windows playback under delayed device notifications and test queue timing."
doc_version: 3
doc_updated_at: "2026-12-21T05:21:27.394Z"
doc_updated_by: "CODER"
description: "Reduce Windows audio underruns and test queue timing without changing other audio backends."
sections:
  Summary: |-
    Stabilize Windows waveOut streaming

    Reduce Windows audio underruns and test queue timing without changing other audio backends.
  Scope: |-
    - In scope: Reduce Windows audio underruns and test queue timing without changing other audio backends.
    - Out of scope: unrelated refactors not required for "Stabilize Windows waveOut streaming".
  Plan: "Prime the waveOut queue, add headroom for scheduling delays and bound completion retries. Test Windows queue behavior locally and review the platform boundary."
  Verify Steps: |-
    1. Run cargo test --offline --features graphical --bin openburseg audio_output to check audio streaming and simulated Windows timing.
    2. Run git diff --check and inspect the audio diff for Windows-only runtime changes. Native Windows listening remains a follow-up on this Mac.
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

Stabilize Windows waveOut streaming

Reduce Windows audio underruns and test queue timing without changing other audio backends.

## Scope

- In scope: Reduce Windows audio underruns and test queue timing without changing other audio backends.
- Out of scope: unrelated refactors not required for "Stabilize Windows waveOut streaming".

## Plan

Prime the waveOut queue, add headroom for scheduling delays and bound completion retries. Test Windows queue behavior locally and review the platform boundary.

## Verify Steps

1. Run cargo test --offline --features graphical --bin openburseg audio_output to check audio streaming and simulated Windows timing.
2. Run git diff --check and inspect the audio diff for Windows-only runtime changes. Native Windows listening remains a follow-up on this Mac.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
