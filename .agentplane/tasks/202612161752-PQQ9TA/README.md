---
id: "202612161752-PQQ9TA"
title: "Rendering 01 - Build frame audit and replay baseline"
result_summary: "Desktop and WebGL transfer checks passed with replay, injected faults and reuse verified."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 8
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "cargo test --locked -p openburseg --lib scheduler::replay_tests"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T17:52:36.748Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T17:59:03.538Z"
  updated_by: "CODER"
  note: "Desktop and Chromium each passed 124 comparisons and 120 reuse checks. Fault injection and replay passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T17:59:15.991Z"
  updated_by: "EVALUATOR"
  note: "Desktop and WebGL transfer checks passed with replay, injected faults and reuse verified."
  evaluated_sha: "4ba23919d01b71747a9ceba96c245c2d8a16f99a"
  blueprint_digest: "1c31e7528e7bb368cf0cf43b42503e331f69339d5a7278bfd1ca088de8095661"
  evidence_refs:
    - ".agentplane/tasks/202612161752-PQQ9TA/README.md"
    - ".agentplane/tasks/202612161752-PQQ9TA/quality/20261216-175915991-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161752-PQQ9TA/quality/20261216-175915991-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161752-PQQ9TA/quality/20261216-175915991-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161752-PQQ9TA/blueprint/resolved-snapshot.json"
    - "examples/render_audit.rs"
  findings:
    - "Verified the staged inventory, deterministic scheduler and task-specific evidence against block 1."
commit:
  hash: "4ba23919d01b71747a9ceba96c245c2d8a16f99a"
  message: "🧩 PQQ9TA code: audit synthetic publications on desktop and WebGL"
comments:
  -
    author: "CODER"
    body: "Start: Build data-free render comparisons and measure baseline behavior."
  -
    author: "CODER"
    body: "Verified: Desktop and WebGL transfer checks passed with replay, injected faults and reuse verified."
events:
  -
    type: "status"
    at: "2026-12-16T17:52:37.381Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Build data-free render comparisons and measure baseline behavior."
  -
    type: "verify"
    at: "2026-12-16T17:59:03.538Z"
    author: "CODER"
    state: "ok"
    note: "Desktop and Chromium each passed 124 comparisons and 120 reuse checks. Fault injection and replay passed."
  -
    type: "status"
    at: "2026-12-16T17:59:28.853Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Desktop and WebGL transfer checks passed with replay, injected faults and reuse verified."
doc_version: 3
doc_updated_at: "2026-12-16T17:59:28.854Z"
doc_updated_by: "CODER"
description: "Implement docs/specs/refactoring-03.md block 01. Detect pixel and input faults, confirm publication reuse and benchmark desktop and browser contexts. Preserve data-free distribution."
sections:
  Summary: |-
    Rendering 01 - Build frame audit and replay baseline

    Implement docs/specs/refactoring-03.md block 01. Detect pixel and input faults, confirm publication reuse and benchmark desktop and browser contexts. Preserve data-free distribution.
  Scope: |-
    - In scope: Implement docs/specs/refactoring-03.md block 01. Detect pixel and input faults, confirm publication reuse and benchmark desktop and browser contexts. Preserve data-free distribution.
    - Out of scope: unrelated refactors not required for "Rendering 01 - Build frame audit and replay baseline".
  Plan: |-
    1. Implement the change for "Rendering 01 - Build frame audit and replay baseline".
    2. Run required checks and capture verification evidence.
    3. Finalize task findings and finish with traceable commit metadata.
  Verify Steps: |-
    1. Run `python3 -B tools/provenance.py public` and inspect staged changes for embedded data.
    2. Run `cargo test --locked -p openburseg --lib scheduler::replay_tests` and require deterministic replay.
    3. Detect pixel and input faults, confirm publication reuse and benchmark desktop and browser contexts per block 1 of docs/specs/refactoring-03.md. Record measured coverage and failures separately.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T17:59:03.538Z — VERIFY — ok

    By: CODER

    Note: Desktop and Chromium each passed 124 comparisons and 120 reuse checks. Fault injection and replay passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T17:59:03.216Z, excerpt_hash=sha256:498bb383d33d023244a17c9ab38e6a2d943a5f15ac1652561b8f1178bc25548f

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161752-PQQ9TA/blueprint/resolved-snapshot.json
    - old_digest: 1c31e7528e7bb368cf0cf43b42503e331f69339d5a7278bfd1ca088de8095661
    - current_digest: 1c31e7528e7bb368cf0cf43b42503e331f69339d5a7278bfd1ca088de8095661
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161752-PQQ9TA

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161752-PQQ9TA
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

    Command: cargo test --locked --features graphical,test-support --example render_audit
    Result: pass
    Evidence: all four fault channels detected
    Scope: stride and orientation normalization

    Command: target/cargo/release/examples/render_audit && node tools/render_audit.cjs target/linux-coverage/vendor/miniquad-0.4.11/js/gl.js
    Result: pass
    Evidence: macOS and Chromium 160 headless WebGL, 960x672 release synthetic software baseline, three runs each with 120 draws, 108 raster allocations and uploads, 30965760 bytes, one 286720 byte retained texture, GPU timings unavailable. Desktop p50 16.66 ms p95 16.73-17.65 p99 17.52-18.51 at 60 Hz. Browser p50 17 p95 18-30 p99 18-219 at 42.77-60.03 Hz. Browser pacing highly variable. Corrected bottom-up GL readback after first mismatch. Source check required documenting the Windows stack constant. Git hooks required task binding, generated snapshot and code scope.
    Scope: transfer baseline only, no native parity claim.
id_source: "generated"
---
## Summary

Rendering 01 - Build frame audit and replay baseline

Implement docs/specs/refactoring-03.md block 01. Detect pixel and input faults, confirm publication reuse and benchmark desktop and browser contexts. Preserve data-free distribution.

## Scope

- In scope: Implement docs/specs/refactoring-03.md block 01. Detect pixel and input faults, confirm publication reuse and benchmark desktop and browser contexts. Preserve data-free distribution.
- Out of scope: unrelated refactors not required for "Rendering 01 - Build frame audit and replay baseline".

## Plan

1. Implement the change for "Rendering 01 - Build frame audit and replay baseline".
2. Run required checks and capture verification evidence.
3. Finalize task findings and finish with traceable commit metadata.

## Verify Steps

1. Run `python3 -B tools/provenance.py public` and inspect staged changes for embedded data.
2. Run `cargo test --locked -p openburseg --lib scheduler::replay_tests` and require deterministic replay.
3. Detect pixel and input faults, confirm publication reuse and benchmark desktop and browser contexts per block 1 of docs/specs/refactoring-03.md. Record measured coverage and failures separately.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T17:59:03.538Z — VERIFY — ok

By: CODER

Note: Desktop and Chromium each passed 124 comparisons and 120 reuse checks. Fault injection and replay passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T17:59:03.216Z, excerpt_hash=sha256:498bb383d33d023244a17c9ab38e6a2d943a5f15ac1652561b8f1178bc25548f

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161752-PQQ9TA/blueprint/resolved-snapshot.json
- old_digest: 1c31e7528e7bb368cf0cf43b42503e331f69339d5a7278bfd1ca088de8095661
- current_digest: 1c31e7528e7bb368cf0cf43b42503e331f69339d5a7278bfd1ca088de8095661
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161752-PQQ9TA

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161752-PQQ9TA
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

Command: cargo test --locked --features graphical,test-support --example render_audit
Result: pass
Evidence: all four fault channels detected
Scope: stride and orientation normalization

Command: target/cargo/release/examples/render_audit && node tools/render_audit.cjs target/linux-coverage/vendor/miniquad-0.4.11/js/gl.js
Result: pass
Evidence: macOS and Chromium 160 headless WebGL, 960x672 release synthetic software baseline, three runs each with 120 draws, 108 raster allocations and uploads, 30965760 bytes, one 286720 byte retained texture, GPU timings unavailable. Desktop p50 16.66 ms p95 16.73-17.65 p99 17.52-18.51 at 60 Hz. Browser p50 17 p95 18-30 p99 18-219 at 42.77-60.03 Hz. Browser pacing highly variable. Corrected bottom-up GL readback after first mismatch. Source check required documenting the Windows stack constant. Git hooks required task binding, generated snapshot and code scope.
Scope: transfer baseline only, no native parity claim.
