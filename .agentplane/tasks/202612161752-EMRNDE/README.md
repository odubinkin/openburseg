---
id: "202612161752-EMRNDE"
title: "Rendering 08 - Scale HUD and expose display settings"
result_summary: "Desktop and WebGL changed HUD scale without changing world pixels. Radar edge, focus, restore and replay tests passed."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 8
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
  state: "ok"
  updated_at: "2026-12-16T18:20:11.583Z"
  updated_by: "CODER"
  note: "Desktop and WebGL changed HUD scale without changing world pixels. Radar edge, focus, restore and replay tests passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T18:20:12.860Z"
  updated_by: "EVALUATOR"
  note: "Desktop and WebGL changed HUD scale without changing world pixels. Radar edge, focus, restore and replay tests passed."
  evaluated_sha: "6f098bef92671556d21342a627e1f2ef579bfe97"
  blueprint_digest: "91c4eb7ae8903af35ab54dc90d1eb5a801b5f97a4744ff6578110f47c72e8576"
  evidence_refs:
    - ".agentplane/tasks/202612161752-EMRNDE/README.md"
    - ".agentplane/tasks/202612161752-EMRNDE/quality/20261216-182012860-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161752-EMRNDE/quality/20261216-182012860-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161752-EMRNDE/quality/20261216-182012860-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161752-EMRNDE/blueprint/resolved-snapshot.json"
    - "src/bin/host/renderer/video.rs"
  findings:
    - "Verified the staged inventory, deterministic scheduler and task-specific evidence against block 8."
commit:
  hash: "6f098bef92671556d21342a627e1f2ef579bfe97"
  message: "🧩 EMRNDE code: separate Extended HUD and add paused display controls"
comments:
  -
    author: "CODER"
    body: "Start: Implement and validate Scale HUD and expose display settings with synthetic resources."
  -
    author: "CODER"
    body: "Verified: Desktop and WebGL changed HUD scale without changing world pixels. Radar edge, focus, restore and replay tests passed."
events:
  -
    type: "status"
    at: "2026-12-16T18:16:37.932Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement and validate Scale HUD and expose display settings with synthetic resources."
  -
    type: "verify"
    at: "2026-12-16T18:20:11.583Z"
    author: "CODER"
    state: "ok"
    note: "Desktop and WebGL changed HUD scale without changing world pixels. Radar edge, focus, restore and replay tests passed."
  -
    type: "status"
    at: "2026-12-16T18:20:15.374Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Desktop and WebGL changed HUD scale without changing world pixels. Radar edge, focus, restore and replay tests passed."
doc_version: 3
doc_updated_at: "2026-12-16T18:20:15.375Z"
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
    ### 2026-12-16T18:20:11.583Z — VERIFY — ok

    By: CODER

    Note: Desktop and WebGL changed HUD scale without changing world pixels. Radar edge, focus, restore and replay tests passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T18:20:11.225Z, excerpt_hash=sha256:a4a327683e4df2e38bc5cb7490b836d6ecb149e02a7ca7bb5de33c5d9035861b

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161752-EMRNDE/blueprint/resolved-snapshot.json
    - old_digest: 91c4eb7ae8903af35ab54dc90d1eb5a801b5f97a4744ff6578110f47c72e8576
    - current_digest: 91c4eb7ae8903af35ab54dc90d1eb5a801b5f97a4744ff6578110f47c72e8576
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161752-EMRNDE

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161752-EMRNDE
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
    Command: python3 -B tools/provenance.py public
    Result: pass
    Evidence: source inventory and staged review
    Scope: data-free distribution

    Command: cargo test --locked -p openburseg --lib scheduler::replay_tests
    Result: pass
    Evidence: deterministic replay and fault checks
    Scope: scheduler, audio and publication history

    Command: target/cargo/release/examples/render_audit && node tools/render_audit.cjs target/linux-coverage/vendor/miniquad-0.4.11/js/gl.js
    Result: pass
    Scope: macOS desktop and Chromium WebGL release synthetic workload
    Evidence: Two distinct UI scales with identical world targets. Compared aligned world against software excluding relocated UI. Three layout tests, eight replay tests and 32 host tests passed. Physical controller operation not verified independently.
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
### 2026-12-16T18:20:11.583Z — VERIFY — ok

By: CODER

Note: Desktop and WebGL changed HUD scale without changing world pixels. Radar edge, focus, restore and replay tests passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T18:20:11.225Z, excerpt_hash=sha256:a4a327683e4df2e38bc5cb7490b836d6ecb149e02a7ca7bb5de33c5d9035861b

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161752-EMRNDE/blueprint/resolved-snapshot.json
- old_digest: 91c4eb7ae8903af35ab54dc90d1eb5a801b5f97a4744ff6578110f47c72e8576
- current_digest: 91c4eb7ae8903af35ab54dc90d1eb5a801b5f97a4744ff6578110f47c72e8576
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161752-EMRNDE

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161752-EMRNDE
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

Command: python3 -B tools/provenance.py public
Result: pass
Evidence: source inventory and staged review
Scope: data-free distribution

Command: cargo test --locked -p openburseg --lib scheduler::replay_tests
Result: pass
Evidence: deterministic replay and fault checks
Scope: scheduler, audio and publication history

Command: target/cargo/release/examples/render_audit && node tools/render_audit.cjs target/linux-coverage/vendor/miniquad-0.4.11/js/gl.js
Result: pass
Scope: macOS desktop and Chromium WebGL release synthetic workload
Evidence: Two distinct UI scales with identical world targets. Compared aligned world against software excluding relocated UI. Three layout tests, eight replay tests and 32 host tests passed. Physical controller operation not verified independently.
