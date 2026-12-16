---
id: "202612160839-QPZTH1"
title: "Switch to a portable versioned mission generator"
result_summary: "Versioned SplitMix64 mission bytes with complete rollback snapshots and preserved inclusive range behavior"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 8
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
  state: "ok"
  updated_at: "2026-12-16T11:05:53.199Z"
  updated_by: "CODER"
  note: "Source checker, full workspace, graphical host, ignored extractor, public browser, and full native and Chromium checks passed. Native coverage ran 712 library and 81 host tests. Independent byte vectors, exact range enumeration, multi-seed frequencies, audio on/off session continuity, and the intentional replay rebaseline passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T11:05:53.691Z"
  updated_by: "EVALUATOR"
  note: "Version-one random stream preserves draw contracts and session continuity."
  evaluated_sha: "afa4ed52519d4321d33d14e6cbaa79c71cefc4f4"
  blueprint_digest: "679517ccb0326415a0b07616413877194906f4fead3352e5543394d57e3d245d"
  evidence_refs:
    - ".agentplane/tasks/202612160839-QPZTH1/README.md"
    - ".agentplane/tasks/202612160839-QPZTH1/quality/20261216-110553691-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160839-QPZTH1/quality/20261216-110553691-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160839-QPZTH1/quality/20261216-110553691-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160839-QPZTH1/blueprint/resolved-snapshot.json"
    - "target/refactoring-02-prng/full-root.log"
  findings:
    - "SplitMix64 bytes and complete rollback state are explicit. Existing range mapping, independent controlled branches, and normal WASM smoke pass. Only expected native replay phases were rebaselined."
commit:
  hash: "afa4ed52519d4321d33d14e6cbaa79c71cefc4f4"
  message: "🧩 QPZTH1 code: switch to a portable versioned mission random stream"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: deterministic byte vectors, frequencies, session continuity and the full native and browser suites passed."
events:
  -
    type: "status"
    at: "2026-12-16T10:55:42.441Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T11:05:53.199Z"
    author: "CODER"
    state: "ok"
    note: "Source checker, full workspace, graphical host, ignored extractor, public browser, and full native and Chromium checks passed. Native coverage ran 712 library and 81 host tests. Independent byte vectors, exact range enumeration, multi-seed frequencies, audio on/off session continuity, and the intentional replay rebaseline passed."
  -
    type: "status"
    at: "2026-12-16T11:06:01.218Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: deterministic byte vectors, frequencies, session continuity and the full native and browser suites passed."
doc_version: 3
doc_updated_at: "2026-12-16T11:06:01.219Z"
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
    ### 2026-12-16T11:05:53.199Z — VERIFY — ok

    By: CODER

    Note: Source checker, full workspace, graphical host, ignored extractor, public browser, and full native and Chromium checks passed. Native coverage ran 712 library and 81 host tests. Independent byte vectors, exact range enumeration, multi-seed frequencies, audio on/off session continuity, and the intentional replay rebaseline passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T10:55:42.441Z, excerpt_hash=sha256:7e99b86055787ca0feefcff58aea0a6cd7db71772c55e9c4e36db5039c58621a

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160839-QPZTH1/blueprint/resolved-snapshot.json
    - old_digest: 679517ccb0326415a0b07616413877194906f4fead3352e5543394d57e3d245d
    - current_digest: 679517ccb0326415a0b07616413877194906f4fead3352e5543394d57e3d245d
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160839-QPZTH1

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160839-QPZTH1
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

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
### 2026-12-16T11:05:53.199Z — VERIFY — ok

By: CODER

Note: Source checker, full workspace, graphical host, ignored extractor, public browser, and full native and Chromium checks passed. Native coverage ran 712 library and 81 host tests. Independent byte vectors, exact range enumeration, multi-seed frequencies, audio on/off session continuity, and the intentional replay rebaseline passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T10:55:42.441Z, excerpt_hash=sha256:7e99b86055787ca0feefcff58aea0a6cd7db71772c55e9c4e36db5039c58621a

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160839-QPZTH1/blueprint/resolved-snapshot.json
- old_digest: 679517ccb0326415a0b07616413877194906f4fead3352e5543394d57e3d245d
- current_digest: 679517ccb0326415a0b07616413877194906f4fead3352e5543394d57e3d245d
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160839-QPZTH1

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160839-QPZTH1
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
