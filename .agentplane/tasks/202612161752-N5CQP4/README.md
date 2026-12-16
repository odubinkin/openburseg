---
id: "202612161752-N5CQP4"
title: "Rendering 04 - Draw terrain and opaque priority on GPU"
result_summary: "Desktop and WebGL matched 70 terrain pictures and priority masks each, including cell edits and edges."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 8
origin:
  system: "manual"
depends_on:
  - "202612161752-D3ANPJ"
tags:
  - "code"
verify:
  - "cargo test --locked -p openburseg --lib scheduler::replay_tests"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T18:05:02.517Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T18:07:22.421Z"
  updated_by: "CODER"
  note: "Desktop and WebGL matched 70 terrain pictures and priority masks each, including cell edits and edges."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T18:07:23.828Z"
  updated_by: "EVALUATOR"
  note: "Desktop and WebGL matched 70 terrain pictures and priority masks each, including cell edits and edges."
  evaluated_sha: "16eb75f91f9142206a8587e3d8f320f2ed284291"
  blueprint_digest: "8739c93e3e9d3404f3f4780154063137ecc1c5bd71dc8bb668c6d9689eab63e1"
  evidence_refs:
    - ".agentplane/tasks/202612161752-N5CQP4/README.md"
    - ".agentplane/tasks/202612161752-N5CQP4/quality/20261216-180723828-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161752-N5CQP4/quality/20261216-180723828-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161752-N5CQP4/quality/20261216-180723828-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161752-N5CQP4/blueprint/resolved-snapshot.json"
    - "src/bin/host/renderer/land.rs"
  findings:
    - "Verified the staged inventory, deterministic scheduler and task-specific evidence against block 4."
commit:
  hash: "16eb75f91f9142206a8587e3d8f320f2ed284291"
  message: "🧩 N5CQP4 code: draw retained terrain with indexed priority and clipping"
comments:
  -
    author: "CODER"
    body: "Start: Implement and validate Draw terrain and opaque priority on GPU with synthetic resources."
  -
    author: "CODER"
    body: "Verified: Desktop and WebGL matched 70 terrain pictures and priority masks each, including cell edits and edges."
events:
  -
    type: "status"
    at: "2026-12-16T18:05:03.123Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement and validate Draw terrain and opaque priority on GPU with synthetic resources."
  -
    type: "verify"
    at: "2026-12-16T18:07:22.421Z"
    author: "CODER"
    state: "ok"
    note: "Desktop and WebGL matched 70 terrain pictures and priority masks each, including cell edits and edges."
  -
    type: "status"
    at: "2026-12-16T18:07:26.289Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Desktop and WebGL matched 70 terrain pictures and priority masks each, including cell edits and edges."
doc_version: 3
doc_updated_at: "2026-12-16T18:07:26.290Z"
doc_updated_by: "CODER"
description: "Implement docs/specs/refactoring-03.md block 04. Compare both layers at offsets, edges, shroud changes and incremental updates. Preserve data-free distribution."
sections:
  Summary: |-
    Rendering 04 - Draw terrain and opaque priority on GPU

    Implement docs/specs/refactoring-03.md block 04. Compare both layers at offsets, edges, shroud changes and incremental updates. Preserve data-free distribution.
  Scope: |-
    - In scope: Implement docs/specs/refactoring-03.md block 04. Compare both layers at offsets, edges, shroud changes and incremental updates. Preserve data-free distribution.
    - Out of scope: unrelated refactors not required for "Rendering 04 - Draw terrain and opaque priority on GPU".
  Plan: |-
    1. Implement the change for "Rendering 04 - Draw terrain and opaque priority on GPU".
    2. Run required checks and capture verification evidence.
    3. Finalize task findings and finish with traceable commit metadata.
  Verify Steps: |-
    1. Run `python3 -B tools/provenance.py public` and inspect staged changes for embedded data.
    2. Run `cargo test --locked -p openburseg --lib scheduler::replay_tests` and require deterministic replay.
    3. Compare both layers at offsets, edges, shroud changes and incremental updates per block 4 of docs/specs/refactoring-03.md. Record measured coverage and failures separately.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T18:07:22.421Z — VERIFY — ok

    By: CODER

    Note: Desktop and WebGL matched 70 terrain pictures and priority masks each, including cell edits and edges.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T18:07:22.044Z, excerpt_hash=sha256:625d0da0c79ca25376e9934f62fd50e971e0e7177c19f9dbbf0eb7e48d6d824d

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161752-N5CQP4/blueprint/resolved-snapshot.json
    - old_digest: 8739c93e3e9d3404f3f4780154063137ecc1c5bd71dc8bb668c6d9689eab63e1
    - current_digest: 8739c93e3e9d3404f3f4780154063137ecc1c5bd71dc8bb668c6d9689eab63e1
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161752-N5CQP4

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161752-N5CQP4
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
    Evidence: All 64 offsets, four corners, shroud and one partial cell passed with stable unaffected pixels and zero repeated transfers. Rebuilt both targets after a concurrent fixture change.
id_source: "generated"
---
## Summary

Rendering 04 - Draw terrain and opaque priority on GPU

Implement docs/specs/refactoring-03.md block 04. Compare both layers at offsets, edges, shroud changes and incremental updates. Preserve data-free distribution.

## Scope

- In scope: Implement docs/specs/refactoring-03.md block 04. Compare both layers at offsets, edges, shroud changes and incremental updates. Preserve data-free distribution.
- Out of scope: unrelated refactors not required for "Rendering 04 - Draw terrain and opaque priority on GPU".

## Plan

1. Implement the change for "Rendering 04 - Draw terrain and opaque priority on GPU".
2. Run required checks and capture verification evidence.
3. Finalize task findings and finish with traceable commit metadata.

## Verify Steps

1. Run `python3 -B tools/provenance.py public` and inspect staged changes for embedded data.
2. Run `cargo test --locked -p openburseg --lib scheduler::replay_tests` and require deterministic replay.
3. Compare both layers at offsets, edges, shroud changes and incremental updates per block 4 of docs/specs/refactoring-03.md. Record measured coverage and failures separately.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T18:07:22.421Z — VERIFY — ok

By: CODER

Note: Desktop and WebGL matched 70 terrain pictures and priority masks each, including cell edits and edges.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T18:07:22.044Z, excerpt_hash=sha256:625d0da0c79ca25376e9934f62fd50e971e0e7177c19f9dbbf0eb7e48d6d824d

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161752-N5CQP4/blueprint/resolved-snapshot.json
- old_digest: 8739c93e3e9d3404f3f4780154063137ecc1c5bd71dc8bb668c6d9689eab63e1
- current_digest: 8739c93e3e9d3404f3f4780154063137ecc1c5bd71dc8bb668c6d9689eab63e1
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161752-N5CQP4

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161752-N5CQP4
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
Evidence: All 64 offsets, four corners, shroud and one partial cell passed with stable unaffected pixels and zero repeated transfers. Rebuilt both targets after a concurrent fixture change.
