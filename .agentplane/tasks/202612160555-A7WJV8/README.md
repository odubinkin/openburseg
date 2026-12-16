---
id: "202612160555-A7WJV8"
title: "Use the system pointer and reuse unchanged production frames"
result_summary: "present the system pointer in production panels"
status: "DONE"
priority: "high"
owner: "CODER"
revision: 9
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
  state: "ok"
  updated_at: "2026-12-16T05:59:11.231Z"
  updated_by: "CODER"
  note: "The construction-yard regression verifies a visible system pointer, the same displayed pixels and zero uploads before the next 20 ms observation, followed by one upload and the selected card. Exit and battlefield cursor restoration work. Seven panel recovery cases and the full release workspace pass (823 tests, including local-data cases, plus doctest targets). Offline WASM build, all three Node worklet tests, and Chromium gameplay, camera and FM/PCM smoke pass. Default graphical build and source checker pass."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T05:59:11.984Z"
  updated_by: "EVALUATOR"
  note: "present the system pointer in production panels"
  evaluated_sha: "dd940f40d0d3e69d8e1192720bca747c6ddb55a0"
  blueprint_digest: "de35fa4629eae6e512a5a9dea73f45ab064c379c37121b65de7e52ebf20039e9"
  evidence_refs:
    - ".agentplane/tasks/202612160555-A7WJV8/README.md"
    - ".agentplane/tasks/202612160555-A7WJV8/quality/20261216-055911984-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160555-A7WJV8/quality/20261216-055911984-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160555-A7WJV8/quality/20261216-055911984-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160555-A7WJV8/blueprint/resolved-snapshot.json"
    - "src/bin/host/gameplay.rs"
    - "dd940f40d0d3e69d8e1192720bca747c6ddb55a0"
  findings:
    - "The construction-yard regression verifies a visible system pointer, the same displayed pixels and zero uploads before the next 20 ms observation, followed by one upload and the selected card. Exit and battlefield cursor restoration work. Seven panel recovery cases and the full release workspace pass (823 tests, including local-data cases, plus doctest targets). Offline WASM build, all three Node worklet tests, and Chromium gameplay, camera and FM/PCM smoke pass. Default graphical build and source checker pass."
commit:
  hash: "dd940f40d0d3e69d8e1192720bca747c6ddb55a0"
  message: "🧩 A7WJV8 code: present the system pointer in production panels"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: The construction-yard regression verifies a visible system pointer, the same displayed pixels and zero uploads before the next 20 ms observation, followed by one upload and the selected card. Exit and battlefield cursor restoration work. Seven panel recovery cases and the full release workspace pass (823 tests, including local-data cases, plus doctest targets). Offline WASM build, all three Node worklet tests, and Chromium gameplay, camera and FM/PCM smoke pass. Default graphical build and source checker pass."
events:
  -
    type: "status"
    at: "2026-12-16T05:55:51.093Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T05:59:11.231Z"
    author: "CODER"
    state: "ok"
    note: "The construction-yard regression verifies a visible system pointer, the same displayed pixels and zero uploads before the next 20 ms observation, followed by one upload and the selected card. Exit and battlefield cursor restoration work. Seven panel recovery cases and the full release workspace pass (823 tests, including local-data cases, plus doctest targets). Offline WASM build, all three Node worklet tests, and Chromium gameplay, camera and FM/PCM smoke pass. Default graphical build and source checker pass."
  -
    type: "status"
    at: "2026-12-16T05:59:15.051Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: The construction-yard regression verifies a visible system pointer, the same displayed pixels and zero uploads before the next 20 ms observation, followed by one upload and the selected card. Exit and battlefield cursor restoration work. Seven panel recovery cases and the full release workspace pass (823 tests, including local-data cases, plus doctest targets). Offline WASM build, all three Node worklet tests, and Chromium gameplay, camera and FM/PCM smoke pass. Default graphical build and source checker pass."
doc_version: 3
doc_updated_at: "2026-12-16T05:59:15.052Z"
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
    ### 2026-12-16T05:59:11.231Z — VERIFY — ok

    By: CODER

    Note: The construction-yard regression verifies a visible system pointer, the same displayed pixels and zero uploads before the next 20 ms observation, followed by one upload and the selected card. Exit and battlefield cursor restoration work. Seven panel recovery cases and the full release workspace pass (823 tests, including local-data cases, plus doctest targets). Offline WASM build, all three Node worklet tests, and Chromium gameplay, camera and FM/PCM smoke pass. Default graphical build and source checker pass.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:59:10.977Z, excerpt_hash=sha256:f04983f10a1a1187c914b2cb14389a8492f5e17a65b0b26478d4b678d3e06bd6

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160555-A7WJV8/blueprint/resolved-snapshot.json
    - old_digest: de35fa4629eae6e512a5a9dea73f45ab064c379c37121b65de7e52ebf20039e9
    - current_digest: de35fa4629eae6e512a5a9dea73f45ab064c379c37121b65de7e52ebf20039e9
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160555-A7WJV8

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160555-A7WJV8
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
  Findings: |-
    Result: pass
    Evidence: The construction-yard regression verifies a visible system pointer, the same displayed pixels and zero uploads before the next 20 ms observation, followed by one upload and the selected card. Exit and battlefield cursor restoration work. Seven panel recovery cases and the full release workspace pass (823 tests, including local-data cases, plus doctest targets). Offline WASM build, all three Node worklet tests, and Chromium gameplay, camera and FM/PCM smoke pass. Default graphical build and source checker pass.
    Scope: src/bin/host/gameplay.rs, src/bin/host/mod.rs, src/bin/host/panel_transition.rs, src/bin/host/pointer.rs, src/bin/host/test_graphics.rs, src/bin/host/tests/pointer.rs
    No extracted or ROM data were added.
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
### 2026-12-16T05:59:11.231Z — VERIFY — ok

By: CODER

Note: The construction-yard regression verifies a visible system pointer, the same displayed pixels and zero uploads before the next 20 ms observation, followed by one upload and the selected card. Exit and battlefield cursor restoration work. Seven panel recovery cases and the full release workspace pass (823 tests, including local-data cases, plus doctest targets). Offline WASM build, all three Node worklet tests, and Chromium gameplay, camera and FM/PCM smoke pass. Default graphical build and source checker pass.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:59:10.977Z, excerpt_hash=sha256:f04983f10a1a1187c914b2cb14389a8492f5e17a65b0b26478d4b678d3e06bd6

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160555-A7WJV8/blueprint/resolved-snapshot.json
- old_digest: de35fa4629eae6e512a5a9dea73f45ab064c379c37121b65de7e52ebf20039e9
- current_digest: de35fa4629eae6e512a5a9dea73f45ab064c379c37121b65de7e52ebf20039e9
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160555-A7WJV8

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160555-A7WJV8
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

Result: pass
Evidence: The construction-yard regression verifies a visible system pointer, the same displayed pixels and zero uploads before the next 20 ms observation, followed by one upload and the selected card. Exit and battlefield cursor restoration work. Seven panel recovery cases and the full release workspace pass (823 tests, including local-data cases, plus doctest targets). Offline WASM build, all three Node worklet tests, and Chromium gameplay, camera and FM/PCM smoke pass. Default graphical build and source checker pass.
Scope: src/bin/host/gameplay.rs, src/bin/host/mod.rs, src/bin/host/panel_transition.rs, src/bin/host/pointer.rs, src/bin/host/test_graphics.rs, src/bin/host/tests/pointer.rs
No extracted or ROM data were added.
