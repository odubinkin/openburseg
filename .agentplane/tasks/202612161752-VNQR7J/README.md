---
id: "202612161752-VNQR7J"
title: "Rendering 05 - Resolve ordered Classic sprites on GPU"
result_summary: "Matched 120 Classic pictures on desktop, WebGL and local desktop resources. Verified first-opaque occupancy and zero warm transfers."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 8
origin:
  system: "manual"
depends_on:
  - "202612161752-N5CQP4"
tags:
  - "code"
verify:
  - "cargo test --locked -p openburseg --lib scheduler::replay_tests"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T18:07:29.494Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T18:10:24.244Z"
  updated_by: "CODER"
  note: "Matched 120 Classic pictures on desktop, WebGL and local desktop resources. Verified first-opaque occupancy and zero warm transfers."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T18:10:25.532Z"
  updated_by: "EVALUATOR"
  note: "Matched 120 Classic pictures on desktop, WebGL and local desktop resources. Verified first-opaque occupancy and zero warm transfers."
  evaluated_sha: "0c00af38dfae8c0744b39ca08240d82db2e5205a"
  blueprint_digest: "1ccd0f5ddd4fb35f57a67ddaad3df018f4fed0057bd18e86797010516795c6af"
  evidence_refs:
    - ".agentplane/tasks/202612161752-VNQR7J/README.md"
    - ".agentplane/tasks/202612161752-VNQR7J/quality/20261216-181025532-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161752-VNQR7J/quality/20261216-181025532-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161752-VNQR7J/quality/20261216-181025532-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161752-VNQR7J/blueprint/resolved-snapshot.json"
    - "src/bin/host/renderer/battle.rs"
  findings:
    - "Verified the staged inventory, deterministic scheduler and task-specific evidence against block 5."
commit:
  hash: "0c00af38dfae8c0744b39ca08240d82db2e5205a"
  message: "🧩 VNQR7J code: compose ordered Classic sprites without full frame transfers"
comments:
  -
    author: "CODER"
    body: "Start: Implement and validate Resolve ordered Classic sprites on GPU with synthetic resources."
  -
    author: "CODER"
    body: "Verified: Matched 120 Classic pictures on desktop, WebGL and local desktop resources. Verified first-opaque occupancy and zero warm transfers."
events:
  -
    type: "status"
    at: "2026-12-16T18:07:30.102Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement and validate Resolve ordered Classic sprites on GPU with synthetic resources."
  -
    type: "verify"
    at: "2026-12-16T18:10:24.244Z"
    author: "CODER"
    state: "ok"
    note: "Matched 120 Classic pictures on desktop, WebGL and local desktop resources. Verified first-opaque occupancy and zero warm transfers."
  -
    type: "status"
    at: "2026-12-16T18:10:28.007Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Matched 120 Classic pictures on desktop, WebGL and local desktop resources. Verified first-opaque occupancy and zero warm transfers."
doc_version: 3
doc_updated_at: "2026-12-16T18:10:28.007Z"
doc_updated_by: "CODER"
description: "Implement docs/specs/refactoring-03.md block 05. Compare every channel, occluded sprite order, audio and zero ordinary frame transfers. Preserve data-free distribution."
sections:
  Summary: |-
    Rendering 05 - Resolve ordered Classic sprites on GPU

    Implement docs/specs/refactoring-03.md block 05. Compare every channel, occluded sprite order, audio and zero ordinary frame transfers. Preserve data-free distribution.
  Scope: |-
    - In scope: Implement docs/specs/refactoring-03.md block 05. Compare every channel, occluded sprite order, audio and zero ordinary frame transfers. Preserve data-free distribution.
    - Out of scope: unrelated refactors not required for "Rendering 05 - Resolve ordered Classic sprites on GPU".
  Plan: |-
    1. Implement the change for "Rendering 05 - Resolve ordered Classic sprites on GPU".
    2. Run required checks and capture verification evidence.
    3. Finalize task findings and finish with traceable commit metadata.
  Verify Steps: |-
    1. Run `python3 -B tools/provenance.py public` and inspect staged changes for embedded data.
    2. Run `cargo test --locked -p openburseg --lib scheduler::replay_tests` and require deterministic replay.
    3. Compare every channel, occluded sprite order, audio and zero ordinary frame transfers per block 5 of docs/specs/refactoring-03.md. Record measured coverage and failures separately.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T18:10:24.244Z — VERIFY — ok

    By: CODER

    Note: Matched 120 Classic pictures on desktop, WebGL and local desktop resources. Verified first-opaque occupancy and zero warm transfers.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T18:10:23.917Z, excerpt_hash=sha256:1c73d88610d20b7a41f5dd87734d8cabdbb17b8d1a3ef8260336a62a516e97dd

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161752-VNQR7J/blueprint/resolved-snapshot.json
    - old_digest: 1ccd0f5ddd4fb35f57a67ddaad3df018f4fed0057bd18e86797010516795c6af
    - current_digest: 1ccd0f5ddd4fb35f57a67ddaad3df018f4fed0057bd18e86797010516795c6af
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161752-VNQR7J

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161752-VNQR7J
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
    Evidence: 120 exact native observations and 120 idle reuses per target. Occlusion regression passed. Three 120-frame warmed runs with zero uploaded bytes, zero gameplay readbacks, 860160 target bytes. Desktop p95 17.50-17.58 ms, WebGL p95 17-18 ms. Investigate desktop submission time of 1.69-1.94 ms before promotion. 32 host tests passed. Transitions still use the software boundary.

    Command: target/cargo/release/examples/render_audit --local-pack
    Result: pass
    Evidence: 120 exact comparisons
    Scope: local desktop Classic through the normal loader.
id_source: "generated"
---
## Summary

Rendering 05 - Resolve ordered Classic sprites on GPU

Implement docs/specs/refactoring-03.md block 05. Compare every channel, occluded sprite order, audio and zero ordinary frame transfers. Preserve data-free distribution.

## Scope

- In scope: Implement docs/specs/refactoring-03.md block 05. Compare every channel, occluded sprite order, audio and zero ordinary frame transfers. Preserve data-free distribution.
- Out of scope: unrelated refactors not required for "Rendering 05 - Resolve ordered Classic sprites on GPU".

## Plan

1. Implement the change for "Rendering 05 - Resolve ordered Classic sprites on GPU".
2. Run required checks and capture verification evidence.
3. Finalize task findings and finish with traceable commit metadata.

## Verify Steps

1. Run `python3 -B tools/provenance.py public` and inspect staged changes for embedded data.
2. Run `cargo test --locked -p openburseg --lib scheduler::replay_tests` and require deterministic replay.
3. Compare every channel, occluded sprite order, audio and zero ordinary frame transfers per block 5 of docs/specs/refactoring-03.md. Record measured coverage and failures separately.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T18:10:24.244Z — VERIFY — ok

By: CODER

Note: Matched 120 Classic pictures on desktop, WebGL and local desktop resources. Verified first-opaque occupancy and zero warm transfers.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T18:10:23.917Z, excerpt_hash=sha256:1c73d88610d20b7a41f5dd87734d8cabdbb17b8d1a3ef8260336a62a516e97dd

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161752-VNQR7J/blueprint/resolved-snapshot.json
- old_digest: 1ccd0f5ddd4fb35f57a67ddaad3df018f4fed0057bd18e86797010516795c6af
- current_digest: 1ccd0f5ddd4fb35f57a67ddaad3df018f4fed0057bd18e86797010516795c6af
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161752-VNQR7J

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161752-VNQR7J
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
Evidence: 120 exact native observations and 120 idle reuses per target. Occlusion regression passed. Three 120-frame warmed runs with zero uploaded bytes, zero gameplay readbacks, 860160 target bytes. Desktop p95 17.50-17.58 ms, WebGL p95 17-18 ms. Investigate desktop submission time of 1.69-1.94 ms before promotion. 32 host tests passed. Transitions still use the software boundary.

Command: target/cargo/release/examples/render_audit --local-pack
Result: pass
Evidence: 120 exact comparisons
Scope: local desktop Classic through the normal loader.
