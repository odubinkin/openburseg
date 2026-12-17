---
id: "202612161752-THJ7X4"
title: "Rendering 07 - Capture Extended terrain and world pieces"
result_summary: "Extended matched aligned Classic pixels on desktop and WebGL. Four margins, replay, zoom and resize checks passed."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 8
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
  state: "ok"
  updated_at: "2026-12-16T18:16:30.062Z"
  updated_by: "CODER"
  note: "Extended matched aligned Classic pixels on desktop and WebGL. Four margins, replay, zoom and resize checks passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T18:16:31.441Z"
  updated_by: "EVALUATOR"
  note: "Extended matched aligned Classic pixels on desktop and WebGL. Four margins, replay, zoom and resize checks passed."
  evaluated_sha: "5f2eaab105cffa9d69bd873e2171325c45249ab0"
  blueprint_digest: "a174c2ee4778decc1bbaf377831b1eb2ee6e6912396ac0274b3b9cfe345a22b9"
  evidence_refs:
    - ".agentplane/tasks/202612161752-THJ7X4/README.md"
    - ".agentplane/tasks/202612161752-THJ7X4/quality/20261216-181631441-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161752-THJ7X4/quality/20261216-181631441-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161752-THJ7X4/quality/20261216-181631441-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161752-THJ7X4/blueprint/resolved-snapshot.json"
    - "examples/render_audit.rs"
  findings:
    - "Verified the staged inventory, deterministic scheduler and task-specific evidence against block 7."
commit:
  hash: "5f2eaab105cffa9d69bd873e2171325c45249ab0"
  message: "🧩 THJ7X4 code: capture Extended terrain and sprites and pick absolute world cells"
comments:
  -
    author: "CODER"
    body: "Start: Implement and validate Capture Extended terrain and world pieces with synthetic resources."
  -
    author: "CODER"
    body: "Verified: Extended matched aligned Classic pixels on desktop and WebGL. Four margins, replay, zoom and resize checks passed."
events:
  -
    type: "status"
    at: "2026-12-16T18:12:49.636Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement and validate Capture Extended terrain and world pieces with synthetic resources."
  -
    type: "verify"
    at: "2026-12-16T18:16:30.062Z"
    author: "CODER"
    state: "ok"
    note: "Extended matched aligned Classic pixels on desktop and WebGL. Four margins, replay, zoom and resize checks passed."
  -
    type: "status"
    at: "2026-12-16T18:16:33.990Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Extended matched aligned Classic pixels on desktop and WebGL. Four margins, replay, zoom and resize checks passed."
doc_version: 3
doc_updated_at: "2026-12-16T18:16:33.991Z"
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
    ### 2026-12-16T18:16:30.062Z — VERIFY — ok

    By: CODER

    Note: Extended matched aligned Classic pixels on desktop and WebGL. Four margins, replay, zoom and resize checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T18:16:29.716Z, excerpt_hash=sha256:a551cf9254e3de9d2a549051879ebe5b22b6cf72a73f180b886518b466f8d4b3

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161752-THJ7X4/blueprint/resolved-snapshot.json
    - old_digest: a174c2ee4778decc1bbaf377831b1eb2ee6e6912396ac0274b3b9cfe345a22b9
    - current_digest: a174c2ee4778decc1bbaf377831b1eb2ee6e6912396ac0274b3b9cfe345a22b9
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161752-THJ7X4

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161752-THJ7X4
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
    Evidence: 1920 by 1080 target at 3x, 640 by 360 coverage, ultrawide and portrait reprojection. Eight replay tests passed. Adaptive HUD and placement pointer presentation follow in block 08.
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
### 2026-12-16T18:16:30.062Z — VERIFY — ok

By: CODER

Note: Extended matched aligned Classic pixels on desktop and WebGL. Four margins, replay, zoom and resize checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T18:16:29.716Z, excerpt_hash=sha256:a551cf9254e3de9d2a549051879ebe5b22b6cf72a73f180b886518b466f8d4b3

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161752-THJ7X4/blueprint/resolved-snapshot.json
- old_digest: a174c2ee4778decc1bbaf377831b1eb2ee6e6912396ac0274b3b9cfe345a22b9
- current_digest: a174c2ee4778decc1bbaf377831b1eb2ee6e6912396ac0274b3b9cfe345a22b9
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161752-THJ7X4

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161752-THJ7X4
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
Evidence: 1920 by 1080 target at 3x, 640 by 360 coverage, ultrawide and portrait reprojection. Eight replay tests passed. Adaptive HUD and placement pointer presentation follow in block 08.
