---
id: "202612161752-D0C44E"
title: "Rendering 02 - Expose immutable publications and software adapter"
result_summary: "Six scheduler tests and 32 host tests passed including pinned scenes, redraw reuse and modal returns."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 8
origin:
  system: "manual"
depends_on:
  - "202612161752-PQQ9TA"
tags:
  - "code"
verify:
  - "cargo test --locked -p openburseg --lib scheduler::replay_tests"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T17:59:40.754Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T18:01:50.090Z"
  updated_by: "CODER"
  note: "Six scheduler tests and 32 host tests passed including pinned scenes, redraw reuse and modal returns."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T18:01:51.378Z"
  updated_by: "EVALUATOR"
  note: "Six scheduler tests and 32 host tests passed including pinned scenes, redraw reuse and modal returns."
  evaluated_sha: "e25ab3e5a738416e3d2fcbeb83153b7b913dae0f"
  blueprint_digest: "b46af98b956e7f88039c7f1145ca00a1123b4c09a939365bfb8f2aa77faaa1e7"
  evidence_refs:
    - ".agentplane/tasks/202612161752-D0C44E/README.md"
    - ".agentplane/tasks/202612161752-D0C44E/quality/20261216-180151378-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161752-D0C44E/quality/20261216-180151378-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161752-D0C44E/quality/20261216-180151378-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161752-D0C44E/blueprint/resolved-snapshot.json"
    - "src/presentation/live/frames/scene.rs"
  findings:
    - "Verified the staged inventory, deterministic scheduler and task-specific evidence against block 2."
commit:
  hash: "e25ab3e5a738416e3d2fcbeb83153b7b913dae0f"
  message: "🧩 D0C44E code: pin immutable battlefield scenes and adapt software presentation"
comments:
  -
    author: "CODER"
    body: "Start: Implement and validate Expose immutable publications and software adapter with synthetic resources."
  -
    author: "CODER"
    body: "Verified: Six scheduler tests and 32 host tests passed including pinned scenes, redraw reuse and modal returns."
events:
  -
    type: "status"
    at: "2026-12-16T17:59:41.357Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement and validate Expose immutable publications and software adapter with synthetic resources."
  -
    type: "verify"
    at: "2026-12-16T18:01:50.090Z"
    author: "CODER"
    state: "ok"
    note: "Six scheduler tests and 32 host tests passed including pinned scenes, redraw reuse and modal returns."
  -
    type: "status"
    at: "2026-12-16T18:01:53.773Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Six scheduler tests and 32 host tests passed including pinned scenes, redraw reuse and modal returns."
doc_version: 3
doc_updated_at: "2026-12-16T18:01:53.774Z"
doc_updated_by: "CODER"
description: "Implement docs/specs/refactoring-03.md block 02. Compare retained A after preparing B, modal invalidation and headless replay. Preserve data-free distribution."
sections:
  Summary: |-
    Rendering 02 - Expose immutable publications and software adapter

    Implement docs/specs/refactoring-03.md block 02. Compare retained A after preparing B, modal invalidation and headless replay. Preserve data-free distribution.
  Scope: |-
    - In scope: Implement docs/specs/refactoring-03.md block 02. Compare retained A after preparing B, modal invalidation and headless replay. Preserve data-free distribution.
    - Out of scope: unrelated refactors not required for "Rendering 02 - Expose immutable publications and software adapter".
  Plan: |-
    1. Implement the change for "Rendering 02 - Expose immutable publications and software adapter".
    2. Run required checks and capture verification evidence.
    3. Finalize task findings and finish with traceable commit metadata.
  Verify Steps: |-
    1. Run `python3 -B tools/provenance.py public` and inspect staged changes for embedded data.
    2. Run `cargo test --locked -p openburseg --lib scheduler::replay_tests` and require deterministic replay.
    3. Compare retained A after preparing B, modal invalidation and headless replay per block 2 of docs/specs/refactoring-03.md. Record measured coverage and failures separately.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T18:01:50.090Z — VERIFY — ok

    By: CODER

    Note: Six scheduler tests and 32 host tests passed including pinned scenes, redraw reuse and modal returns.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T18:01:49.778Z, excerpt_hash=sha256:796ce4377c36c5cfda326a85f2055d0d5fa63f50ff41bf7ad58aadb5ec8de72f

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161752-D0C44E/blueprint/resolved-snapshot.json
    - old_digest: b46af98b956e7f88039c7f1145ca00a1123b4c09a939365bfb8f2aa77faaa1e7
    - current_digest: b46af98b956e7f88039c7f1145ca00a1123b4c09a939365bfb8f2aa77faaa1e7
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161752-D0C44E

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161752-D0C44E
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

    Command: cargo test --locked -p openburseg --features graphical --bin openburseg
    Result: pass
    Evidence: 32 passed, 62 local-only ignored. Headless check and source checks passed. Original and adapted renderers compared across the authored replay, then publication A was rendered after a mission change.
    Scope: software adapter. Device selection uses software until the Classic passes qualify.
id_source: "generated"
---
## Summary

Rendering 02 - Expose immutable publications and software adapter

Implement docs/specs/refactoring-03.md block 02. Compare retained A after preparing B, modal invalidation and headless replay. Preserve data-free distribution.

## Scope

- In scope: Implement docs/specs/refactoring-03.md block 02. Compare retained A after preparing B, modal invalidation and headless replay. Preserve data-free distribution.
- Out of scope: unrelated refactors not required for "Rendering 02 - Expose immutable publications and software adapter".

## Plan

1. Implement the change for "Rendering 02 - Expose immutable publications and software adapter".
2. Run required checks and capture verification evidence.
3. Finalize task findings and finish with traceable commit metadata.

## Verify Steps

1. Run `python3 -B tools/provenance.py public` and inspect staged changes for embedded data.
2. Run `cargo test --locked -p openburseg --lib scheduler::replay_tests` and require deterministic replay.
3. Compare retained A after preparing B, modal invalidation and headless replay per block 2 of docs/specs/refactoring-03.md. Record measured coverage and failures separately.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T18:01:50.090Z — VERIFY — ok

By: CODER

Note: Six scheduler tests and 32 host tests passed including pinned scenes, redraw reuse and modal returns.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T18:01:49.778Z, excerpt_hash=sha256:796ce4377c36c5cfda326a85f2055d0d5fa63f50ff41bf7ad58aadb5ec8de72f

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161752-D0C44E/blueprint/resolved-snapshot.json
- old_digest: b46af98b956e7f88039c7f1145ca00a1123b4c09a939365bfb8f2aa77faaa1e7
- current_digest: b46af98b956e7f88039c7f1145ca00a1123b4c09a939365bfb8f2aa77faaa1e7
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161752-D0C44E

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161752-D0C44E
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

Command: cargo test --locked -p openburseg --features graphical --bin openburseg
Result: pass
Evidence: 32 passed, 62 local-only ignored. Headless check and source checks passed. Original and adapted renderers compared across the authored replay, then publication A was rendered after a mission change.
Scope: software adapter. Device selection uses software until the Classic passes qualify.
