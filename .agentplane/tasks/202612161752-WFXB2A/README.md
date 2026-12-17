---
id: "202612161752-WFXB2A"
title: "Rendering 06 - Separate view and logical camera transforms"
result_summary: "Verified DPI transforms, tiny windows, logical containment, script budgets, audio and RNG across sizes."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 8
origin:
  system: "manual"
depends_on:
  - "202612161752-D0C44E"
tags:
  - "code"
verify:
  - "cargo test --locked -p openburseg --lib scheduler::replay_tests"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T18:10:31.178Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T18:12:42.049Z"
  updated_by: "CODER"
  note: "Verified DPI transforms, tiny windows, logical containment, script budgets, audio and RNG across sizes."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T18:12:43.366Z"
  updated_by: "EVALUATOR"
  note: "Verified DPI transforms, tiny windows, logical containment, script budgets, audio and RNG across sizes."
  evaluated_sha: "bf4d413c0b03e99aec1ce3b6a0a80b401e6ce32b"
  blueprint_digest: "2451e397755ece23d84705eab2641ec422656fa4bbb12408c58219f1959d406d"
  evidence_refs:
    - ".agentplane/tasks/202612161752-WFXB2A/README.md"
    - ".agentplane/tasks/202612161752-WFXB2A/quality/20261216-181243366-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161752-WFXB2A/quality/20261216-181243366-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161752-WFXB2A/quality/20261216-181243366-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161752-WFXB2A/blueprint/resolved-snapshot.json"
    - "src/presentation/live/view.rs"
  findings:
    - "Verified the staged inventory, deterministic scheduler and task-specific evidence against block 6."
commit:
  hash: "bf4d413c0b03e99aec1ce3b6a0a80b401e6ce32b"
  message: "🧩 WFXB2A code: separate display transforms from logical viewport and picking"
comments:
  -
    author: "CODER"
    body: "Start: Implement and validate Separate view and logical camera transforms with synthetic resources."
  -
    author: "CODER"
    body: "Verified: Verified DPI transforms, tiny windows, logical containment, script budgets, audio and RNG across sizes."
events:
  -
    type: "status"
    at: "2026-12-16T18:10:31.785Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement and validate Separate view and logical camera transforms with synthetic resources."
  -
    type: "verify"
    at: "2026-12-16T18:12:42.049Z"
    author: "CODER"
    state: "ok"
    note: "Verified DPI transforms, tiny windows, logical containment, script budgets, audio and RNG across sizes."
  -
    type: "status"
    at: "2026-12-16T18:12:45.833Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Verified DPI transforms, tiny windows, logical containment, script budgets, audio and RNG across sizes."
doc_version: 3
doc_updated_at: "2026-12-16T18:12:45.833Z"
doc_updated_by: "CODER"
description: "Implement docs/specs/refactoring-03.md block 06. Round-trip map and margin coordinates across DPI and compare scheduler replay. Preserve data-free distribution."
sections:
  Summary: |-
    Rendering 06 - Separate view and logical camera transforms

    Implement docs/specs/refactoring-03.md block 06. Round-trip map and margin coordinates across DPI and compare scheduler replay. Preserve data-free distribution.
  Scope: |-
    - In scope: Implement docs/specs/refactoring-03.md block 06. Round-trip map and margin coordinates across DPI and compare scheduler replay. Preserve data-free distribution.
    - Out of scope: unrelated refactors not required for "Rendering 06 - Separate view and logical camera transforms".
  Plan: |-
    1. Implement the change for "Rendering 06 - Separate view and logical camera transforms".
    2. Run required checks and capture verification evidence.
    3. Finalize task findings and finish with traceable commit metadata.
  Verify Steps: |-
    1. Run `python3 -B tools/provenance.py public` and inspect staged changes for embedded data.
    2. Run `cargo test --locked -p openburseg --lib scheduler::replay_tests` and require deterministic replay.
    3. Round-trip map and margin coordinates across DPI and compare scheduler replay per block 6 of docs/specs/refactoring-03.md. Record measured coverage and failures separately.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T18:12:42.049Z — VERIFY — ok

    By: CODER

    Note: Verified DPI transforms, tiny windows, logical containment, script budgets, audio and RNG across sizes.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T18:12:41.727Z, excerpt_hash=sha256:6f221980c5f97a6fa6abf332e61ded85dd98579d40866059215c3e64d56b9e0e

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161752-WFXB2A/blueprint/resolved-snapshot.json
    - old_digest: 2451e397755ece23d84705eab2641ec422656fa4bbb12408c58219f1959d406d
    - current_digest: 2451e397755ece23d84705eab2641ec422656fa4bbb12408c58219f1959d406d
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161752-WFXB2A

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161752-WFXB2A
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

    Command: cargo test --locked -p openburseg --lib presentation::live::view
    Result: pass
    Evidence: 2 geometry tests, 7 scheduler replay tests, 32 host tests and source check passed.
    Scope: Classic, Extended, region margins, fractional DPI and replay

    Command: cargo test --locked -p openburseg --lib world::transport::spawn
    Result: pass
    Evidence: 14 passed
    Scope: spawn selection including viewport exclusion.
id_source: "generated"
---
## Summary

Rendering 06 - Separate view and logical camera transforms

Implement docs/specs/refactoring-03.md block 06. Round-trip map and margin coordinates across DPI and compare scheduler replay. Preserve data-free distribution.

## Scope

- In scope: Implement docs/specs/refactoring-03.md block 06. Round-trip map and margin coordinates across DPI and compare scheduler replay. Preserve data-free distribution.
- Out of scope: unrelated refactors not required for "Rendering 06 - Separate view and logical camera transforms".

## Plan

1. Implement the change for "Rendering 06 - Separate view and logical camera transforms".
2. Run required checks and capture verification evidence.
3. Finalize task findings and finish with traceable commit metadata.

## Verify Steps

1. Run `python3 -B tools/provenance.py public` and inspect staged changes for embedded data.
2. Run `cargo test --locked -p openburseg --lib scheduler::replay_tests` and require deterministic replay.
3. Round-trip map and margin coordinates across DPI and compare scheduler replay per block 6 of docs/specs/refactoring-03.md. Record measured coverage and failures separately.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T18:12:42.049Z — VERIFY — ok

By: CODER

Note: Verified DPI transforms, tiny windows, logical containment, script budgets, audio and RNG across sizes.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T18:12:41.727Z, excerpt_hash=sha256:6f221980c5f97a6fa6abf332e61ded85dd98579d40866059215c3e64d56b9e0e

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161752-WFXB2A/blueprint/resolved-snapshot.json
- old_digest: 2451e397755ece23d84705eab2641ec422656fa4bbb12408c58219f1959d406d
- current_digest: 2451e397755ece23d84705eab2641ec422656fa4bbb12408c58219f1959d406d
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161752-WFXB2A

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161752-WFXB2A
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

Command: cargo test --locked -p openburseg --lib presentation::live::view
Result: pass
Evidence: 2 geometry tests, 7 scheduler replay tests, 32 host tests and source check passed.
Scope: Classic, Extended, region margins, fractional DPI and replay

Command: cargo test --locked -p openburseg --lib world::transport::spawn
Result: pass
Evidence: 14 passed
Scope: spawn selection including viewport exclusion.
