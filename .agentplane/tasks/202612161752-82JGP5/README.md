---
id: "202612161752-82JGP5"
title: "Rendering 09 - Retain panel and campaign scenes through fades"
result_summary: "Matched retained screen and fade observations, field publications and host phase tests without storing any captured data."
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
  updated_at: "2026-12-16T18:20:18.524Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T18:29:44.652Z"
  updated_by: "CODER"
  note: "Matched retained screen and fade observations, field publications and host phase tests without storing any captured data."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T18:29:46.158Z"
  updated_by: "EVALUATOR"
  note: "Matched retained screen and fade observations, field publications and host phase tests without storing any captured data."
  evaluated_sha: "1b2538d9e134fd538c833e41470752a360e5236a"
  blueprint_digest: "e856782c622cd6094bdb431c069a3d23fdbf4e5efaf9dedeced5bb13a84182a8"
  evidence_refs:
    - ".agentplane/tasks/202612161752-82JGP5/README.md"
    - ".agentplane/tasks/202612161752-82JGP5/quality/20261216-182946158-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161752-82JGP5/quality/20261216-182946158-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161752-82JGP5/quality/20261216-182946158-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161752-82JGP5/blueprint/resolved-snapshot.json"
    - "examples/render_audit/screens.rs"
  findings:
    - "Verified the staged inventory, deterministic scheduler and task-specific evidence against block 9."
commit:
  hash: "1b2538d9e134fd538c833e41470752a360e5236a"
  message: "🧩 82JGP5 code: retain screen layers through panel and campaign transitions"
comments:
  -
    author: "CODER"
    body: "Start: Implement and validate Retain panel and campaign scenes through fades with synthetic resources."
  -
    author: "CODER"
    body: "Verified: Matched retained screen and fade observations, field publications and host phase tests without storing any captured data."
events:
  -
    type: "status"
    at: "2026-12-16T18:20:19.120Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement and validate Retain panel and campaign scenes through fades with synthetic resources."
  -
    type: "verify"
    at: "2026-12-16T18:29:44.652Z"
    author: "CODER"
    state: "ok"
    note: "Matched retained screen and fade observations, field publications and host phase tests without storing any captured data."
  -
    type: "status"
    at: "2026-12-16T18:29:48.882Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Matched retained screen and fade observations, field publications and host phase tests without storing any captured data."
doc_version: 3
doc_updated_at: "2026-12-16T18:29:48.883Z"
doc_updated_by: "CODER"
description: "Implement docs/specs/refactoring-03.md block 09. Compare all fade steps and routes, timing and restored state without raster snapshots. Preserve data-free distribution."
sections:
  Summary: |-
    Rendering 09 - Retain panel and campaign scenes through fades

    Implement docs/specs/refactoring-03.md block 09. Compare all fade steps and routes, timing and restored state without raster snapshots. Preserve data-free distribution.
  Scope: |-
    - In scope: Implement docs/specs/refactoring-03.md block 09. Compare all fade steps and routes, timing and restored state without raster snapshots. Preserve data-free distribution.
    - Out of scope: unrelated refactors not required for "Rendering 09 - Retain panel and campaign scenes through fades".
  Plan: |-
    1. Implement the change for "Rendering 09 - Retain panel and campaign scenes through fades".
    2. Run required checks and capture verification evidence.
    3. Finalize task findings and finish with traceable commit metadata.
  Verify Steps: |-
    1. Run `python3 -B tools/provenance.py public` and inspect staged changes for embedded data.
    2. Run `cargo test --locked -p openburseg --lib scheduler::replay_tests` and require deterministic replay.
    3. Compare all fade steps and routes, timing and restored state without raster snapshots per block 9 of docs/specs/refactoring-03.md. Record measured coverage and failures separately.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T18:29:44.652Z — VERIFY — ok

    By: CODER

    Note: Matched retained screen and fade observations, field publications and host phase tests without storing any captured data.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T18:29:44.281Z, excerpt_hash=sha256:3324b5575fc657d50eda61bf3f63449a81b74a0c3a17914bb89e4d7bc32040ce

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161752-82JGP5/blueprint/resolved-snapshot.json
    - old_digest: e856782c622cd6094bdb431c069a3d23fdbf4e5efaf9dedeced5bb13a84182a8
    - current_digest: e856782c622cd6094bdb431c069a3d23fdbf4e5efaf9dedeced5bb13a84182a8
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161752-82JGP5

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161752-82JGP5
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
    Evidence: 78 screen observations and 120 Classic observations per target. Desktop --local-pack matched 78 screens and 120 field frames in memory.
    Command: cargo test --locked -p openburseg --features graphical --bin openburseg
    Result: pass
    Scope: host boundaries and input
    Evidence: 32 passed, 62 local cases deferred to full suite.
id_source: "generated"
---
## Summary

Rendering 09 - Retain panel and campaign scenes through fades

Implement docs/specs/refactoring-03.md block 09. Compare all fade steps and routes, timing and restored state without raster snapshots. Preserve data-free distribution.

## Scope

- In scope: Implement docs/specs/refactoring-03.md block 09. Compare all fade steps and routes, timing and restored state without raster snapshots. Preserve data-free distribution.
- Out of scope: unrelated refactors not required for "Rendering 09 - Retain panel and campaign scenes through fades".

## Plan

1. Implement the change for "Rendering 09 - Retain panel and campaign scenes through fades".
2. Run required checks and capture verification evidence.
3. Finalize task findings and finish with traceable commit metadata.

## Verify Steps

1. Run `python3 -B tools/provenance.py public` and inspect staged changes for embedded data.
2. Run `cargo test --locked -p openburseg --lib scheduler::replay_tests` and require deterministic replay.
3. Compare all fade steps and routes, timing and restored state without raster snapshots per block 9 of docs/specs/refactoring-03.md. Record measured coverage and failures separately.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T18:29:44.652Z — VERIFY — ok

By: CODER

Note: Matched retained screen and fade observations, field publications and host phase tests without storing any captured data.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T18:29:44.281Z, excerpt_hash=sha256:3324b5575fc657d50eda61bf3f63449a81b74a0c3a17914bb89e4d7bc32040ce

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161752-82JGP5/blueprint/resolved-snapshot.json
- old_digest: e856782c622cd6094bdb431c069a3d23fdbf4e5efaf9dedeced5bb13a84182a8
- current_digest: e856782c622cd6094bdb431c069a3d23fdbf4e5efaf9dedeced5bb13a84182a8
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161752-82JGP5

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161752-82JGP5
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
Evidence: 78 screen observations and 120 Classic observations per target. Desktop --local-pack matched 78 screens and 120 field frames in memory.
Command: cargo test --locked -p openburseg --features graphical --bin openburseg
Result: pass
Scope: host boundaries and input
Evidence: 32 passed, 62 local cases deferred to full suite.
