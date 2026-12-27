---
id: "202612270451-SRVNZQ"
title: "Match campaign effect visibility in multiplayer"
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
  updated_at: "2026-12-27T04:51:39.637Z"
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
    body: "Start: match campaign effects and preserve both legacy save layouts."
events:
  -
    type: "status"
    at: "2026-12-27T04:51:40.051Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: match campaign effects and preserve both legacy save layouts."
doc_version: 3
doc_updated_at: "2026-12-27T04:51:40.051Z"
doc_updated_by: "CODER"
description: "Publish sprite effects over shroud without revealing actors or terrain. Remove victim from live effects and consume its optional legacy prefix only during save decoding."
sections:
  Summary: |-
    Match campaign effect visibility in multiplayer

    Publish sprite effects over shroud without revealing actors or terrain. Remove victim from live effects and consume its optional legacy prefix only during save decoding.
  Scope: |-
    - In scope: Publish sprite effects over shroud without revealing actors or terrain. Remove victim from live effects and consume its optional legacy prefix only during save decoding.
    - Out of scope: unrelated refactors not required for "Match campaign effect visibility in multiplayer".
  Plan: "Match campaign sprite visibility over shroud, retain actor and map filtering, remove the live victim marker and discard its legacy bytes. Exercise network and save regressions."
  Verify Steps: |-
    1. Run cargo test --offline --lib save for canonical and legacy effect layouts.
    2. Run cargo test --offline --lib and check multiplayer effects through shroud, lifetime and hidden actor isolation.
    3. Run git diff --check and inspect staged paths.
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

Match campaign effect visibility in multiplayer

Publish sprite effects over shroud without revealing actors or terrain. Remove victim from live effects and consume its optional legacy prefix only during save decoding.

## Scope

- In scope: Publish sprite effects over shroud without revealing actors or terrain. Remove victim from live effects and consume its optional legacy prefix only during save decoding.
- Out of scope: unrelated refactors not required for "Match campaign effect visibility in multiplayer".

## Plan

Match campaign sprite visibility over shroud, retain actor and map filtering, remove the live victim marker and discard its legacy bytes. Exercise network and save regressions.

## Verify Steps

1. Run cargo test --offline --lib save for canonical and legacy effect layouts.
2. Run cargo test --offline --lib and check multiplayer effects through shroud, lifetime and hidden actor isolation.
3. Run git diff --check and inspect staged paths.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
