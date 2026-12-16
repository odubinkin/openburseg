---
id: "202612160839-QPZTH1"
title: "Switch to a portable versioned mission generator"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612160839-VCS9QH"
  - "202612160839-VRRQRF"
tags:
  - "code"
  - "refactoring-02"
verify:
  - "Pin native RNG vectors, rollback and repeatability across seeds. Check music draws, stock and idle frequencies and run the existing WASM checks."
  - "python3 tools/test_coverage.py public --offline --browser"
  - "python3 tools/test_coverage.py full --offline"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T09:56:34.678Z"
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
    at: "2026-12-16T10:55:42.441Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T10:55:42.441Z"
doc_updated_by: "CODER"
description: "Separate old seed input from snapshots, switch byte generation independently, preserve GameRandom::range and transaction snapshots, and prove direct loading, menu and campaign continuation with or without audio."
sections:
  Summary: |-
    Switch to a portable versioned mission generator

    Separate old seed input from snapshots, switch byte generation independently, preserve GameRandom::range and transaction snapshots, and prove direct loading, menu and campaign continuation with or without audio.
  Scope: |-
    - In scope: Separate old seed input from snapshots, switch byte generation independently, preserve GameRandom::range and transaction snapshots, and prove direct loading, menu and campaign continuation with or without audio.
    - Out of scope: unrelated refactors not required for "Switch to a portable versioned mission generator".
  Plan: "Separate legacy seed input from full state, then switch to a versioned explicit byte stream after both search gates. Preserve range weights and transaction semantics. Validate authored replay, session continuity and statistical distributions before rebaselining."
  Verify Steps: |-
    1. After bounded searches and exhaustive range proof, use separate seed construction and complete state inspection. Pin native portable byte vectors, draw counts and rollback before updating synthetic replay checkpoints.
    2. Test continuity for menu boot, direct entry and campaign reload with music enabled and disabled. Replace short-cycle expectations with controlled draw tests and compare stock, price and idle frequencies across independent seeds.
    3. Run source checker, workspace, graphical host, ignored extractor, public browser and full local checks. Keep the existing WASM build and smoke checks and record the new native golden replay.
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

Switch to a portable versioned mission generator

Separate old seed input from snapshots, switch byte generation independently, preserve GameRandom::range and transaction snapshots, and prove direct loading, menu and campaign continuation with or without audio.

## Scope

- In scope: Separate old seed input from snapshots, switch byte generation independently, preserve GameRandom::range and transaction snapshots, and prove direct loading, menu and campaign continuation with or without audio.
- Out of scope: unrelated refactors not required for "Switch to a portable versioned mission generator".

## Plan

Separate legacy seed input from full state, then switch to a versioned explicit byte stream after both search gates. Preserve range weights and transaction semantics. Validate authored replay, session continuity and statistical distributions before rebaselining.

## Verify Steps

1. After bounded searches and exhaustive range proof, use separate seed construction and complete state inspection. Pin native portable byte vectors, draw counts and rollback before updating synthetic replay checkpoints.
2. Test continuity for menu boot, direct entry and campaign reload with music enabled and disabled. Replace short-cycle expectations with controlled draw tests and compare stock, price and idle frequencies across independent seeds.
3. Run source checker, workspace, graphical host, ignored extractor, public browser and full local checks. Keep the existing WASM build and smoke checks and record the new native golden replay.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

- Version 1 expands the three authored seed bytes into a little-endian 64-bit state. The stream emits each SplitMix64 word low byte first. Rollback copies include the state, remaining byte count, and unread bytes. Portable vectors cover zero and nonzero inputs across a word boundary.
- The existing inclusive range contract still passed all 16,777,216 byte and bound combinations. Across 262,144 trials from 32 authored seeds, the favored stock indexes retained their doubled weight. The 100–120 price band occurred at 40.791%, the mean multiplier was 109.948%, and the idle turn share was 18.893%.
- Menu, direct load and warm reload passed with audio enabled and disabled. Authored byte inputs also separate music retry, arrivals, stock selection and other branch tests from the new stream. The native checkpoint intentionally changed the RNG and actor digests in both intervals and sound in the first interval. The clock, terrain and display digests stayed identical.
- The full native run passed 712 library and 81 graphical host tests. Public packaging and browser smoke used the existing local file selection path. No game data was added to sources, tests or the default web distribution.
